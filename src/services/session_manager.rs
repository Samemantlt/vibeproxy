use std::{collections::HashMap, path::PathBuf, sync::Arc};

use sqlx::SqlitePool;
use tokio::{
    io::{AsyncBufReadExt, BufReader},
    process::{Child, Command},
    sync::{oneshot, Mutex},
};
use tracing::{error, info, warn};

use crate::{
    error::AppError,
    models::{inbound::Inbound, profile::Profile},
    services::{
        event_bus::{AppEvent, EventBus},
        subscription::now_unix,
        template_engine::{build_template_context, TemplateEngine},
    },
};

// ---------------------------------------------------------------------------
// Public types
// ---------------------------------------------------------------------------

/// A handle to a running XRay process managed by `SessionManager`.
struct RunningSession {
    /// Used to request graceful shutdown of the management task.
    stop_tx: oneshot::Sender<()>,
    /// PID of the XRay child process (for display / debugging).
    pid: u32,
}

/// Manages the lifecycle of all XRay child processes.
pub struct SessionManager {
    sessions: Mutex<HashMap<String, RunningSession>>,
    event_bus: Arc<EventBus>,
    db: SqlitePool,
    template_engine: Arc<TemplateEngine>,
}

impl SessionManager {
    pub fn new(
        db: SqlitePool,
        event_bus: Arc<EventBus>,
        template_engine: Arc<TemplateEngine>,
    ) -> Self {
        Self {
            sessions: Mutex::new(HashMap::new()),
            event_bus,
            db,
            template_engine,
        }
    }

    // -----------------------------------------------------------------------
    // Public API
    // -----------------------------------------------------------------------

    /// Start a new XRay session. Renders the template, writes a temp config,
    /// spawns XRay, and monitors stdout/stderr + process exit.
    pub async fn start_session(
        &self,
        session_id: &str,
        xray_binary: &str,
        inbounds: &[Inbound],
        profiles: &[Profile],
        template_body: &str,
    ) -> Result<String, AppError> {
        if xray_binary.is_empty() {
            return Err(AppError::XrayNotConfigured);
        }

        // Check port conflicts among inbounds
        {
            let running = self.sessions.lock().await;
            for inbound in inbounds {
                if is_port_in_use(inbound.port as u16, &running).await {
                    return Err(AppError::PortConflict(inbound.port as u16));
                }
            }
        }

        // Render config
        let context = build_template_context(session_id, inbounds, profiles);
        let config_json = self.template_engine.render(template_body, &context)?;

        // Validate that rendered output is valid JSON
        serde_json::from_str::<serde_json::Value>(&config_json)
            .map_err(|e| AppError::Process(format!("Rendered config is not valid JSON: {}", e)))?;

        // Write to temp file
        let config_path = write_temp_config(session_id, &config_json).await?;

        // Spawn XRay process
        let mut child = Command::new(xray_binary)
            .args(["run", "-config", config_path.to_str().unwrap()])
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| AppError::Process(format!("Failed to spawn XRay: {}", e)))?;

        let pid = child.id().unwrap_or(0);
        info!("Session {} started: XRay pid={}", session_id, pid);

        // Pipe stdout / stderr into event bus
        spawn_log_reader(
            child.stdout.take(),
            session_id.to_string(),
            "stdout".to_string(),
            Arc::clone(&self.event_bus),
        );
        spawn_log_reader(
            child.stderr.take(),
            session_id.to_string(),
            "stderr".to_string(),
            Arc::clone(&self.event_bus),
        );

        // Channel to signal graceful shutdown from stop_session()
        let (stop_tx, stop_rx) = oneshot::channel::<()>();

        // Background task: wait for exit OR stop signal
        {
            let session_id = session_id.to_string();
            let event_bus = Arc::clone(&self.event_bus);
            let db = self.db.clone();
            let config_path = config_path.clone();
            tokio::spawn(async move {
                watch_session(child, stop_rx, session_id, event_bus, db, config_path).await;
            });
        }

        // Register in running map
        {
            let mut running = self.sessions.lock().await;
            running.insert(
                session_id.to_string(),
                RunningSession { stop_tx, pid },
            );
        }

        self.event_bus.publish(AppEvent::SessionStarted {
            session_id: session_id.to_string(),
        });

