use serde::{Deserialize, Serialize};

use crate::types::cache::CacheControl;

/// Server-side tools provided by Anthropic.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ServerTool {
    #[serde(rename = "web_search_20250305")]
    WebSearch {
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        max_uses: Option<u32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        allowed_domains: Option<Vec<String>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        blocked_domains: Option<Vec<String>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        cache_control: Option<CacheControl>,
    },
    #[serde(rename = "code_execution_20250522")]
    CodeExecution {
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        cache_control: Option<CacheControl>,
    },
}

impl ServerTool {
    /// Create a web search server tool with default settings.
    pub fn web_search() -> Self {
        ServerTool::WebSearch {
            name: None,
            max_uses: None,
            allowed_domains: None,
            blocked_domains: None,
            cache_control: None,
        }
    }

    /// Create a code execution server tool with default settings.
    pub fn code_execution() -> Self {
        ServerTool::CodeExecution {
            name: None,
            cache_control: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_web_search_tool_serialize() {
        let tool = ServerTool::web_search();
        let json = serde_json::to_value(&tool).unwrap();
        assert_eq!(json["type"], "web_search_20250305");
    }

    #[test]
    fn test_code_execution_tool_serialize() {
        let tool = ServerTool::code_execution();
        let json = serde_json::to_value(&tool).unwrap();
        assert_eq!(json["type"], "code_execution_20250522");
    }

    #[test]
    fn test_web_search_with_domains() {
        let tool = ServerTool::WebSearch {
            name: Some("search".to_string()),
            max_uses: Some(5),
            allowed_domains: Some(vec!["example.com".to_string()]),
            blocked_domains: None,
            cache_control: None,
        };
        let json = serde_json::to_value(&tool).unwrap();
        assert_eq!(json["name"], "search");
        assert_eq!(json["max_uses"], 5);
        assert_eq!(json["allowed_domains"][0], "example.com");
    }
}
