use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde_json::json;

use crate::{
    error::AppError,
    models::{
        inbound::Inbound,
        profile::Profile,
        session::{CreateSessionRequest, Session, SessionDetail},
        template::Template,
    },
    services::subscription::now_unix,
    state::{get_setting, AppState},
};

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

async fn fetch_session_detail(
    db: &sqlx::SqlitePool,
    session: Session,
) -> Result<SessionDetail, AppError> {
    let outbound_profile_ids: Vec<String> = sqlx::query_scalar(
        "SELECT profile_id FROM session_outbounds WHERE session_id = ? ORDER BY position ASC",
    )
    .bind(&session.id)
    .fetch_all(db)
    .await?;

    let inbound_ids: Vec<String> =
        sqlx::query_scalar("SELECT inbound_id FROM session_inbounds WHERE session_id = ?")
            .bind(&session.id)
            .fetch_all(db)
            .await?;

    Ok(SessionDetail {
        session,
        outbound_profile_ids,
        inbound_ids,
    })
}

// ---------------------------------------------------------------------------
// Handlers
// ---------------------------------------------------------------------------

/// GET /api/sessions
pub async fn list(State(state): State<AppState>) -> Result<impl IntoResponse, AppError> {
    let sessions = sqlx::query_as::<_, Session>(
        "SELECT * FROM sessions ORDER BY started_at DESC",
    )
    .fetch_all(&state.db)
    .await?;

    let mut details = Vec::with_capacity(sessions.len());
    for s in sessions {
        details.push(fetch_session_detail(&state.db, s).await?);
    }

    Ok(Json(details))
}

/// GET /api/sessions/:id
pub async fn get(
    Path(id): Path<String>,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    let session = sqlx::query_as::<_, Session>("SELECT * FROM sessions WHERE id = ?")
        .bind(&id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Session {}", id)))?;

    Ok(Json(fetch_session_detail(&state.db, session).await?))
}

/// GET /api/sessions/:id/config
pub async fn get_config(
    Path(id): Path<String>,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    let config: Option<String> =
        sqlx::query_scalar("SELECT rendered_config FROM sessions WHERE id = ?")
            .bind(&id)
            .fetch_optional(&state.db)
            .await?
            .flatten();

    match config {
        Some(c) => Ok(Json(json!({ "session_id": id, "config": c }))),
        None => Err(AppError::NotFound(format!(
            "No rendered config for session {}",
            id
        ))),
    }
}

/// POST /api/sessions  — start a new session
pub async fn create(
    State(state): State<AppState>,
    Json(body): Json<CreateSessionRequest>,
) -> Result<impl IntoResponse, AppError> {
    // Validate request has at least one outbound and one inbound
    if body.outbound_profile_ids.is_empty() {
        return Err(AppError::BadRequest(
            "At least one outbound profile is required".to_string(),
        ));
    }
    if body.inbound_ids.is_empty() {
        return Err(AppError::BadRequest(
            "At least one inbound endpoint is required".to_string(),
        ));
    }

    // Validate template
    let template = sqlx::query_as::<_, Template>("SELECT * FROM templates WHERE id = ?")
        .bind(&body.template_id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Template {}", body.template_id)))?;

    // Load profiles (in chain order)
    let mut profiles: Vec<Profile> = Vec::new();
    for pid in &body.outbound_profile_ids {
        let p = sqlx::query_as::<_, Profile>("SELECT * FROM profiles WHERE id = ?")
            .bind(pid)
            .fetch_optional(&state.db)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Profile {}", pid)))?;
        profiles.push(p);
    }

    // Load inbounds
    let mut inbounds: Vec<Inbound> = Vec::new();
    for iid in &body.inbound_ids {
        let i = sqlx::query_as::<_, Inbound>("SELECT * FROM inbounds WHERE id = ?")
            .bind(iid)
            .fetch_optional(&state.db)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Inbound {}", iid)))?;
        inbounds.push(i);
    }

    // Read XRay binary path from settings
    let xray_binary = get_setting(&state.db, "xray_binary_path")
        .await
        .unwrap_or_default();

    // Create session record (status=running)
    let session_id = uuid::Uuid::new_v4().to_string();
    let now = now_unix();

    sqlx::query(
        "INSERT INTO sessions (id, name, template_id, status, started_at) VALUES (?,?,?,?,?)",
    )
    .bind(&session_id)
    .bind(&body.name)
    .bind(&body.template_id)
    .bind("running")
    .bind(now)
    .execute(&state.db)
    .await?;

    // Insert ordered outbound associations
    for (pos, pid) in body.outbound_profile_ids.iter().enumerate() {
        sqlx::query(
            "INSERT INTO session_outbounds (session_id, profile_id, position) VALUES (?,?,?)",
        )
        .bind(&session_id)
        .bind(pid)
        .bind(pos as i64)
        .execute(&state.db)
        .await?;
    }

    // Insert inbound associations
    for iid in &body.inbound_ids {
        sqlx::query(
            "INSERT INTO session_inbounds (session_id, inbound_id) VALUES (?,?)",
        )
        .bind(&session_id)
        .bind(iid)
        .execute(&state.db)
        .await?;
    }

    // Start XRay process (may fail)
    let rendered_config = match state
        .session_manager
        .start_session(&session_id, &xray_binary, &inbounds, &profiles, &template.body)
        .await
    {
        Ok(config) => {
            // Persist rendered config snapshot
            sqlx::query("UPDATE sessions SET rendered_config = ? WHERE id = ?")
                .bind(&config)
                .bind(&session_id)
                .execute(&state.db)
                .await?;
            Some(config)
        }
        Err(e) => {
            // Roll back session to stopped state if XRay failed to start
            sqlx::query("UPDATE sessions SET status = 'crashed', stopped_at = ? WHERE id = ?")
                .bind(now_unix())
                .bind(&session_id)
                .execute(&state.db)
                .await?;
            return Err(e);
        }
    };

    let mut detail = fetch_session_detail(&state.db, {
        sqlx::query_as::<_, Session>("SELECT * FROM sessions WHERE id = ?")
            .bind(&session_id)
            .fetch_one(&state.db)
            .await?
    })
    .await?;

    // Include rendered config in response
    detail.session.rendered_config = rendered_config;

    Ok((StatusCode::CREATED, Json(detail)))
}

/// DELETE /api/sessions/:id  — stop a running session
pub async fn stop(
    Path(id): Path<String>,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    // Verify session exists
    let session = sqlx::query_as::<_, Session>("SELECT * FROM sessions WHERE id = ?")
        .bind(&id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Session {}", id)))?;

    if session.status != "running" {
        return Err(AppError::BadRequest(format!(
            "Session {} is not running (status={})",
            id, session.status
        )));
    }

    state.session_manager.stop_session(&id).await?;

    Ok(Json(json!({
        "session_id": id,
        "status": "stopped",
    })))
}
