use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Inbound {
    pub id: String,
    pub label: Option<String>,
    /// socks | http
    pub protocol: String,
    pub bind: String,
    pub port: i64,
    pub created_at: i64,
}

#[derive(Debug, Deserialize)]
pub struct CreateInboundRequest {
    pub label: Option<String>,
    pub protocol: String,
    pub bind: Option<String>,
    pub port: i64,
}

#[derive(Debug, Deserialize)]
pub struct UpdateInboundRequest {
    pub label: Option<String>,
    pub protocol: Option<String>,
    pub bind: Option<String>,
    pub port: Option<i64>,
}
