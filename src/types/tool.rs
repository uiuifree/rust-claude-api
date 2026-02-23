use serde::{Deserialize, Serialize};

use crate::types::cache::CacheControl;

/// A tool definition for the API.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tool {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub input_schema: serde_json::Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_control: Option<CacheControl>,
}

impl Tool {
    /// Create a new tool with the given name and JSON Schema for input.
    pub fn new(name: impl Into<String>, input_schema: serde_json::Value) -> Self {
        Self {
            name: name.into(),
            description: None,
            input_schema,
            cache_control: None,
        }
    }

    /// Set the tool description shown to the model.
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// Tool choice configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ToolChoice {
    #[serde(rename = "auto")]
    Auto {
        #[serde(skip_serializing_if = "Option::is_none")]
        disable_parallel_tool_use: Option<bool>,
    },
    #[serde(rename = "any")]
    Any {
        #[serde(skip_serializing_if = "Option::is_none")]
        disable_parallel_tool_use: Option<bool>,
    },
    #[serde(rename = "tool")]
    Tool {
        name: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        disable_parallel_tool_use: Option<bool>,
    },
    #[serde(rename = "none")]
    None,
}

impl ToolChoice {
    /// Let the model decide whether to use a tool.
    pub fn auto() -> Self {
        ToolChoice::Auto {
            disable_parallel_tool_use: None,
        }
    }

    /// Force the model to use one of the provided tools.
    pub fn any() -> Self {
        ToolChoice::Any {
            disable_parallel_tool_use: None,
        }
    }

    /// Force the model to use a specific tool by name.
    pub fn tool(name: impl Into<String>) -> Self {
        ToolChoice::Tool {
            name: name.into(),
            disable_parallel_tool_use: None,
        }
    }

    /// Prevent the model from using any tools.
    pub fn none() -> Self {
        ToolChoice::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tool_serialize() {
        let tool = Tool::new("get_weather", serde_json::json!({
            "type": "object",
            "properties": {
                "location": {"type": "string"}
            },
            "required": ["location"]
        }))
        .with_description("Get the current weather");

        let json = serde_json::to_value(&tool).unwrap();
        assert_eq!(json["name"], "get_weather");
        assert_eq!(json["description"], "Get the current weather");
        assert_eq!(json["input_schema"]["type"], "object");
    }

    #[test]
    fn test_tool_choice_auto() {
        let choice = ToolChoice::auto();
        let json = serde_json::to_value(&choice).unwrap();
        assert_eq!(json["type"], "auto");
    }

    #[test]
    fn test_tool_choice_any() {
        let choice = ToolChoice::any();
        let json = serde_json::to_value(&choice).unwrap();
        assert_eq!(json["type"], "any");
    }

    #[test]
    fn test_tool_choice_tool() {
        let choice = ToolChoice::tool("get_weather");
        let json = serde_json::to_value(&choice).unwrap();
        assert_eq!(json["type"], "tool");
        assert_eq!(json["name"], "get_weather");
    }

    #[test]
    fn test_tool_choice_none() {
        let choice = ToolChoice::none();
        let json = serde_json::to_value(&choice).unwrap();
        assert_eq!(json["type"], "none");
    }

    #[test]
    fn test_tool_choice_roundtrip() {
        let choice = ToolChoice::Auto {
            disable_parallel_tool_use: Some(true),
        };
        let json = serde_json::to_string(&choice).unwrap();
        let deserialized: ToolChoice = serde_json::from_str(&json).unwrap();
        match deserialized {
            ToolChoice::Auto { disable_parallel_tool_use } => {
                assert_eq!(disable_parallel_tool_use, Some(true));
            }
            _ => panic!("Expected Auto"),
        }
    }
}
