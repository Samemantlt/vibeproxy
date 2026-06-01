/// API integration tests using an in-memory SQLite database.
///
/// Each test creates its own isolated AppState → no shared state between tests.
use axum::{
    body::Body,
    http::{self, Method, Request, StatusCode},
    Router,
};
use serde_json::{json, Value};
use sqlx::SqlitePool;
use tower::ServiceExt; // for `.oneshot()`

use vibeproxy::{build_router, seed_builtin_templates_for_test, state::AppState};

// ---------------------------------------------------------------------------
// Test helpers
// ---------------------------------------------------------------------------

async fn make_app() -> Router {
    let db = SqlitePool::connect("sqlite::memory:")
        .await
        .expect("in-memory SQLite");
    sqlx::migrate!("./migrations")
        .run(&db)
        .await
        .expect("migrations");

    // Reset stale sessions
    sqlx::query(
        "UPDATE sessions SET status = 'crashed', stopped_at = 0 WHERE status = 'running'",
    )
    .execute(&db)
    .await
    .unwrap();

    seed_builtin_templates_for_test(&db).await.unwrap();

    let state = AppState::new(db);
    build_router(state)
}

async fn req_json(app: &Router, method: Method, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let body_bytes = body
        .map(|v| serde_json::to_vec(&v).unwrap())
        .unwrap_or_default();

    let request = Request::builder()
        .method(method.clone())
        .uri(uri)
        .header(http::header::CONTENT_TYPE, "application/json")
        .body(Body::from(body_bytes))
        .unwrap();

    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let json: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, json)
}

// ---------------------------------------------------------------------------
// Subscription tests
// ---------------------------------------------------------------------------

#[tokio::test]
async fn create_and_list_subscription() {
    let app = make_app().await;

    let (status, body) = req_json(
        &app,
        Method::POST,
        "/api/subscriptions",
        Some(json!({ "name": "Test Sub", "url": "https://example.com/sub" })),
    )
    .await;

    assert_eq!(status, StatusCode::CREATED);
    let id = body["id"].as_str().unwrap().to_string();
    assert_eq!(body["name"], "Test Sub");

    let (status, list) = req_json(&app, Method::GET, "/api/subscriptions", None).await;
    assert_eq!(status, StatusCode::OK);
    let arr = list.as_array().unwrap();
    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["id"], id);
}

#[tokio::test]
async fn delete_subscription() {
    let app = make_app().await;

    let (_, body) = req_json(
        &app,
        Method::POST,
        "/api/subscriptions",
        Some(json!({ "name": "Del", "url": "https://x.com/sub" })),
    )
    .await;
    let id = body["id"].as_str().unwrap();

    let (status, _) = req_json(
        &app,
        Method::DELETE,
        &format!("/api/subscriptions/{}", id),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (_, list) = req_json(&app, Method::GET, "/api/subscriptions", None).await;
    assert!(list.as_array().unwrap().is_empty());
}

#[tokio::test]
async fn delete_nonexistent_subscription_returns_404() {
    let app = make_app().await;
    let (status, _) = req_json(
        &app,
        Method::DELETE,
        "/api/subscriptions/does-not-exist",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

// ---------------------------------------------------------------------------
// Inbound tests
// ---------------------------------------------------------------------------

#[tokio::test]
async fn create_and_list_inbound() {
    let app = make_app().await;

    let (status, body) = req_json(
        &app,
        Method::POST,
        "/api/inbounds",
        Some(json!({ "protocol": "socks", "port": 1080 })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["protocol"], "socks");
    assert_eq!(body["port"], 1080);

    let (status, list) = req_json(&app, Method::GET, "/api/inbounds", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list.as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn inbound_bad_protocol_returns_400() {
    let app = make_app().await;
    let (status, body) = req_json(
        &app,
        Method::POST,
        "/api/inbounds",
        Some(json!({ "protocol": "vmess", "port": 1080 })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body["error"].as_str().unwrap().contains("Protocol"));
}

#[tokio::test]
async fn update_inbound() {
    let app = make_app().await;
    let (_, body) = req_json(
        &app,
        Method::POST,
        "/api/inbounds",
        Some(json!({ "protocol": "socks", "port": 1080 })),
    )
    .await;
    let id = body["id"].as_str().unwrap();

    let (status, updated) = req_json(
        &app,
        Method::PUT,
        &format!("/api/inbounds/{}", id),
        Some(json!({ "port": 1090, "label": "My Proxy" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["port"], 1090);
    assert_eq!(updated["label"], "My Proxy");
}

// ---------------------------------------------------------------------------
// Template tests
// ---------------------------------------------------------------------------

#[tokio::test]
async fn builtin_templates_exist() {
    let app = make_app().await;
    let (status, list) = req_json(&app, Method::GET, "/api/templates", None).await;
    assert_eq!(status, StatusCode::OK);
    let arr = list.as_array().unwrap();
    assert!(!arr.is_empty());
    assert!(arr.iter().all(|t| t["is_builtin"].as_bool().unwrap()));
}

#[tokio::test]
async fn create_custom_template() {
    let app = make_app().await;
    let (status, body) = req_json(
        &app,
        Method::POST,
        "/api/templates",
        Some(json!({
            "name": "My Template",
            "body": r#"{"inbounds":[],"outbounds":[]}"#
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["name"], "My Template");
    assert_eq!(body["is_builtin"], false);
}

#[tokio::test]
async fn delete_builtin_template_returns_400() {
    let app = make_app().await;
    let (_, list) = req_json(&app, Method::GET, "/api/templates", None).await;
    let builtin_id = list.as_array().unwrap()[0]["id"].as_str().unwrap().to_string();

    let (status, body) = req_json(
        &app,
        Method::DELETE,
        &format!("/api/templates/{}", builtin_id),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body["error"].as_str().unwrap().contains("Built-in"));
}

// ---------------------------------------------------------------------------
// Settings tests
// ---------------------------------------------------------------------------

#[tokio::test]
async fn get_default_settings() {
    let app = make_app().await;
    let (status, body) = req_json(&app, Method::GET, "/api/settings", None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body["xray_binary_path"].is_string());
    assert!(body["app_port"].is_string());
}

#[tokio::test]
async fn update_xray_binary_path() {
    let app = make_app().await;
    let (status, body) = req_json(
        &app,
        Method::PUT,
        "/api/settings",
        Some(json!({ "xray_binary_path": "C:\\tools\\xray.exe" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["xray_binary_path"], "C:\\tools\\xray.exe");
}

// ---------------------------------------------------------------------------
// Profile tests
// ---------------------------------------------------------------------------

#[tokio::test]
async fn list_profiles_empty() {
    let app = make_app().await;
    let (status, list) = req_json(&app, Method::GET, "/api/profiles", None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(list.as_array().unwrap().is_empty());
}

#[tokio::test]
async fn get_nonexistent_profile_404() {
    let app = make_app().await;
    let (status, _) = req_json(&app, Method::GET, "/api/profiles/no-such-id", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
