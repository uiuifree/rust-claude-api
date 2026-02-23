use serde::{Deserialize, Serialize};

/// Effort level for model responses.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum EffortLevel {
    Low,
    Medium,
    High,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_effort_level_serialize() {
        assert_eq!(serde_json::to_string(&EffortLevel::Low).unwrap(), r#""low""#);
        assert_eq!(serde_json::to_string(&EffortLevel::Medium).unwrap(), r#""medium""#);
        assert_eq!(serde_json::to_string(&EffortLevel::High).unwrap(), r#""high""#);
    }

    #[test]
    fn test_effort_level_roundtrip() {
        let level = EffortLevel::Medium;
        let json = serde_json::to_string(&level).unwrap();
        let deserialized: EffortLevel = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, EffortLevel::Medium);
    }
}
