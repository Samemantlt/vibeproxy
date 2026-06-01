use handlebars::Handlebars;
use serde_json::{json, Value};

use crate::{
    error::AppError,
    models::{inbound::Inbound, profile::Profile},
};

pub struct TemplateEngine {
    handlebars: Handlebars<'static>,
}

impl TemplateEngine {
    pub fn new() -> Self {
        let mut handlebars = Handlebars::new();
        handlebars.set_strict_mode(false);
        Self { handlebars }
    }

    /// Render a Handlebars template with the given session context.
    pub fn render(&self, template_body: &str, context: &Value) -> Result<String, AppError> {
        Ok(self.handlebars.render_template(template_body, context)?)
    }

    /// Validate that a template string is syntactically parseable by Handlebars.
    /// Uses register_template_string which parses without rendering.
    pub fn validate(&self, template_body: &str) -> Result<(), AppError> {
        let mut hb = Handlebars::new();
        hb.register_template_string("_validate", template_body)
            .map_err(|e| AppError::BadRequest(format!("Template syntax error: {}", e)))?;
        Ok(())
    }
}

impl Default for TemplateEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// Build the Handlebars rendering context for a session.
///
/// - `inbounds`: all inbound endpoints attached to the session.
/// - `profiles`: outbound profiles **in chain order** (index 0 = first hop).
///
/// The `next_tag` field is automatically injected for every outbound except the last,
/// enabling `{{#if this.next_tag}}...{{/if}}` wiring in templates.
pub fn build_template_context(
    session_id: &str,
    inbounds: &[Inbound],
    profiles: &[Profile],
) -> Value {
    let inbounds_json: Vec<Value> = inbounds
        .iter()
        .map(|i| {
            json!({
                "id":    i.id,
                "type":  i.protocol,
                "port":  i.port,
                "bind":  i.bind,
                "label": i.label.as_deref().unwrap_or(""),
            })
        })
        .collect();

    let outbounds_json: Vec<Value> = profiles
        .iter()
        .enumerate()
        .map(|(idx, p)| {
            let next_tag: Value = if idx < profiles.len() - 1 {
                format!("out-{}", idx + 1).into()
            } else {
                Value::Null
            };

            // Parse raw_uri to extract query parameters for TLS / REALITY security
            let parsed_url = url::Url::parse(&p.raw_uri).ok();
            
            let security = parsed_url.as_ref()
                .and_then(|u| u.query_pairs().into_owned().find(|(k, _)| k == "security").map(|(_, v)| v))
                .unwrap_or_else(|| if p.tls { "tls".to_string() } else { "none".to_string() });

            let pbk = parsed_url.as_ref()
                .and_then(|u| u.query_pairs().into_owned().find(|(k, _)| k == "pbk" || k == "publickey").map(|(_, v)| v))
                .unwrap_or_default();

            let sid = parsed_url.as_ref()
                .and_then(|u| u.query_pairs().into_owned().find(|(k, _)| k == "sid" || k == "shortid").map(|(_, v)| v))
                .unwrap_or_default();

            let spx = parsed_url.as_ref()
                .and_then(|u| u.query_pairs().into_owned().find(|(k, _)| k == "spx" || k == "spiderx").map(|(_, v)| v))
                .unwrap_or_default();

            let is_reality = security == "reality";
            let is_tls = security == "tls";

            json!({
                "index":       idx,
                "tag":         format!("out-{}", idx),
                "next_tag":    next_tag,
                "address":     p.address,
                "port":        p.port,
                "uuid":        p.uuid,
                "network":     p.network.as_deref().unwrap_or("tcp"),
                "path":        p.path.as_deref().unwrap_or(""),
                "host":        p.host.as_deref().unwrap_or(""),
                "tls":         p.tls,
                "sni":         p.sni.as_deref().unwrap_or(""),
                "fingerprint": p.fingerprint.as_deref().unwrap_or(""),
                "flow":        p.flow.as_deref().unwrap_or(""),
                "security":    security,
                "pbk":         pbk,
                "sid":         sid,
                "spx":         spx,
                "is_reality":  is_reality,
                "is_tls":      is_tls,
            })
        })
        .collect();

    json!({
        "session_id": session_id,
        "inbounds":   inbounds_json,
        "outbounds":  outbounds_json,
    })
}

