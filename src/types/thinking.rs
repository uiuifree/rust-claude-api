use serde::{Deserialize, Serialize};

/// Configuration for extended thinking.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ThinkingConfig {
    #[serde(rename = "enabled")]
    Enabled {
        budget_tokens: u32,
    },
    #[serde(rename = "disabled")]
    Disabled,
}

impl ThinkingConfig {
    /// Enable extended thinking with the given token budget.
    pub fn enabled(budget_tokens: u32) -> Self {
        ThinkingConfig::Enabled { budget_tokens }
    }

    /// Disable extended thinking.
    pub fn disabled() -> Self {
        ThinkingConfig::Disabled
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_thinking_enabled() {
        let config = ThinkingConfig::enabled(10000);
        let json = serde_json::to_value(&config).unwrap();
        assert_eq!(json["type"], "enabled");
        assert_eq!(json["budget_tokens"], 10000);
    }

    #[test]
    fn test_thinking_disabled() {
        let config = ThinkingConfig::disabled();
        let json = serde_json::to_value(&config).unwrap();
        assert_eq!(json["type"], "disabled");
    }

    #[test]
    fn test_thinking_roundtrip() {
        let config = ThinkingConfig::enabled(5000);
        let json = serde_json::to_string(&config).unwrap();
        let deserialized: ThinkingConfig = serde_json::from_str(&json).unwrap();
        match deserialized {
            ThinkingConfig::Enabled { budget_tokens } => assert_eq!(budget_tokens, 5000),
            _ => panic!("Expected Enabled"),
        }
    }
}
