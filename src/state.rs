use std::sync::Arc;

use sqlx::SqlitePool;

use crate::services::{
    event_bus::EventBus, session_manager::SessionManager, template_engine::TemplateEngine,
};

/// Shared application state injected into every Axum handler.
#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
    pub event_bus: Arc<EventBus>,
    pub session_manager: Arc<SessionManager>,
    pub template_engine: Arc<TemplateEngine>,
}

impl AppState {
    pub fn new(db: SqlitePool) -> Self {
        let event_bus = Arc::new(EventBus::new());
        let template_engine = Arc::new(TemplateEngine::new());
        let session_manager = Arc::new(SessionManager::new(
            db.clone(),
            Arc::clone(&event_bus),
            Arc::clone(&template_engine),
        ));

        Self {
            db,
            event_bus,
            session_manager,
            template_engine,
        }
    }
}

// ---------------------------------------------------------------------------
// Settings helpers (thin DB wrappers, called by handlers)
// ---------------------------------------------------------------------------

pub async fn get_setting(db: &SqlitePool, key: &str) -> Option<String> {
    sqlx::query_scalar::<_, String>("SELECT value FROM settings WHERE key = ?")
        .bind(key)
        .fetch_optional(db)
        .await
        .ok()
        .flatten()
}

pub async fn set_setting(db: &SqlitePool, key: &str, value: &str) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO settings (key, value) VALUES (?, ?) ON CONFLICT(key) DO UPDATE SET value = excluded.value")
        .bind(key)
        .bind(value)
        .execute(db)
        .await?;
    Ok(())
}

fn detect_os() -> String {
    #[cfg(target_os = "windows")]
    { "Windows".to_string() }
    #[cfg(target_os = "macos")]
    { "macOS".to_string() }
    #[cfg(target_os = "linux")]
    { "Linux".to_string() }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    { std::env::consts::OS.to_string() }
}

fn detect_os_version() -> String {
    #[cfg(target_os = "windows")]
    {
        if let Ok(output) = std::process::Command::new("cmd").args(["/c", "ver"]).output() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            if let Some(start) = stdout.find("Version ") {
                let sub = &stdout[start + 8..];
                if let Some(end) = sub.find(']') {
                    return sub[..end].trim().to_string();
                }
            }
        }
        "10.0.19045".to_string()
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(output) = std::process::Command::new("sw_vers").arg("-productVersion").output() {
            return String::from_utf8_lossy(&output.stdout).trim().to_string();
        }
        "13.0".to_string()
    }
    #[cfg(target_os = "linux")]
    {
        if let Ok(output) = std::process::Command::new("uname").arg("-r").output() {
            return String::from_utf8_lossy(&output.stdout).trim().to_string();
        }
        "5.15.0".to_string()
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        "unknown".to_string()
    }
}

fn detect_device_model() -> String {
    #[cfg(target_os = "windows")]
    {
        if let Ok(output) = std::process::Command::new("wmic").args(["csproduct", "get", "name"]).output() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let lines: Vec<&str> = stdout.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).collect();
            if lines.len() >= 2 {
                return lines[1].to_string();
            }
        }
        if let Ok(output) = std::process::Command::new("powershell").args(["-Command", "(Get-CimInstance Win32_ComputerSystem).Model"]).output() {
            let res = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !res.is_empty() {
                return res;
            }
        }
        "PC".to_string()
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(output) = std::process::Command::new("sysctl").args(["-n", "hw.model"]).output() {
            return String::from_utf8_lossy(&output.stdout).trim().to_string();
        }
        "Mac".to_string()
    }
    #[cfg(target_os = "linux")]
    {
        if let Ok(content) = std::fs::read_to_string("/sys/class/dmi/id/product_name") {
            let cleaned = content.trim().to_string();
            if !cleaned.is_empty() {
                return cleaned;
            }
        }
        "Linux Device".to_string()
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        "Generic Device".to_string()
    }
}

pub async fn initialize_settings(db: &SqlitePool) -> Result<(), sqlx::Error> {
    if get_setting(db, "hwid_enabled").await.is_none() {
        set_setting(db, "hwid_enabled", "true").await?;
    }
    if get_setting(db, "hwid_value").await.is_none() {
        let val = uuid::Uuid::new_v4().to_string();
        set_setting(db, "hwid_value", &val).await?;
    }
    if get_setting(db, "device_os").await.is_none() {
        set_setting(db, "device_os", &detect_os()).await?;
    }
    if get_setting(db, "device_model").await.is_none() {
        set_setting(db, "device_model", &detect_device_model()).await?;
    }
    if get_setting(db, "device_os_version").await.is_none() {
        set_setting(db, "device_os_version", &detect_os_version()).await?;
    }
    if get_setting(db, "custom_system_params").await.is_none() {
        set_setting(db, "custom_system_params", "").await?;
    }
    Ok(())
}

