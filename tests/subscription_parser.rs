/// Integration tests for the subscription parser and fetch helpers.
/// These run purely in-process, no network required.
use vibeproxy::services::subscription::{
    decode_subscription_content, parse_vless_uri, now_unix,
};

#[test]
fn parse_full_ws_tls_uri() {
    let uri = "vless://bc489e95-7ad2-4e2a-b51d-ef2d0a7e1e31@jp.example.com:443\
               ?type=ws&security=tls&sni=jp.example.com&fp=chrome\
               &path=%2Fwspath&host=jp.example.com\
               #Japan%20Node";

    let p = parse_vless_uri(uri, Some("sub-001")).unwrap();
    assert_eq!(p.address,               "jp.example.com");
    assert_eq!(p.port,                  443);
    assert_eq!(p.uuid,                  "bc489e95-7ad2-4e2a-b51d-ef2d0a7e1e31");
    assert_eq!(p.network.as_deref(),    Some("ws"));
    assert!(p.tls);
    assert_eq!(p.sni.as_deref(),        Some("jp.example.com"));
    assert_eq!(p.fingerprint.as_deref(), Some("chrome"));
    assert_eq!(p.path.as_deref(),       Some("/wspath"));
    assert_eq!(p.host.as_deref(),       Some("jp.example.com"));
    assert_eq!(p.name.as_deref(),       Some("Japan Node"));
    assert_eq!(p.subscription_id.as_deref(), Some("sub-001"));
    assert!(!p.raw_uri.is_empty());
}

#[test]
fn parse_tcp_no_tls() {
    let uri = "vless://aaaaaaaa-bbbb-cccc-dddd-ffffffffffff@us.example.com:80\
               ?type=tcp&security=none#US";
    let p = parse_vless_uri(uri, None).unwrap();
    assert!(!p.tls);
    assert_eq!(p.network.as_deref(), Some("tcp"));
    assert_eq!(p.name.as_deref(), Some("US"));
}

#[test]
fn parse_grpc_uri() {
    let uri = "vless://aaaaaaaa-bbbb-cccc-dddd-ffffffffffff@grpc.example.com:443\
               ?type=grpc&security=tls&serviceName=grpc-svc&sni=grpc.example.com\
               #gRPC";
    let p = parse_vless_uri(uri, None).unwrap();
    assert_eq!(p.network.as_deref(), Some("grpc"));
    assert!(p.tls);
}

#[test]
fn parse_missing_port_returns_error() {
    // port omitted — should fail
    let uri = "vless://uuid@host.com?type=tcp";
    assert!(parse_vless_uri(uri, None).is_err());
}

#[test]
fn parse_wrong_scheme_returns_error() {
    let uri = "vmess://abc@host.com:443";
    assert!(parse_vless_uri(uri, None).is_err());
}

#[test]
fn decode_base64_standard() {
    use base64::{engine::general_purpose, Engine as _};
    let original = "vless://uuid@host:443?type=tcp#Test";
    let encoded = general_purpose::STANDARD.encode(original);
    let decoded = decode_subscription_content(&encoded);
    assert_eq!(decoded.trim(), original);
}

#[test]
fn decode_base64_url_safe_no_pad() {
    use base64::{engine::general_purpose, Engine as _};
    let original = "vless://uuid@host:443?type=tcp#A\nvless://uuid2@host2:80?type=ws#B";
    let encoded = general_purpose::URL_SAFE_NO_PAD.encode(original);
    let decoded = decode_subscription_content(&encoded);
    assert!(decoded.contains("vless://"));
    assert!(decoded.contains("host:443"));
}

#[test]
fn decode_plain_text_fallback() {
    let plain = "vless://uuid@host:443?type=tcp#Test";
    let decoded = decode_subscription_content(plain);
    assert_eq!(decoded, plain);
}

#[test]
fn now_unix_is_recent() {
    let ts = now_unix();
    // 2024-01-01 in seconds ≈ 1_704_000_000
    assert!(ts > 1_704_000_000);
}
