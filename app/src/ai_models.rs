//! AI provider model discovery: URL construction, defensive response parsing
//! and the in-memory cache. Kept pure (no network) so it is unit-testable; the
//! dialog owns the transport.

use std::collections::HashMap;
use std::hash::{Hash, Hasher};

/// One model advertised by an endpoint.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AiModelInfo {
    pub id: String,
    pub display_name: Option<String>,
}

/// Upper bound on a discovered list, so a provider returning thousands of
/// entries cannot wedge the combo box.
pub const MAX_MODELS: usize = 500;

/// `GET` URL that lists models. OpenAI-compatible bases already end in `/v1`;
/// Anthropic bases do not, so `/v1/models` is appended there.
pub fn models_url(base_url: &str, anthropic: bool) -> String {
    let base = base_url.trim().trim_end_matches('/');
    if anthropic {
        format!("{base}/v1/models")
    } else {
        format!("{base}/models")
    }
}

/// Parses both provider shapes: `{"data":[{"id":"…","display_name":"…"}]}`
/// (Anthropic) and `{"data":[{"id":"…"}]}` (OpenAI). Unknown fields are
/// ignored, entries without an id are dropped, the list is sorted by id and
/// capped at [`MAX_MODELS`].
pub fn parse_models_response(json: &str) -> Result<Vec<AiModelInfo>, String> {
    let value: serde_json::Value =
        serde_json::from_str(json).map_err(|e| format!("invalid model list: {e}"))?;
    let data = value
        .get("data")
        .and_then(|data| data.as_array())
        .ok_or_else(|| "model list has no data array".to_string())?;
    let mut models: Vec<AiModelInfo> = data
        .iter()
        .filter_map(|entry| {
            let id = entry.get("id")?.as_str()?.to_string();
            let display_name = entry
                .get("display_name")
                .and_then(|name| name.as_str())
                .map(str::to_owned);
            Some(AiModelInfo { id, display_name })
        })
        .collect();
    models.sort_by(|a, b| a.id.cmp(&b.id));
    models.dedup_by(|a, b| a.id == b.id);
    models.truncate(MAX_MODELS);
    Ok(models)
}

/// Stable cache identity for `(base_url, key)`. The key is hashed, so the
/// cache never holds the secret itself.
pub fn discovery_cache_key(base_url: &str, key: &str) -> String {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    key.hash(&mut hasher);
    format!(
        "{}#{:016x}",
        base_url.trim().trim_end_matches('/'),
        hasher.finish()
    )
}

/// Session cache of discovered model lists, one entry per endpoint + key.
#[derive(Clone, Debug, Default)]
pub struct ModelDiscoveryCache {
    entries: HashMap<String, Vec<AiModelInfo>>,
}

impl ModelDiscoveryCache {
    pub fn get(&self, base_url: &str, key: &str) -> Option<&[AiModelInfo]> {
        self.entries
            .get(&discovery_cache_key(base_url, key))
            .map(Vec::as_slice)
    }

    pub fn insert(&mut self, base_url: &str, key: &str, models: Vec<AiModelInfo>) {
        self.entries
            .insert(discovery_cache_key(base_url, key), models);
    }
}

/// Which request dialect an endpoint speaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum AiApiStyle {
    OpenAiCompatible,
    AnthropicMessages,
}

/// Anthropic's own host speaks the Messages API; everything else is treated
/// as OpenAI-compatible.
pub fn detect_api_style(base_url: &str) -> AiApiStyle {
    if base_url.contains("anthropic") {
        AiApiStyle::AnthropicMessages
    } else {
        AiApiStyle::OpenAiCompatible
    }
}

/// A fully constructed chat request: URL, headers and JSON body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AiChatRequest {
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

