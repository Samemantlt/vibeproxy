use base64::{engine::general_purpose, Engine as _};
use url::Url;

use crate::{error::AppError, models::profile::Profile};

/// Attempt to base64-decode subscription content.
/// Tries standard → URL-safe → URL-safe-no-pad, falls back to treating as plain text.
pub fn decode_subscription_content(raw: &str) -> String {
    let trimmed = raw.trim();

    // Try each engine separately (Engine trait is not dyn-compatible due to generic methods)
    macro_rules! try_decode {
        ($engine:expr) => {
            if let Ok(bytes) = $engine.decode(trimmed) {
                if let Ok(text) = String::from_utf8(bytes) {
                    if text.contains("://") {
                        return text;
                    }
                }
            }
        };
    }

    try_decode!(general_purpose::STANDARD);
    try_decode!(general_purpose::URL_SAFE);
    try_decode!(general_purpose::URL_SAFE_NO_PAD);

    trimmed.to_string()
}

/// Fetch and decode a subscription URL, returning raw URI lines.
pub async fn fetch_subscription_uris(url: &str, db: &sqlx::SqlitePool) -> Result<Vec<String>, AppError> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()?;

    let mut request = client
        .get(url)
        .header("User-Agent", "vibeproxy/0.1");

    // Load HWID configuration settings
    let hwid_enabled = crate::state::get_setting(db, "hwid_enabled")
        .await
        .unwrap_or_else(|| "false".to_string()) == "true";

    if hwid_enabled {
        let hwid_value = crate::state::get_setting(db, "hwid_value").await.unwrap_or_default();
        let device_os = crate::state::get_setting(db, "device_os").await.unwrap_or_default();
        let device_model = crate::state::get_setting(db, "device_model").await.unwrap_or_default();
        let device_os_version = crate::state::get_setting(db, "device_os_version").await.unwrap_or_default();
        let custom_system_params = crate::state::get_setting(db, "custom_system_params").await.unwrap_or_default();

        let mut final_hwid = hwid_value;
        let mut final_os = device_os;
        let mut final_model = device_model;
        let mut final_os_ver = device_os_version;

        if !custom_system_params.is_empty() {
            // e.g. hwid=custom_value,os=custom_os
            for pair in custom_system_params.split(',') {
                let parts: Vec<&str> = pair.split('=').map(|s| s.trim()).collect();
                if parts.len() == 2 {
                    match parts[0] {
                        "hwid" => final_hwid = parts[1].to_string(),
                        "os" => final_os = parts[1].to_string(),
                        "model" => final_model = parts[1].to_string(),
                        "os_version" | "version" | "ver_os" => final_os_ver = parts[1].to_string(),
                        _ => {}
                    }
                }
            }
        }

        if !final_hwid.is_empty() {
            request = request.header("x-hwid", final_hwid);
        }
        if !final_os.is_empty() {
            request = request.header("x-device-os", final_os);
        }
        if !final_model.is_empty() {
            request = request.header("x-device-model", final_model);
        }
        if !final_os_ver.is_empty() {
            request = request.header("x-ver-os", final_os_ver);
        }
    }

    let response = request.send().await?;

    let raw = response.text().await?;
    let content = decode_subscription_content(&raw);

    let uris: Vec<String> = content
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty() && l.contains("://"))
        .collect();

    Ok(uris)
}

