/// Well-known Claude model identifiers.
///
/// Use these for type-safe model selection, or pass any string to `CreateMessageRequest.model`.
#[derive(Debug, Clone, PartialEq)]
pub enum Model {
    // Claude 4 family
    Claude4Opus,
    Claude4Sonnet,
    // Claude 3.5 family
    Claude3_5Haiku,
    // Claude 3 family
    Claude3Haiku,
    /// A custom model ID string.
    Custom(String),
}

impl Model {
    /// Returns the model identifier string used in API requests.
    pub fn as_str(&self) -> &str {
        match self {
            Model::Claude4Opus => "claude-opus-4-6",
            Model::Claude4Sonnet => "claude-sonnet-4-6",
            Model::Claude3_5Haiku => "claude-haiku-4-5-20251001",
            Model::Claude3Haiku => "claude-3-haiku-20240307",
            Model::Custom(s) => s,
        }
    }
}

impl std::fmt::Display for Model {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_model_as_str() {
        assert_eq!(Model::Claude4Sonnet.as_str(), "claude-sonnet-4-6");
        assert_eq!(Model::Claude4Opus.as_str(), "claude-opus-4-6");
        assert_eq!(Model::Claude3_5Haiku.as_str(), "claude-haiku-4-5-20251001");
        assert_eq!(Model::Claude3Haiku.as_str(), "claude-3-haiku-20240307");
    }

    #[test]
    fn test_model_custom() {
        let model = Model::Custom("my-custom-model".to_string());
        assert_eq!(model.as_str(), "my-custom-model");
    }

    #[test]
    fn test_model_into_string() {
        let s: String = Model::Claude4Sonnet.into();
        assert_eq!(s, "claude-sonnet-4-6");
    }

    #[test]
    fn test_model_display() {
        assert_eq!(format!("{}", Model::Claude4Sonnet), "claude-sonnet-4-6");
    }
}
