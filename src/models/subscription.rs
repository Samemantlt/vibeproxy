use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Subscription {
    pub id: String,
    pub name: String,
    pub url: String,
    pub last_fetched_at: Option<i64>,
    pub created_at: i64,
}

#[derive(Debug, Deserialize)]
pub struct CreateSubscriptionRequest {
    pub name: String,
    pub url: String,
}

#[derive(Debug, Serialize)]
pub struct SubscriptionWithCount {
    #[serde(flatten)]
    pub subscription: Subscription,
    pub profile_count: i64,
}
