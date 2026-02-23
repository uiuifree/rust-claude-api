use serde::{Deserialize, Serialize};

use crate::types::cache::CacheControl;
use crate::types::image::ImageSource;
use crate::types::document::DocumentSource;

/// Content block for request messages.
/// Uses `#[serde(tag = "type")]` for internally-tagged enum serialization.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ContentBlockParam {
    #[serde(rename = "text")]
    Text {
        text: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        cache_control: Option<CacheControl>,
    },
    #[serde(rename = "image")]
    Image {
        source: ImageSource,
        #[serde(skip_serializing_if = "Option::is_none")]
        cache_control: Option<CacheControl>,
    },
    #[serde(rename = "document")]
    Document {
        source: DocumentSource,
        #[serde(skip_serializing_if = "Option::is_none")]
        cache_control: Option<CacheControl>,
    },
    #[serde(rename = "tool_use")]
    ToolUse {
        id: String,
        name: String,
        input: serde_json::Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        cache_control: Option<CacheControl>,
    },
    #[serde(rename = "tool_result")]
    ToolResult {
        tool_use_id: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        content: Option<ToolResultContent>,
        #[serde(skip_serializing_if = "Option::is_none")]
        is_error: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        cache_control: Option<CacheControl>,
    },
    #[serde(rename = "thinking")]
    Thinking {
        thinking: String,
        signature: String,
    },
    #[serde(rename = "redacted_thinking")]
    RedactedThinking {
        data: String,
    },
}

/// Tool result content can be a string or structured blocks.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ToolResultContent {
    Text(String),
    Blocks(Vec<ToolResultContentBlock>),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ToolResultContentBlock {
    #[serde(rename = "text")]
    Text { text: String },
    #[serde(rename = "image")]
    Image { source: ImageSource },
}

/// Content block in API responses.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ContentBlock {
    #[serde(rename = "text")]
    Text {
        text: String,
    },
    #[serde(rename = "tool_use")]
    ToolUse {
        id: String,
        name: String,
        input: serde_json::Value,
    },
    #[serde(rename = "thinking")]
    Thinking {
        thinking: String,
        signature: String,
    },
    #[serde(rename = "redacted_thinking")]
    RedactedThinking {
        data: String,
    },
}

impl ContentBlock {
    /// Extract text from a Text block, or None for other block types.
    pub fn as_text(&self) -> Option<&str> {
        match self {
            ContentBlock::Text { text } => Some(text),
            _ => None,
        }
    }

    /// Extract tool use data, or None for other block types.
    pub fn as_tool_use(&self) -> Option<(&str, &str, &serde_json::Value)> {
        match self {
            ContentBlock::ToolUse { id, name, input } => Some((id, name, input)),
            _ => None,
        }
    }
}

/// Message content: can be a simple string or structured content blocks.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum MessageContent {
    Text(String),
    Blocks(Vec<ContentBlockParam>),
}

impl From<&str> for MessageContent {
    fn from(s: &str) -> Self {
        MessageContent::Text(s.to_string())
    }
}

impl From<String> for MessageContent {
    fn from(s: String) -> Self {
        MessageContent::Text(s)
    }
}

impl From<Vec<ContentBlockParam>> for MessageContent {
    fn from(blocks: Vec<ContentBlockParam>) -> Self {
        MessageContent::Blocks(blocks)
    }
}

impl ContentBlockParam {
    /// Create a text content block.
    pub fn text(text: impl Into<String>) -> Self {
        ContentBlockParam::Text {
            text: text.into(),
            cache_control: None,
        }
    }

    /// Create an image content block.
    pub fn image(source: ImageSource) -> Self {
        ContentBlockParam::Image {
            source,
            cache_control: None,
        }
    }

    /// Create a document content block.
    pub fn document(source: DocumentSource) -> Self {
        ContentBlockParam::Document {
            source,
            cache_control: None,
        }
    }

    /// Create a tool result content block.
    pub fn tool_result(tool_use_id: impl Into<String>, content: Option<ToolResultContent>, is_error: Option<bool>) -> Self {
        ContentBlockParam::ToolResult {
            tool_use_id: tool_use_id.into(),
            content,
            is_error,
            cache_control: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_content_block_param_text_serialize() {
        let block = ContentBlockParam::text("Hello");
        let json = serde_json::to_value(&block).unwrap();
        assert_eq!(json["type"], "text");
        assert_eq!(json["text"], "Hello");
    }

    #[test]
    fn test_content_block_param_text_roundtrip() {
        let block = ContentBlockParam::text("Hello world");
        let json = serde_json::to_string(&block).unwrap();
        let deserialized: ContentBlockParam = serde_json::from_str(&json).unwrap();
        match deserialized {
            ContentBlockParam::Text { text, .. } => assert_eq!(text, "Hello world"),
            _ => panic!("Expected Text variant"),
        }
    }

    #[test]
    fn test_content_block_param_tool_result_serialize() {
        let block = ContentBlockParam::tool_result("tool-123", Some(ToolResultContent::Text("result".to_string())), None);
        let json = serde_json::to_value(&block).unwrap();
        assert_eq!(json["type"], "tool_result");
        assert_eq!(json["tool_use_id"], "tool-123");
        assert_eq!(json["content"], "result");
    }

    #[test]
    fn test_content_block_response_text_deserialize() {
        let json = r#"{"type":"text","text":"Hello from Claude"}"#;
        let block: ContentBlock = serde_json::from_str(json).unwrap();
        assert_eq!(block.as_text(), Some("Hello from Claude"));
    }

    #[test]
    fn test_content_block_response_tool_use_deserialize() {
        let json = r#"{"type":"tool_use","id":"toolu_123","name":"get_weather","input":{"location":"Tokyo"}}"#;
        let block: ContentBlock = serde_json::from_str(json).unwrap();
        let (id, name, input) = block.as_tool_use().unwrap();
        assert_eq!(id, "toolu_123");
        assert_eq!(name, "get_weather");
        assert_eq!(input["location"], "Tokyo");
    }

    #[test]
    fn test_content_block_response_thinking_deserialize() {
        let json = r#"{"type":"thinking","thinking":"Let me think...","signature":"sig123"}"#;
        let block: ContentBlock = serde_json::from_str(json).unwrap();
        match block {
            ContentBlock::Thinking { thinking, signature } => {
                assert_eq!(thinking, "Let me think...");
                assert_eq!(signature, "sig123");
            }
            _ => panic!("Expected Thinking variant"),
        }
    }

    #[test]
    fn test_message_content_string_serialize() {
        let content = MessageContent::Text("Hello".to_string());
        let json = serde_json::to_string(&content).unwrap();
        assert_eq!(json, r#""Hello""#);
    }

    #[test]
    fn test_message_content_blocks_serialize() {
        let content = MessageContent::Blocks(vec![ContentBlockParam::text("Hello")]);
        let json = serde_json::to_value(&content).unwrap();
        assert!(json.is_array());
        assert_eq!(json[0]["type"], "text");
    }

    #[test]
    fn test_message_content_from_str() {
        let content: MessageContent = "Hello".into();
        match content {
            MessageContent::Text(t) => assert_eq!(t, "Hello"),
            _ => panic!("Expected Text"),
        }
    }

    #[test]
    fn test_tool_result_content_blocks() {
        let content = ToolResultContent::Blocks(vec![
            ToolResultContentBlock::Text { text: "result text".to_string() },
        ]);
        let json = serde_json::to_value(&content).unwrap();
        assert!(json.is_array());
        assert_eq!(json[0]["type"], "text");
    }
}
