use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Session {
    pub id: String,
    pub name: Option<String>,
    pub template_id: Option<String>,
    /// running | stopped | crashed
    pub status: String,
    pub started_at: i64,
    pub stopped_at: Option<i64>,
    pub rendered_config: Option<String>,
}

/// Full session detail including related inbound and outbound IDs.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionDetail {
    #[serde(flatten)]
    pub session: Session,
    /// Ordered outbound profile IDs (index 0 = first hop).
    pub outbound_profile_ids: Vec<String>,
    pub inbound_ids: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateSessionRequest {
    pub name: Option<String>,
    pub template_id: String,
    /// Inbound endpoint IDs to attach.
    pub inbound_ids: Vec<String>,
    /// VLESS profile IDs in outbound chain order (index 0 = first hop).
    pub outbound_profile_ids: Vec<String>,
}
