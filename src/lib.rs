// lib.rs — exposes internals for integration tests.
// The binary entry point lives in main.rs.

pub mod api;
pub mod error;
pub mod models;
pub mod services;
pub mod state;

use axum::{
    routing::{delete, get, post, put},
    Router,
};
use sqlx::SqlitePool;
use tower_http::{
    cors::{Any, CorsLayer},
    services::{ServeDir, ServeFile},
};

use services::subscription::now_unix;
use state::AppState;

const TPL_SINGLE_TCP: &str = include_str!("../templates/single_vless_tcp.hbs");
const TPL_SINGLE_WS_TLS: &str = include_str!("../templates/single_vless_ws_tls.hbs");
const TPL_CHAIN_WARP: &str = include_str!("../templates/chain_vless_warp.hbs");

struct BuiltinTemplate {
    id: &'static str,
    name: &'static str,
    description: &'static str,
    body: &'static str,
}

const BUILTIN_TEMPLATES: &[BuiltinTemplate] = &[
    BuiltinTemplate {
        id: "builtin-single-vless-tcp",
        name: "Single VLESS / TCP",
        description: "One VLESS outbound over plain TCP.",
        body: TPL_SINGLE_TCP,
    },
    BuiltinTemplate {
        id: "builtin-single-vless-ws-tls",
        name: "Single VLESS / WS+TLS",
        description: "One VLESS outbound over WebSocket with TLS.",
        body: TPL_SINGLE_WS_TLS,
    },
    BuiltinTemplate {
        id: "builtin-chain-vless-warp",
        name: "Chain: VLESS → next hop",
        description: "Ordered outbound chain.",
        body: TPL_CHAIN_WARP,
    },
];

/// Public re-export for integration tests.
pub async fn seed_builtin_templates_for_test(db: &SqlitePool) -> Result<(), sqlx::Error> {
    let now = now_unix();
    for tpl in BUILTIN_TEMPLATES {
        let exists: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM templates WHERE id = ?")
            .bind(tpl.id)
            .fetch_one(db)
            .await?;
        if exists == 0 {
            sqlx::query(
                "INSERT INTO templates \
                 (id, name, description, body, is_builtin, created_at, updated_at) \
                 VALUES (?, ?, ?, ?, 1, ?, ?)",
            )
            .bind(tpl.id)
            .bind(tpl.name)
            .bind(tpl.description)
            .bind(tpl.body)
            .bind(now)
            .bind(now)
            .execute(db)
            .await?;
        } else {
            sqlx::query(
                "UPDATE templates SET name = ?, description = ?, body = ?, updated_at = ? WHERE id = ?",
            )
            .bind(tpl.name)
            .bind(tpl.description)
            .bind(tpl.body)
            .bind(now)
            .bind(tpl.id)
            .execute(db)
            .await?;
        }
    }
    Ok(())
}

/// Build the Axum application router (shared between main and tests).
pub fn build_router(state: AppState) -> Router {
    let api = Router::new()
        .route(
            "/subscriptions",
            get(api::subscriptions::list).post(api::subscriptions::create),
        )
        .route("/subscriptions/:id", delete(api::subscriptions::delete))
        .route(
            "/subscriptions/:id/refresh",
            post(api::subscriptions::refresh),
        )
        .route(
            "/profiles",
            get(api::profiles::list),
        )
        .route(
            "/profiles/:id",
            get(api::profiles::get).delete(api::profiles::delete),
        )
        .route(
            "/templates",
            get(api::templates::list).post(api::templates::create),
        )
        .route(
            "/templates/:id",
            get(api::templates::get)
                .put(api::templates::update)
                .delete(api::templates::delete),
        )
        .route("/templates/:id/preview", post(api::templates::preview))
        .route(
            "/inbounds",
            get(api::inbounds::list).post(api::inbounds::create),
        )
        .route(
            "/inbounds/:id",
            put(api::inbounds::update).delete(api::inbounds::delete),
        )
        .route(
            "/sessions",
            get(api::sessions::list).post(api::sessions::create),
        )
        .route(
            "/sessions/:id",
            get(api::sessions::get).delete(api::sessions::stop),
        )
        .route("/sessions/:id/config", get(api::sessions::get_config))
        .route(
            "/settings",
            get(api::settings::get_all).put(api::settings::update),
        )
        .with_state(state.clone());

    Router::new()
        .nest("/api", api)
        .route(
            "/ws/events",
            get(api::ws::handler).with_state(state.clone()),
        )
        .nest_service(
            "/",
            ServeDir::new("frontend/dist")
                .fallback(ServeFile::new("frontend/dist/index.html")),
        )
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
}
