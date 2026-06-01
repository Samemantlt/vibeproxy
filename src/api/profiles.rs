use axum::{
    extract::{Path, Query, State},
    response::IntoResponse,
    Json,
};
use serde_json::json;

use crate::{
    error::AppError,
    models::profile::{ListProfilesQuery, Profile},
    state::AppState,
};

/// GET /api/profiles[?subscription_id=...]
pub async fn list(
    Query(query): Query<ListProfilesQuery>,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    let profiles = match query.subscription_id {
        Some(sub_id) => {
            sqlx::query_as::<_, Profile>(
                "SELECT * FROM profiles WHERE subscription_id = ? ORDER BY name ASC",
            )
            .bind(sub_id)
            .fetch_all(&state.db)
            .await?
        }
        None => {
            sqlx::query_as::<_, Profile>(
                "SELECT * FROM profiles ORDER BY subscription_id, name ASC",
            )
            .fetch_all(&state.db)
            .await?
        }
    };

    Ok(Json(profiles))
}

/// GET /api/profiles/:id
pub async fn get(
    Path(id): Path<String>,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    let profile = sqlx::query_as::<_, Profile>("SELECT * FROM profiles WHERE id = ?")
        .bind(&id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Profile {}", id)))?;

    Ok(Json(profile))
}

/// DELETE /api/profiles/:id
pub async fn delete(
    Path(id): Path<String>,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    let affected = sqlx::query("DELETE FROM profiles WHERE id = ?")
        .bind(&id)
        .execute(&state.db)
        .await?
        .rows_affected();

    if affected == 0 {
        return Err(AppError::NotFound(format!("Profile {}", id)));
    }

    Ok(Json(json!({ "deleted": id })))
}
