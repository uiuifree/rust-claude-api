use serde::{Deserialize, Serialize};

/// Token usage information returned from the API.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Usage {
    pub input_tokens: u32,
    pub output_tokens: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_creation_input_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_read_input_tokens: Option<u32>,
}

/// Token count response from POST /v1/messages/count_tokens.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageTokensCount {
    pub input_tokens: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage_deserialize() {
        let json = r#"{"input_tokens": 100, "output_tokens": 50}"#;
        let usage: Usage = serde_json::from_str(json).unwrap();
        assert_eq!(usage.input_tokens, 100);
        assert_eq!(usage.output_tokens, 50);
        assert!(usage.cache_creation_input_tokens.is_none());
    }

    #[test]
    fn test_usage_with_cache() {
        let json = r#"{"input_tokens": 100, "output_tokens": 50, "cache_creation_input_tokens": 200, "cache_read_input_tokens": 150}"#;
        let usage: Usage = serde_json::from_str(json).unwrap();
        assert_eq!(usage.cache_creation_input_tokens, Some(200));
        assert_eq!(usage.cache_read_input_tokens, Some(150));
    }

    #[test]
    fn test_usage_serialize_skip_none() {
        let usage = Usage {
            input_tokens: 10,
            output_tokens: 5,
            ..Default::default()
        };
        let json = serde_json::to_value(&usage).unwrap();
        assert!(json.get("cache_creation_input_tokens").is_none());
    }

    #[test]
    fn test_message_tokens_count() {
        let json = r#"{"input_tokens": 42}"#;
        let count: MessageTokensCount = serde_json::from_str(json).unwrap();
        assert_eq!(count.input_tokens, 42);
    }
}