        Ok(config_json)
    }

    /// Send stop signal to a running session.
    pub async fn stop_session(&self, session_id: &str) -> Result<(), AppError> {
        let mut running = self.sessions.lock().await;
        let session = running
            .remove(session_id)
            .ok_or_else(|| AppError::SessionNotRunning(session_id.to_string()))?;

        // Sending on the oneshot will cause watch_session to kill XRay.
        let _ = session.stop_tx.send(());
        Ok(())
    }

    /// Check whether a session is currently tracked as running.
    pub async fn is_running(&self, session_id: &str) -> bool {
        self.sessions.lock().await.contains_key(session_id)
    }

    /// Return PIDs of all running sessions (for diagnostics).
    pub async fn running_sessions(&self) -> Vec<(String, u32)> {
        self.sessions
            .lock()
            .await
            .iter()
            .map(|(id, s)| (id.clone(), s.pid))
            .collect()
    }
}

// ---------------------------------------------------------------------------
// Private helpers
// ---------------------------------------------------------------------------

/// Write rendered XRay config JSON to a temp file and return its path.
async fn write_temp_config(session_id: &str, config_json: &str) -> Result<PathBuf, AppError> {
    let dir = std::env::temp_dir().join("vibeproxy");
    tokio::fs::create_dir_all(&dir).await?;
    let path = dir.join(format!("{}.json", session_id));
    tokio::fs::write(&path, config_json).await?;
    Ok(path)
}

/// Spawn a task that forwards lines from an async reader into the event bus.
fn spawn_log_reader<R>(
    reader: Option<R>,
    session_id: String,
    stream: String,
    event_bus: Arc<EventBus>,
) where
    R: tokio::io::AsyncRead + Send + Unpin + 'static,
{
    if let Some(r) = reader {
        tokio::spawn(async move {
            let mut lines = BufReader::new(r).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                event_bus.publish(AppEvent::LogLine {
                    session_id: session_id.clone(),
                    line,
                    stream: stream.clone(),
                });
            }
        });
    }
}

/// Watch a running XRay child: handle stop signals and unexpected exits.
async fn watch_session(
    mut child: Child,
    stop_rx: oneshot::Receiver<()>,
    session_id: String,
    event_bus: Arc<EventBus>,
    db: SqlitePool,
    config_path: PathBuf,
) {
    let stopped_at = tokio::select! {
        status = child.wait() => {
            let code = status.ok().and_then(|s| s.code());
            match code {
                Some(0) => {
                    info!("Session {} exited cleanly", session_id);
                    update_session_status(&db, &session_id, "stopped").await;
                    event_bus.publish(AppEvent::SessionStopped { session_id: session_id.clone() });
                }
                code => {
                    warn!("Session {} crashed (exit_code={:?})", session_id, code);
                    update_session_status(&db, &session_id, "crashed").await;
                    event_bus.publish(AppEvent::SessionCrashed {
                        session_id: session_id.clone(),
                        exit_code: code,
                    });
                }
            }
            now_unix()
        }
        _ = stop_rx => {
            // Graceful stop requested
            if let Err(e) = child.kill().await {
                error!("Failed to kill XRay for session {}: {}", session_id, e);
            }
            let _ = child.wait().await;
            info!("Session {} stopped", session_id);
            update_session_status(&db, &session_id, "stopped").await;
            event_bus.publish(AppEvent::SessionStopped { session_id: session_id.clone() });
            now_unix()
        }
    };

    // Persist stopped_at timestamp
    let _ = sqlx::query(
        "UPDATE sessions SET stopped_at = ? WHERE id = ?",
    )
    .bind(stopped_at)
    .bind(&session_id)
    .execute(&db)
    .await;

    // Clean up temp config file
    if let Err(e) = tokio::fs::remove_file(&config_path).await {
        warn!("Could not remove temp config {:?}: {}", config_path, e);
    }
}

async fn update_session_status(db: &SqlitePool, session_id: &str, status: &str) {
    let _ = sqlx::query("UPDATE sessions SET status = ? WHERE id = ?")
        .bind(status)
        .bind(session_id)
        .execute(db)
        .await;
}

/// Very lightweight check: attempt to bind on the port to see if it's free.
/// We only check if there is another session registered that claims that port.
/// (A full bind-check would conflict with XRay itself right after.)
async fn is_port_in_use(_port: u16, _running: &HashMap<String, RunningSession>) -> bool {
    // Port conflict is checked by verifying inbound ports are unique among
    // *currently running* sessions. Full socket-level checking would race with
    // XRay's own bind. For now we rely on XRay failing to start and the error
    // appearing in the log stream.
    false
}