/// Builds the chat request for `style`. OpenAI-compatible:
/// `POST {base}/chat/completions` with `Authorization: Bearer`. Anthropic:
/// `POST {base}/v1/messages` with `x-api-key` and `anthropic-version`.
pub fn build_chat_request(
    style: AiApiStyle,
    base_url: &str,
    key: &str,
    model: &str,
    system: &str,
    user: &str,
) -> AiChatRequest {
    let base = base_url.trim().trim_end_matches('/');
    match style {
        AiApiStyle::OpenAiCompatible => AiChatRequest {
            url: format!("{base}/chat/completions"),
            headers: vec![
                ("Content-Type".to_string(), "application/json".to_string()),
                ("Authorization".to_string(), format!("Bearer {key}")),
            ],
            body: serde_json::json!({
                "model": model,
                "messages": [
                    {"role": "system", "content": system},
                    {"role": "user", "content": user},
                ],
            })
            .to_string(),
        },
        AiApiStyle::AnthropicMessages => AiChatRequest {
            url: format!("{base}/v1/messages"),
            headers: vec![
                ("Content-Type".to_string(), "application/json".to_string()),
                ("x-api-key".to_string(), key.to_string()),
                ("anthropic-version".to_string(), "2023-06-01".to_string()),
            ],
            body: serde_json::json!({
                "model": model,
                "max_tokens": 1024,
                "system": system,
                "messages": [{"role": "user", "content": user}],
            })
            .to_string(),
        },
    }
}

/// Pulls the assistant text out of either provider's response shape.
pub fn extract_reply(style: AiApiStyle, json: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(json).ok()?;
    match style {
        AiApiStyle::OpenAiCompatible => value
            .get("choices")?
            .get(0)?
            .get("message")?
            .get("content")?
            .as_str()
            .map(str::to_owned),
        AiApiStyle::AnthropicMessages => {
            let blocks = value.get("content")?.as_array()?;
            let text: Vec<&str> = blocks
                .iter()
                .filter_map(|block| block.get("text").and_then(|text| text.as_str()))
                .collect();
            if text.is_empty() {
                None
            } else {
                Some(text.join(""))
            }
        }
    }
}

