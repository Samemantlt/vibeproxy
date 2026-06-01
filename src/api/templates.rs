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
        template::{
            CreateTemplateRequest, PreviewTemplateRequest, Template, UpdateTemplateRequest,
        },
    },
    services::{subscription::now_unix, template_engine::build_template_context},
    state::AppState,
};

/// GET /api/templates
pub async fn list(State(state): State<AppState>) -> Result<impl IntoResponse, AppError> {
    let templates =
        sqlx::query_as::<_, Template>("SELECT * FROM templates ORDER BY is_builtin DESC, name ASC")
            .fetch_all(&state.db)
            .await?;
    Ok(Json(templates))
}

/// GET /api/templates/:id
pub async fn get(
    Path(id): Path<String>,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    let tmpl = sqlx::query_as::<_, Template>("SELECT * FROM templates WHERE id = ?")
        .bind(&id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Template {}", id)))?;
    Ok(Json(tmpl))
}

/// POST /api/templates
pub async fn create(
    State(state): State<AppState>,
    Json(body): Json<CreateTemplateRequest>,
) -> Result<impl IntoResponse, AppError> {
    let id = uuid::Uuid::new_v4().to_string();
    let now = now_unix();

    sqlx::query(
        "INSERT INTO templates (id, name, description, body, is_builtin, created_at, updated_at) \
         VALUES (?, ?, ?, ?, 0, ?, ?)",
    )
    .bind(&id)
    .bind(&body.name)
    .bind(&body.description)
    .bind(&body.body)
    .bind(now)
    .bind(now)
    .execute(&state.db)
    .await?;

    let tmpl = sqlx::query_as::<_, Template>("SELECT * FROM templates WHERE id = ?")
        .bind(&id)
        .fetch_one(&state.db)
        .await?;

    Ok((StatusCode::CREATED, Json(tmpl)))
}

/// PUT /api/templates/:id
pub async fn update(
    Path(id): Path<String>,
    State(state): State<AppState>,
    Json(body): Json<UpdateTemplateRequest>,
) -> Result<impl IntoResponse, AppError> {
    let tmpl = sqlx::query_as::<_, Template>("SELECT * FROM templates WHERE id = ?")
        .bind(&id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Template {}", id)))?;

    if tmpl.is_builtin {
        return Err(AppError::BadRequest(
            "Built-in templates cannot be modified".to_string(),
        ));
    }

    let name = body.name.unwrap_or(tmpl.name);
    let description = body.description.or(tmpl.description);
    let template_body = body.body.unwrap_or(tmpl.body);
    let now = now_unix();

    sqlx::query(
        "UPDATE templates SET name = ?, description = ?, body = ?, updated_at = ? WHERE id = ?",
    )
    .bind(&name)
    .bind(&description)
    .bind(&template_body)
    .bind(now)
    .bind(&id)
    .execute(&state.db)
    .await?;

    let updated = sqlx::query_as::<_, Template>("SELECT * FROM templates WHERE id = ?")
        .bind(&id)
        .fetch_one(&state.db)
        .await?;

    Ok(Json(updated))
}

/// DELETE /api/templates/:id
pub async fn delete(
    Path(id): Path<String>,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    let tmpl = sqlx::query_as::<_, Template>("SELECT * FROM templates WHERE id = ?")
        .bind(&id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Template {}", id)))?;

    if tmpl.is_builtin {
        return Err(AppError::BadRequest(
            "Built-in templates cannot be deleted".to_string(),
        ));
    }

    sqlx::query("DELETE FROM templates WHERE id = ?")
        .bind(&id)
        .execute(&state.db)
        .await?;

    Ok(Json(json!({ "deleted": id })))
}

/// POST /api/templates/:id/preview
/// Renders the template with the given profiles/inbounds without starting a session.
pub async fn preview(
    Path(id): Path<String>,
    State(state): State<AppState>,
    Json(body): Json<PreviewTemplateRequest>,
) -> Result<impl IntoResponse, AppError> {
    let tmpl = sqlx::query_as::<_, Template>("SELECT * FROM templates WHERE id = ?")
        .bind(&id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Template {}", id)))?;

    // Load profiles in order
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

    let ctx = build_template_context("preview", &inbounds, &profiles);
    let rendered = state.template_engine.render(&tmpl.body, &ctx)?;

    // Attempt to parse as JSON for validation feedback
    let valid_json = serde_json::from_str::<serde_json::Value>(&rendered).is_ok();

    Ok(Json(json!({
        "rendered": rendered,
        "valid_json": valid_json,
    })))
}