// ---------------------------------------------------------------------------
// Unit tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::subscription::now_unix;

    fn make_profile(address: &str, tls: bool, network: &str) -> Profile {
        Profile {
            id: uuid::Uuid::new_v4().to_string(),
            subscription_id: None,
            name: Some(address.to_string()),
            address: address.to_string(),
            port: 443,
            uuid: "test-uuid-1234".to_string(),
            network: Some(network.to_string()),
            path: Some("/ws".to_string()),
            host: Some(address.to_string()),
            tls,
            sni: Some(address.to_string()),
            fingerprint: Some("chrome".to_string()),
            flow: None,
            raw_uri: format!("vless://test@{}:443", address),
            created_at: now_unix(),
        }
    }

    fn make_inbound(protocol: &str, port: i64) -> Inbound {
        Inbound {
            id: uuid::Uuid::new_v4().to_string(),
            label: None,
            protocol: protocol.to_string(),
            bind: "127.0.0.1".to_string(),
            port,
            created_at: now_unix(),
        }
    }

    #[test]
    fn context_single_outbound_has_null_next_tag() {
        let profiles = vec![make_profile("us1.example.com", true, "ws")];
        let inbounds = vec![make_inbound("socks", 1080)];
        let ctx = build_template_context("sess-1", &inbounds, &profiles);

        let out = &ctx["outbounds"][0];
        assert_eq!(out["tag"], "out-0");
        assert!(out["next_tag"].is_null());
        assert_eq!(out["tls"], true);
    }

    #[test]
    fn context_chained_outbounds_have_next_tags() {
        let profiles = vec![
            make_profile("hop1.example.com", true, "ws"),
            make_profile("hop2.example.com", false, "tcp"),
        ];
        let inbounds = vec![make_inbound("socks", 1080), make_inbound("http", 8080)];
        let ctx = build_template_context("sess-2", &inbounds, &profiles);

        let out0 = &ctx["outbounds"][0];
        let out1 = &ctx["outbounds"][1];

        assert_eq!(out0["tag"], "out-0");
        assert_eq!(out0["next_tag"], "out-1");
        assert!(out1["next_tag"].is_null());
        assert_eq!(ctx["inbounds"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn render_minimal_template() {
        let engine = TemplateEngine::new();
        let profiles = vec![make_profile("us1.example.com", true, "tcp")];
        let inbounds = vec![make_inbound("socks", 1080)];
        let ctx = build_template_context("sess-x", &inbounds, &profiles);

        let tpl = r#"{"address":"{{outbounds.[0].address}}","port":{{outbounds.[0].port}}}"#;
        let rendered = engine.render(tpl, &ctx).unwrap();
        let parsed: Value = serde_json::from_str(&rendered).unwrap();
        assert_eq!(parsed["address"], "us1.example.com");
        assert_eq!(parsed["port"], 443);
    }

    #[test]
    fn render_each_inbounds() {
        let engine = TemplateEngine::new();
        let inbounds = vec![make_inbound("socks", 1080), make_inbound("http", 8080)];
        let ctx = build_template_context("s", &inbounds, &[]);

        let tpl = r#"[{{#each inbounds}}{{this.port}}{{#unless @last}},{{/unless}}{{/each}}]"#;
        let rendered = engine.render(tpl, &ctx).unwrap();
        assert_eq!(rendered, "[1080,8080]");
    }

    #[test]
    fn render_conditional_tls() {
        let engine = TemplateEngine::new();
        let profiles = vec![make_profile("tls.example.com", true, "ws")];
        let ctx = build_template_context("s", &[], &profiles);

        let tpl = r#"{{#if outbounds.[0].tls}}yes{{else}}no{{/if}}"#;
        let rendered = engine.render(tpl, &ctx).unwrap();
        assert_eq!(rendered, "yes");
    }

    #[test]
    fn render_chain_proxy_settings() {
        let engine = TemplateEngine::new();
        let profiles = vec![
            make_profile("hop1.example.com", true, "ws"),
            make_profile("hop2.example.com", true, "ws"),
        ];
        let ctx = build_template_context("s", &[], &profiles);

        let tpl = r#"{{#each outbounds}}{{#if this.next_tag}}"proxySettings":{"tag":"{{this.next_tag}}"}{{/if}}{{/each}}"#;
        let rendered = engine.render(tpl, &ctx).unwrap();
        assert!(rendered.contains("out-1"));
        assert!(!rendered.contains("out-2")); // no third hop
    }
}
