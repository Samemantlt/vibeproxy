use vibeproxy::{build_router, seed_builtin_templates_for_test, state::AppState};

use sqlx::SqlitePool;
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

use vibeproxy::services::subscription::now_unix;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialise tracing (respects RUST_LOG env var, default: vibeproxy=info)
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| "vibeproxy=info".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Resolve DB path (VIBEPROXY_DB env override → default local file)
    let db_url = std::env::var("VIBEPROXY_DB")
        .unwrap_or_else(|_| "sqlite:vibeproxy.db".to_string());

    info!("Opening database: {}", db_url);
    let db = SqlitePool::connect(&db_url).await?;

    // Run pending migrations
    sqlx::migrate!("./migrations").run(&db).await?;

    // Reset sessions left as "running" from previous process crash
    sqlx::query(
        "UPDATE sessions SET status = 'crashed', stopped_at = ? WHERE status = 'running'",
    )
    .bind(now_unix())
    .execute(&db)
    .await?;

    // Seed built-in templates (idempotent)
    seed_builtin_templates_for_test(&db).await?;

    // Initialize HWID & system info settings (idempotent, first startup automatic configuration)
    vibeproxy::state::initialize_settings(&db).await?;

    // Read configured port (default 7878)
    let port: u16 = vibeproxy::state::get_setting(&db, "app_port")
        .await
        .and_then(|v| v.parse().ok())
        .unwrap_or(7878);

    let state = AppState::new(db);
    let app = build_router(state);

    let addr = format!("0.0.0.0:{}", port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;

    info!("vibeproxy listening on http://{}", addr);
    info!("Open http://localhost:{} in your browser", port);

    axum::serve(listener, app).await?;
    Ok(())
}