/// Parse a single VLESS URI into a `Profile`.
/// Format: `vless://uuid@host:port?params#remark`
pub fn parse_vless_uri(uri: &str, subscription_id: Option<&str>) -> Result<Profile, AppError> {
    let url = Url::parse(uri).map_err(|e| AppError::Parse(e.to_string()))?;

    if url.scheme() != "vless" {
        return Err(AppError::Parse(format!(
            "Unsupported scheme '{}', expected 'vless'",
            url.scheme()
        )));
    }

    let uuid = url.username().to_string();
    if uuid.is_empty() {
        return Err(AppError::Parse("VLESS URI missing UUID".to_string()));
    }

    let address = url
        .host_str()
        .ok_or_else(|| AppError::Parse("VLESS URI missing host".to_string()))?
        .to_string();

    let port = url
        .port()
        .ok_or_else(|| AppError::Parse("VLESS URI missing port".to_string()))? as i64;

    // Collect all query params
    let params: std::collections::HashMap<String, String> =
        url.query_pairs().into_owned().collect();

    let network = params
        .get("type")
        .cloned()
        .unwrap_or_else(|| "tcp".to_string());

    let security = params.get("security").map(|s| s.as_str()).unwrap_or("none");
    let tls = matches!(security, "tls" | "reality");

    let sni = params.get("sni").cloned();
    let fingerprint = params.get("fp").cloned();
    let path = params.get("path").cloned();
    let host = params.get("host").cloned();
    let flow = params.get("flow").cloned();

    // Percent-decode the fragment (remark / display name)
    let name = url
        .fragment()
        .map(|f| urlencoding::decode(f).unwrap_or_else(|_| f.into()).into_owned())
        .filter(|s| !s.is_empty());

    Ok(Profile {
        id: uuid::Uuid::new_v4().to_string(),
        subscription_id: subscription_id.map(|s| s.to_string()),
        name,
        address,
        port,
        uuid,
        network: Some(network),
        path,
        host,
        tls,
        sni,
        fingerprint,
        flow,
        raw_uri: uri.to_string(),
        created_at: now_unix(),
    })
}

pub fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

// ---------------------------------------------------------------------------
// Unit tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    fn vless_tcp() -> &'static str {
        "vless://bc489e95-7ad2-4e2a-b51d-ef2d0a7e1e31@us1.example.com:443?type=tcp&security=none#US-1"
    }

    fn vless_ws_tls() -> &'static str {
        "vless://bc489e95-7ad2-4e2a-b51d-ef2d0a7e1e31@jp1.example.com:443\
         ?type=ws&security=tls&sni=jp1.example.com&fp=chrome&path=%2Fwspath&host=jp1.example.com\
         #Japan%201"
    }

    fn vless_grpc() -> &'static str {
        "vless://aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee@grpc.example.com:443\
         ?type=grpc&security=tls&serviceName=my-grpc&sni=grpc.example.com\
         #gRPC-Node"
    }

    #[test]
    fn parse_tcp_uri() {
        let p = parse_vless_uri(vless_tcp(), Some("sub-1")).unwrap();
        assert_eq!(p.address, "us1.example.com");
        assert_eq!(p.port, 443);
        assert_eq!(p.uuid, "bc489e95-7ad2-4e2a-b51d-ef2d0a7e1e31");
        assert_eq!(p.network.as_deref(), Some("tcp"));
        assert!(!p.tls);
        assert_eq!(p.name.as_deref(), Some("US-1"));
        assert_eq!(p.subscription_id.as_deref(), Some("sub-1"));
    }

    #[test]
    fn parse_ws_tls_uri() {
        let p = parse_vless_uri(vless_ws_tls(), None).unwrap();
        assert_eq!(p.address, "jp1.example.com");
        assert!(p.tls);
        assert_eq!(p.network.as_deref(), Some("ws"));
        assert_eq!(p.path.as_deref(), Some("/wspath"));
        assert_eq!(p.sni.as_deref(), Some("jp1.example.com"));
        assert_eq!(p.fingerprint.as_deref(), Some("chrome"));
        assert_eq!(p.name.as_deref(), Some("Japan 1"));
    }

    #[test]
    fn parse_grpc_uri() {
        let p = parse_vless_uri(vless_grpc(), None).unwrap();
        assert_eq!(p.network.as_deref(), Some("grpc"));
        assert!(p.tls);
        assert_eq!(p.name.as_deref(), Some("gRPC-Node"));
    }

    #[test]
    fn reject_non_vless() {
        assert!(parse_vless_uri("vmess://abc", None).is_err());
    }

    #[test]
    fn reject_missing_host() {
        assert!(parse_vless_uri("vless://uuid@", None).is_err());
    }

    #[test]
    fn decode_base64_subscription() {
        let raw_uris = "vless://uuid@host:443?type=tcp#Test";
        let encoded = general_purpose::STANDARD.encode(raw_uris);
        let decoded = decode_subscription_content(&encoded);
        assert!(decoded.contains("vless://"));
    }

    #[test]
    fn decode_plain_text_subscription() {
        let plain = "vless://uuid@host:443?type=tcp#Test\nvless://uuid2@host2:80?type=ws#Test2";
        let decoded = decode_subscription_content(plain);
        assert_eq!(decoded, plain);
    }
}