/// Static warning for an endpoint the browser build cannot reach. CORS is
/// only observable at request time, but mixed content is knowable up front.
pub fn endpoint_warning(base_url: &str, page_is_https: bool) -> Option<&'static str> {
    let base = base_url.trim().to_ascii_lowercase();
    if !page_is_https || !base.starts_with("http://") {
        return None;
    }
    // Browsers treat the loopback as potentially trustworthy.
    if base.contains("localhost") || base.contains("127.0.0.1") {
        return None;
    }
    Some(
        "This page is served over HTTPS, so the browser will block this plain-HTTP endpoint (mixed content). Use the desktop app or an HTTPS endpoint.",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn models_url_follows_the_provider_style() {
        assert_eq!(
            models_url("http://localhost:1234/v1/", false),
            "http://localhost:1234/v1/models"
        );
        assert_eq!(
            models_url("https://api.anthropic.com", true),
            "https://api.anthropic.com/v1/models"
        );
        assert_eq!(
            models_url("  https://x.dev/v1  ", false),
            "https://x.dev/v1/models"
        );
    }

    #[test]
    fn parses_both_provider_shapes_and_ignores_junk() {
        let openai =
            r#"{"object":"list","data":[{"id":"b","object":"model"},{"id":"a"},{"no_id":true}]}"#;
        assert_eq!(
            parse_models_response(openai).unwrap(),
            vec![
                AiModelInfo {
                    id: "a".into(),
                    display_name: None
                },
                AiModelInfo {
                    id: "b".into(),
                    display_name: None
                },
            ]
        );
        let anthropic = r#"{"data":[{"id":"claude-x","display_name":"Claude X"}]}"#;
        assert_eq!(
            parse_models_response(anthropic).unwrap()[0]
                .display_name
                .as_deref(),
            Some("Claude X")
        );
        assert!(parse_models_response("not json").is_err());
        assert!(parse_models_response(r#"{"data":[]}"#).unwrap().is_empty());
        assert!(parse_models_response(r#"{"nope":1}"#).is_err());
    }

    #[test]
    fn model_lists_are_sorted_deduped_and_capped() {
        let many: Vec<String> = (0..MAX_MODELS + 20)
            .map(|i| format!(r#"{{"id":"m{i:04}"}}"#))
            .collect();
        let json = format!(r#"{{"data":[{}]}}"#, many.join(","));
        assert_eq!(parse_models_response(&json).unwrap().len(), MAX_MODELS);
        let dup = r#"{"data":[{"id":"x"},{"id":"x"}]}"#;
        assert_eq!(parse_models_response(dup).unwrap().len(), 1);
    }

    #[test]
    fn chat_requests_follow_each_provider_dialect() {
        let openai = build_chat_request(
            AiApiStyle::OpenAiCompatible,
            "http://localhost:1234/v1/",
            "sk-1",
            "gpt-x",
            "sys",
            "hello",
        );
        assert_eq!(openai.url, "http://localhost:1234/v1/chat/completions");
        assert!(
            openai
                .headers
                .contains(&("Authorization".to_string(), "Bearer sk-1".to_string()))
        );
        let body: serde_json::Value = serde_json::from_str(&openai.body).unwrap();
        assert_eq!(body["messages"][1]["content"], "hello");
        assert_eq!(body["model"], "gpt-x");

        let anthropic = build_chat_request(
            AiApiStyle::AnthropicMessages,
            "https://api.anthropic.com",
            "ak-1",
            "claude-x",
            "sys",
            "hello",
        );
        assert_eq!(anthropic.url, "https://api.anthropic.com/v1/messages");
        assert!(
            anthropic
                .headers
                .contains(&("x-api-key".to_string(), "ak-1".to_string()))
        );
        assert!(
            anthropic
                .headers
                .iter()
                .any(|(name, _)| name == "anthropic-version")
        );
        let body: serde_json::Value = serde_json::from_str(&anthropic.body).unwrap();
        assert_eq!(body["max_tokens"], 1024);
        assert_eq!(body["system"], "sys");
        assert_eq!(body["messages"][0]["content"], "hello");
        assert_eq!(
            detect_api_style("https://api.anthropic.com"),
            AiApiStyle::AnthropicMessages
        );
        assert_eq!(
            detect_api_style("http://localhost:11434/v1"),
            AiApiStyle::OpenAiCompatible
        );
    }

    #[test]
    fn replies_parse_from_both_provider_shapes() {
        let openai = r#"{"choices":[{"message":{"role":"assistant","content":"hi there"}}]}"#;
        assert_eq!(
            extract_reply(AiApiStyle::OpenAiCompatible, openai).as_deref(),
            Some("hi there")
        );
        let anthropic =
            r#"{"content":[{"type":"text","text":"part one "},{"type":"text","text":"part two"}]}"#;
        assert_eq!(
            extract_reply(AiApiStyle::AnthropicMessages, anthropic).as_deref(),
            Some("part one part two")
        );
        // Provider error objects and junk yield no reply.
        assert_eq!(
            extract_reply(
                AiApiStyle::OpenAiCompatible,
                r#"{"error":{"message":"bad key"}}"#
            ),
            None
        );
        assert_eq!(
            extract_reply(AiApiStyle::AnthropicMessages, "not json"),
            None
        );
    }

    #[test]
    fn endpoint_warnings_cover_mixed_content_only() {
        assert_eq!(endpoint_warning("https://api.anthropic.com", true), None);
        assert!(endpoint_warning("http://192.168.1.5:1234/v1", true).is_some());
        assert_eq!(endpoint_warning("http://localhost:1234/v1", true), None);
        assert_eq!(endpoint_warning("http://127.0.0.1:8080/v1", true), None);
        assert_eq!(endpoint_warning("http://192.168.1.5:1234/v1", false), None);
    }

    #[test]
    fn cache_is_keyed_without_storing_the_key() {
        let mut cache = ModelDiscoveryCache::default();
        assert!(cache.get("http://x/v1", "secret").is_none());
        let models = vec![AiModelInfo {
            id: "m".into(),
            display_name: None,
        }];
        cache.insert("http://x/v1", "secret", models);
        assert_eq!(cache.get("http://x/v1", "secret").unwrap().len(), 1);
        assert!(cache.get("http://x/v1", "other-key").is_none());
        assert!(cache.get("http://y/v1", "secret").is_none());
        assert!(!discovery_cache_key("http://x/v1", "secret").contains("secret"));
        // Re-inserting for the same endpoint+key replaces the entry.
        cache.insert("http://x/v1", "secret", Vec::new());
        assert!(cache.get("http://x/v1", "secret").unwrap().is_empty());
    }
}
