use serde::{Deserialize, Serialize};

use crate::types::content::ContentBlock;
use crate::types::message::MessageResponse;
use crate::types::usage::Usage;

/// Server-Sent Event types from the streaming API.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum StreamEvent {
    #[serde(rename = "message_start")]
    MessageStart {
        message: MessageResponse,
    },
    #[serde(rename = "content_block_start")]
    ContentBlockStart {
        index: u32,
        content_block: ContentBlock,
    },
    #[serde(rename = "content_block_delta")]
    ContentBlockDelta {
        index: u32,
        delta: StreamDelta,
    },
    #[serde(rename = "content_block_stop")]
    ContentBlockStop {
        index: u32,
    },
    #[serde(rename = "message_delta")]
    MessageDelta {
        delta: MessageDeltaBody,
        usage: Usage,
    },
    #[serde(rename = "message_stop")]
    MessageStop,
    #[serde(rename = "ping")]
    Ping,
    #[serde(rename = "error")]
    Error {
        error: StreamError,
    },
}

/// Delta content within a streaming content block.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum StreamDelta {
    #[serde(rename = "text_delta")]
    TextDelta {
        text: String,
    },
    #[serde(rename = "input_json_delta")]
    InputJsonDelta {
        partial_json: String,
    },
    #[serde(rename = "thinking_delta")]
    ThinkingDelta {
        thinking: String,
    },
    #[serde(rename = "signature_delta")]
    SignatureDelta {
        signature: String,
    },
}

/// Delta in the message_delta event.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageDeltaBody {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_sequence: Option<String>,
}

/// Error in a streaming response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamError {
    #[serde(rename = "type")]
    pub error_type: String,
    pub message: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stream_delta_text() {
        let json = r#"{"type":"text_delta","text":"Hello"}"#;
        let delta: StreamDelta = serde_json::from_str(json).unwrap();
        match delta {
            StreamDelta::TextDelta { text } => assert_eq!(text, "Hello"),
            _ => panic!("Expected TextDelta"),
        }
    }

    #[test]
    fn test_stream_delta_input_json() {
        let json = r#"{"type":"input_json_delta","partial_json":"{\"key\":"}"#;
        let delta: StreamDelta = serde_json::from_str(json).unwrap();
        match delta {
            StreamDelta::InputJsonDelta { partial_json } => {
                assert_eq!(partial_json, r#"{"key":"#);
            }
            _ => panic!("Expected InputJsonDelta"),
        }
    }

    #[test]
    fn test_stream_delta_thinking() {
        let json = r#"{"type":"thinking_delta","thinking":"Let me think..."}"#;
        let delta: StreamDelta = serde_json::from_str(json).unwrap();
        match delta {
            StreamDelta::ThinkingDelta { thinking } => assert_eq!(thinking, "Let me think..."),
            _ => panic!("Expected ThinkingDelta"),
        }
    }

    #[test]
    fn test_stream_event_ping() {
        let json = r#"{"type":"ping"}"#;
        let event: StreamEvent = serde_json::from_str(json).unwrap();
        match event {
            StreamEvent::Ping => {}
            _ => panic!("Expected Ping"),
        }
    }

    #[test]
    fn test_stream_event_message_stop() {
        let json = r#"{"type":"message_stop"}"#;
        let event: StreamEvent = serde_json::from_str(json).unwrap();
        match event {
            StreamEvent::MessageStop => {}
            _ => panic!("Expected MessageStop"),
        }
    }

    #[test]
    fn test_stream_event_content_block_delta() {
        let json = r#"{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"Hi"}}"#;
        let event: StreamEvent = serde_json::from_str(json).unwrap();
        match event {
            StreamEvent::ContentBlockDelta { index, delta } => {
                assert_eq!(index, 0);
                match delta {
                    StreamDelta::TextDelta { text } => assert_eq!(text, "Hi"),
                    _ => panic!("Expected TextDelta"),
                }
            }
            _ => panic!("Expected ContentBlockDelta"),
        }
    }

    #[test]
    fn test_stream_event_error() {
        let json = r#"{"type":"error","error":{"type":"overloaded_error","message":"Overloaded"}}"#;
        let event: StreamEvent = serde_json::from_str(json).unwrap();
        match event {
            StreamEvent::Error { error } => {
                assert_eq!(error.error_type, "overloaded_error");
                assert_eq!(error.message, "Overloaded");
            }
            _ => panic!("Expected Error"),
        }
    }
}
