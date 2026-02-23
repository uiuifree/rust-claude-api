use serde::{Deserialize, Serialize};

/// Cache control for prompt caching.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum CacheControl {
    #[serde(rename = "ephemeral")]
    Ephemeral,
}

impl CacheControl {
    /// Create an ephemeral cache control marker for prompt caching.
    pub fn ephemeral() -> Self {
        CacheControl::Ephemeral
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cache_control_serialize() {
        let cc = CacheControl::ephemeral();
        let json = serde_json::to_value(&cc).unwrap();
        assert_eq!(json["type"], "ephemeral");
    }

    #[test]
    fn test_cache_control_roundtrip() {
        let cc = CacheControl::ephemeral();
        let json = serde_json::to_string(&cc).unwrap();
        let deserialized: CacheControl = serde_json::from_str(&json).unwrap();
        match deserialized {
            CacheControl::Ephemeral => {}
        }
    }
}
