use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Template {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    /// Raw Handlebars template string.
    pub body: String,
    /// Built-in templates are read-only and cannot be deleted.
    pub is_builtin: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Deserialize)]
pub struct CreateTemplateRequest {
    pub name: String,
    pub description: Option<String>,
    pub body: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTemplateRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub body: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct PreviewTemplateRequest {
    /// Profile IDs in outbound chain order.
    pub outbound_profile_ids: Vec<String>,
    /// Inbound IDs to include.
    pub inbound_ids: Vec<String>,
}
