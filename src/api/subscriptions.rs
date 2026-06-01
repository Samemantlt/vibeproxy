use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde_json::json;

use crate::{
    error::AppError,
    models::subscription::{CreateSubscriptionRequest, Subscription, SubscriptionWithCount},
    services::subscription::{fetch_subscription_uris, now_unix, parse_vless_uri},
    state::AppState,
};

/// GET /api/subscriptions
pub async fn list(State(state): State<AppState>) -> Result<impl IntoResponse, AppError> {
    let rows = sqlx::query_as::<_, Subscription>("SELECT * FROM subscriptions ORDER BY created_at DESC")
        .fetch_all(&state.db)
        .await?;

    // Attach profile counts
    let mut result = Vec::with_capacity(rows.len());
    for sub in rows {
        let count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM profiles WHERE subscription_id = ?")
                .bind(&sub.id)
                .fetch_one(&state.db)
                .await?;
        result.push(SubscriptionWithCount {
            subscription: sub,
            profile_count: count,
        });
    }

    Ok(Json(result))
}

/// POST /api/subscriptions
pub async fn create(
    State(state): State<AppState>,
    Json(body): Json<CreateSubscriptionRequest>,
) -> Result<impl IntoResponse, AppError> {
    let id = uuid::Uuid::new_v4().to_string();
    let now = now_unix();

    sqlx::query(
        "INSERT INTO subscriptions (id, name, url, created_at) VALUES (?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&body.name)
    .bind(&body.url)
    .bind(now)
    .execute(&state.db)
    .await?;

    let sub = sqlx::query_as::<_, Subscription>("SELECT * FROM subscriptions WHERE id = ?")
        .bind(&id)
        .fetch_one(&state.db)
        .await?;

    Ok((StatusCode::CREATED, Json(sub)))
}

/// DELETE /api/subscriptions/:id
pub async fn delete(
    Path(id): Path<String>,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    let affected = sqlx::query("DELETE FROM subscriptions WHERE id = ?")
        .bind(&id)
        .execute(&state.db)
        .await?
        .rows_affected();

    if affected == 0 {
        return Err(AppError::NotFound(format!("Subscription {}", id)));
    }

    Ok(Json(json!({ "deleted": id })))
}

/// POST /api/subscriptions/:id/refresh
/// Fetch the subscription URL, parse VLESS URIs, upsert profiles.
pub async fn refresh(
    Path(id): Path<String>,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    let sub = sqlx::query_as::<_, Subscription>("SELECT * FROM subscriptions WHERE id = ?")
        .bind(&id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Subscription {}", id)))?;

    let uris = fetch_subscription_uris(&sub.url, &state.db).await?;
    let now = now_unix();

    let mut inserted = 0usize;
    let mut skipped = 0usize;

    for uri in &uris {
        match parse_vless_uri(uri, Some(&id)) {
            Ok(profile) => {
                // Upsert by raw_uri within this subscription to avoid duplicates
                let exists: i64 = sqlx::query_scalar(
                    "SELECT COUNT(*) FROM profiles WHERE subscription_id = ? AND raw_uri = ?",
                )
                .bind(&id)
                .bind(&profile.raw_uri)
                .fetch_one(&state.db)
                .await?;

                if exists == 0 {
                    sqlx::query(
                        "INSERT INTO profiles \
                         (id, subscription_id, name, address, port, uuid, network, path, host, \
                          tls, sni, fingerprint, flow, raw_uri, created_at) \
                         VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
                    )
                    .bind(&profile.id)
                    .bind(&id)
                    .bind(&profile.name)
                    .bind(&profile.address)
                    .bind(profile.port)
                    .bind(&profile.uuid)
                    .bind(&profile.network)
                    .bind(&profile.path)
                    .bind(&profile.host)
                    .bind(profile.tls)
                    .bind(&profile.sni)
                    .bind(&profile.fingerprint)
                    .bind(&profile.flow)
                    .bind(&profile.raw_uri)
                    .bind(profile.created_at)
                    .execute(&state.db)
                    .await?;
                    inserted += 1;
                } else {
                    skipped += 1;
                }
            }
            Err(e) => {
                tracing::warn!("Skipping unparseable URI '{}': {}", uri, e);
                skipped += 1;
            }
        }
    }

    // Update last_fetched_at
    sqlx::query("UPDATE subscriptions SET last_fetched_at = ? WHERE id = ?")
        .bind(now)
        .bind(&id)
        .execute(&state.db)
        .await?;

    state.event_bus.publish(
        crate::services::event_bus::AppEvent::SubscriptionRefreshed {
            subscription_id: id.clone(),
            profile_count: inserted,
        },
    );

    Ok(Json(json!({
        "subscription_id": id,
        "total_uris": uris.len(),
        "inserted": inserted,
        "skipped":  skipped,
    })))
}
