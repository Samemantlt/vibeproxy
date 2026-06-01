use axum::{extract::State, response::IntoResponse, Json};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::{error::AppError, state::{set_setting, AppState}};

#[derive(Debug, Serialize)]
pub struct SettingsResponse {
    pub xray_binary_path: String,
    pub app_port: String,
    pub open_browser: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateSettingsRequest {
    pub xray_binary_path: Option<String>,
    pub open_browser: Option<String>,
    pub app_port: Option<String>,
    pub hwid_enabled: Option<String>,
    pub custom_system_params: Option<String>,
    pub hwid_value: Option<String>,
}

/// GET /api/settings
pub async fn get_all(State(state): State<AppState>) -> Result<impl IntoResponse, AppError> {
    let rows: Vec<(String, String)> =
        sqlx::query_as("SELECT key, value FROM settings ORDER BY key ASC")
            .fetch_all(&state.db)
            .await?;

    let map: HashMap<String, String> = rows.into_iter().collect();
    Ok(Json(map))
}

/// PUT /api/settings
pub async fn update(
    State(state): State<AppState>,
    Json(body): Json<UpdateSettingsRequest>,
) -> Result<impl IntoResponse, AppError> {
    if let Some(path) = body.xray_binary_path {
        set_setting(&state.db, "xray_binary_path", &path).await?;
    }
    if let Some(ob) = body.open_browser {
        set_setting(&state.db, "open_browser", &ob).await?;
    }
    if let Some(port) = body.app_port {
        // Validate it's a valid port number
        let _: u16 = port.parse().map_err(|_| {
            AppError::BadRequest(format!("Invalid port number: {}", port))
        })?;
        set_setting(&state.db, "app_port", &port).await?;
    }
    if let Some(enabled) = body.hwid_enabled {
        set_setting(&state.db, "hwid_enabled", &enabled).await?;
    }
    if let Some(params) = body.custom_system_params {
        set_setting(&state.db, "custom_system_params", &params).await?;
    }
    if let Some(val) = body.hwid_value {
        set_setting(&state.db, "hwid_value", &val).await?;
    }

    // Return updated settings
    let rows: Vec<(String, String)> =
        sqlx::query_as("SELECT key, value FROM settings ORDER BY key ASC")
            .fetch_all(&state.db)
            .await?;

    let map: HashMap<String, String> = rows.into_iter().collect();
    Ok(Json(map))
}
