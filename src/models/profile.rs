use serde::{Deserialize, Serialize};

/// A parsed VLESS endpoint stored in the database.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Profile {
    pub id: String,
    pub subscription_id: Option<String>,
    /// Human-readable name from the URI fragment (remark).
    pub name: Option<String>,
    pub address: String,
    pub port: i64,
    pub uuid: String,
    /// Network type: tcp | ws | grpc | h2 | httpupgrade
    pub network: Option<String>,
    pub path: Option<String>,
    pub host: Option<String>,
    /// Whether TLS is enabled (stored as 0/1 in SQLite).
    pub tls: bool,
    pub sni: Option<String>,
    pub fingerprint: Option<String>,
    pub flow: Option<String>,
    pub raw_uri: String,
    pub created_at: i64,
}

#[derive(Debug, Deserialize)]
pub struct ListProfilesQuery {
    pub subscription_id: Option<String>,
}
