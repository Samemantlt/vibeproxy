use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde_json::json;

use crate::{
    error::AppError,
    models::inbound::{CreateInboundRequest, Inbound, UpdateInboundRequest},
    services::subscription::now_unix,
    state::AppState,
};

/// GET /api/inbounds
pub async fn list(State(state): State<AppState>) -> Result<impl IntoResponse, AppError> {
    let rows = sqlx::query_as::<_, Inbound>("SELECT * FROM inbounds ORDER BY port ASC")
        .fetch_all(&state.db)
        .await?;
    Ok(Json(rows))
}

/// POST /api/inbounds
pub async fn create(
    State(state): State<AppState>,
    Json(body): Json<CreateInboundRequest>,
) -> Result<impl IntoResponse, AppError> {
    if !matches!(body.protocol.as_str(), "socks" | "http") {
        return Err(AppError::BadRequest(
            "Protocol must be 'socks' or 'http'".to_string(),
        ));
    }
    if body.port < 1 || body.port > 65535 {
        return Err(AppError::BadRequest("Port must be 1–65535".to_string()));
    }

    let id = uuid::Uuid::new_v4().to_string();
    let bind = body.bind.unwrap_or_else(|| "127.0.0.1".to_string());
    let now = now_unix();

    sqlx::query(
        "INSERT INTO inbounds (id, label, protocol, bind, port, created_at) VALUES (?,?,?,?,?,?)",
    )
    .bind(&id)
    .bind(&body.label)
    .bind(&body.protocol)
    .bind(&bind)
    .bind(body.port)
    .bind(now)
    .execute(&state.db)
    .await?;

    let inbound = sqlx::query_as::<_, Inbound>("SELECT * FROM inbounds WHERE id = ?")
        .bind(&id)
        .fetch_one(&state.db)
        .await?;

    Ok((StatusCode::CREATED, Json(inbound)))
}

/// PUT /api/inbounds/:id
pub async fn update(
    Path(id): Path<String>,
    State(state): State<AppState>,
    Json(body): Json<UpdateInboundRequest>,
) -> Result<impl IntoResponse, AppError> {
    let inbound = sqlx::query_as::<_, Inbound>("SELECT * FROM inbounds WHERE id = ?")
        .bind(&id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Inbound {}", id)))?;

    if let Some(ref proto) = body.protocol {
        if !matches!(proto.as_str(), "socks" | "http") {
            return Err(AppError::BadRequest(
                "Protocol must be 'socks' or 'http'".to_string(),
            ));
        }
    }

    let label = body.label.or(inbound.label);
    let protocol = body.protocol.unwrap_or(inbound.protocol);
    let bind = body.bind.unwrap_or(inbound.bind);
    let port = body.port.unwrap_or(inbound.port);

    sqlx::query(
        "UPDATE inbounds SET label = ?, protocol = ?, bind = ?, port = ? WHERE id = ?",
    )
    .bind(&label)
    .bind(&protocol)
    .bind(&bind)
    .bind(port)
    .bind(&id)
    .execute(&state.db)
    .await?;

    let updated = sqlx::query_as::<_, Inbound>("SELECT * FROM inbounds WHERE id = ?")
        .bind(&id)
        .fetch_one(&state.db)
        .await?;

    Ok(Json(updated))
}

/// DELETE /api/inbounds/:id
pub async fn delete(
    Path(id): Path<String>,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    let affected = sqlx::query("DELETE FROM inbounds WHERE id = ?")
        .bind(&id)
        .execute(&state.db)
        .await?
        .rows_affected();

    if affected == 0 {
        return Err(AppError::NotFound(format!("Inbound {}", id)));
    }

    Ok(Json(json!({ "deleted": id })))
}
