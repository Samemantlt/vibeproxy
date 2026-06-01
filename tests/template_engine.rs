/// Integration tests for the Handlebars template engine and context builder.
use vibeproxy::services::template_engine::{build_template_context, TemplateEngine};
use vibeproxy::models::{inbound::Inbound, profile::Profile};
use vibeproxy::services::subscription::now_unix;

fn profile(addr: &str, tls: bool, net: &str) -> Profile {
    Profile {
        id: uuid::Uuid::new_v4().to_string(),
        subscription_id: None,
        name: Some(addr.to_string()),
        address: addr.to_string(),
        port: 443,
        uuid: "test-uuid".to_string(),
        network: Some(net.to_string()),
        path: Some("/ws".to_string()),
        host: Some(addr.to_string()),
        tls,
        sni: Some(addr.to_string()),
        fingerprint: Some("chrome".to_string()),
        flow: None,
        raw_uri: format!("vless://test@{}:443", addr),
        created_at: now_unix(),
    }
}

fn inbound(proto: &str, port: i64) -> Inbound {
    Inbound {
        id: uuid::Uuid::new_v4().to_string(),
        label: None,
        protocol: proto.to_string(),
        bind: "127.0.0.1".to_string(),
        port,
        created_at: now_unix(),
    }
}

#[test]
fn single_outbound_no_chain() {
    let profiles = vec![profile("us.example.com", true, "ws")];
    let ctx = build_template_context("s1", &[], &profiles);
    assert_eq!(ctx["outbounds"][0]["tag"], "out-0");
    assert!(ctx["outbounds"][0]["next_tag"].is_null());
}

#[test]
fn two_outbounds_chain_wired() {
    let profiles = vec![
        profile("hop1.example.com", true, "ws"),
        profile("hop2.example.com", false, "tcp"),
    ];
    let ctx = build_template_context("s2", &[], &profiles);
    assert_eq!(ctx["outbounds"][0]["next_tag"], "out-1");
    assert!(ctx["outbounds"][1]["next_tag"].is_null());
}

#[test]
fn three_outbounds_full_chain() {
    let profiles = vec![
        profile("a.example.com", true, "ws"),
        profile("b.example.com", true, "ws"),
        profile("c.example.com", false, "tcp"),
    ];
    let ctx = build_template_context("s3", &[], &profiles);
    assert_eq!(ctx["outbounds"][0]["next_tag"], "out-1");
    assert_eq!(ctx["outbounds"][1]["next_tag"], "out-2");
    assert!(ctx["outbounds"][2]["next_tag"].is_null());
}

#[test]
fn inbounds_in_context() {
    let inbounds = vec![inbound("socks", 1080), inbound("http", 8080)];
    let ctx = build_template_context("s4", &inbounds, &[]);
    let arr = ctx["inbounds"].as_array().unwrap();
    assert_eq!(arr.len(), 2);
    assert_eq!(arr[0]["type"], "socks");
    assert_eq!(arr[0]["port"], 1080);
    assert_eq!(arr[1]["type"], "http");
}

#[test]
fn render_address_and_port() {
    let engine = TemplateEngine::new();
    let profiles = vec![profile("render.example.com", true, "tcp")];
    let ctx = build_template_context("s5", &[], &profiles);
    let tpl = r#"{"addr":"{{outbounds.[0].address}}","port":{{outbounds.[0].port}}}"#;
    let out = engine.render(tpl, &ctx).unwrap();
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["addr"], "render.example.com");
    assert_eq!(v["port"], 443);
}

#[test]
fn render_tls_conditional_true() {
    let engine = TemplateEngine::new();
    let ctx = build_template_context("s6", &[], &[profile("x.com", true, "ws")]);
    let out = engine
        .render(r#"{{#if outbounds.[0].tls}}tls{{else}}none{{/if}}"#, &ctx)
        .unwrap();
    assert_eq!(out, "tls");
}

#[test]
fn render_tls_conditional_false() {
    let engine = TemplateEngine::new();
    let ctx = build_template_context("s7", &[], &[profile("x.com", false, "tcp")]);
    let out = engine
        .render(r#"{{#if outbounds.[0].tls}}tls{{else}}none{{/if}}"#, &ctx)
        .unwrap();
    assert_eq!(out, "none");
}

#[test]
fn render_proxy_settings_only_for_chained() {
    let engine = TemplateEngine::new();
    let profiles = vec![
        profile("hop1.com", true, "ws"),
        profile("hop2.com", false, "tcp"),
    ];
    let ctx = build_template_context("s8", &[], &profiles);
    let tpl = r#"{{#each outbounds}}{{this.tag}}:{{#if this.next_tag}}{{this.next_tag}}{{else}}null{{/if}} {{/each}}"#;
    let out = engine.render(tpl, &ctx).unwrap().trim().to_string();
    assert!(out.contains("out-0:out-1"));
    assert!(out.contains("out-1:null"));
}

#[test]
fn render_each_inbounds_comma_separated() {
    let engine = TemplateEngine::new();
    let ins = vec![inbound("socks", 1080), inbound("http", 8080)];
    let ctx = build_template_context("s9", &ins, &[]);
    let tpl = r#"[{{#each inbounds}}{{this.port}}{{#unless @last}},{{/unless}}{{/each}}]"#;
    let out = engine.render(tpl, &ctx).unwrap();
    assert_eq!(out, "[1080,8080]");
}

#[test]
fn render_builtin_tcp_template_produces_valid_json() {
    let engine = TemplateEngine::new();
    let tpl_body = include_str!("../templates/single_vless_tcp.hbs");
    let profiles = vec![profile("us.example.com", false, "tcp")];
    let ins = vec![inbound("socks", 1080)];
    let ctx = build_template_context("s10", &ins, &profiles);
    let out = engine.render(tpl_body, &ctx).unwrap();
    let parsed: Result<serde_json::Value, _> = serde_json::from_str(&out);
    assert!(parsed.is_ok(), "Rendered TCP template is not valid JSON:\n{}", out);
}

#[test]
fn render_builtin_ws_tls_template_produces_valid_json() {
    let engine = TemplateEngine::new();
    let tpl_body = include_str!("../templates/single_vless_ws_tls.hbs");
    let profiles = vec![profile("jp.example.com", true, "ws")];
    let ins = vec![inbound("socks", 1080), inbound("http", 8080)];
    let ctx = build_template_context("s11", &ins, &profiles);
    let out = engine.render(tpl_body, &ctx).unwrap();
    let parsed: Result<serde_json::Value, _> = serde_json::from_str(&out);
    assert!(parsed.is_ok(), "Rendered WS+TLS template is not valid JSON:\n{}", out);
}

#[test]
fn render_chain_template_two_hops_valid_json() {
    let engine = TemplateEngine::new();
    let tpl_body = include_str!("../templates/chain_vless_warp.hbs");
    let profiles = vec![
        profile("hop1.example.com", true, "ws"),
        profile("hop2.example.com", false, "tcp"),
    ];
    let ins = vec![inbound("socks", 1080)];
    let ctx = build_template_context("s12", &ins, &profiles);
    let out = engine.render(tpl_body, &ctx).unwrap();
    let parsed: Result<serde_json::Value, _> = serde_json::from_str(&out);
    assert!(parsed.is_ok(), "Rendered chain template is not valid JSON:\n{}", out);

    let v = parsed.unwrap();
    // First outbound should have proxySettings pointing to out-1
    let outbounds = v["outbounds"].as_array().unwrap();
    let first = outbounds.iter().find(|o| o["tag"] == "out-0").unwrap();
    assert_eq!(first["proxySettings"]["tag"], "out-1");
}
