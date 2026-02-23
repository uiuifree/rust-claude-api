use serde::{Deserialize, Serialize};

/// Information about a model.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelInfo {
    pub id: String,
    #[serde(rename = "type")]
    pub object_type: String,
    pub display_name: String,
    pub created_at: String,
}

/// Paginated list of models.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelListResponse {
    pub data: Vec<ModelInfo>,
    pub has_more: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_id: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_model_info_deserialize() {
        let json = r#"{
            "id": "claude-sonnet-4-6",
            "type": "model",
            "display_name": "Claude Sonnet 4.6",
            "created_at": "2025-05-14T00:00:00Z"
        }"#;
        let info: ModelInfo = serde_json::from_str(json).unwrap();
        assert_eq!(info.id, "claude-sonnet-4-6");
        assert_eq!(info.display_name, "Claude Sonnet 4.6");
    }

    #[test]
    fn test_model_list_response_deserialize() {
        let json = r#"{
            "data": [{
                "id": "claude-sonnet-4-6",
                "type": "model",
                "display_name": "Claude Sonnet 4.6",
                "created_at": "2025-05-14T00:00:00Z"
            }],
            "has_more": false,
            "first_id": "claude-sonnet-4-6",
            "last_id": "claude-sonnet-4-6"
        }"#;
        let list: ModelListResponse = serde_json::from_str(json).unwrap();
        assert_eq!(list.data.len(), 1);
        assert!(!list.has_more);
    }
}
