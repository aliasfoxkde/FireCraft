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
