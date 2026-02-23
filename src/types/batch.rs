use serde::{Deserialize, Serialize};

use crate::types::message::{CreateMessageRequest, MessageResponse};

/// Status of a message batch.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum BatchStatus {
    InProgress,
    Canceling,
    Ended,
    Expired,
}

/// Request counts within a batch.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BatchRequestCounts {
    pub processing: u32,
    pub succeeded: u32,
    pub errored: u32,
    pub canceled: u32,
    pub expired: u32,
}

/// A single request within a batch.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchRequest {
    pub custom_id: String,
    pub params: CreateMessageRequest,
}

/// Request body for creating a message batch.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateBatchRequest {
    pub requests: Vec<BatchRequest>,
}

/// Response from batch operations.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchResponse {
    pub id: String,
    #[serde(rename = "type")]
    pub response_type: String,
    pub processing_status: BatchStatus,
    pub request_counts: BatchRequestCounts,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ended_at: Option<String>,
    pub created_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancel_initiated_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub results_url: Option<String>,
}

/// Paginated list of batches.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchListResponse {
    pub data: Vec<BatchResponse>,
    pub has_more: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_id: Option<String>,
}

/// A single result entry in batch results (JSONL).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchResultEntry {
    pub custom_id: String,
    pub result: BatchResult,
}

/// The result of a single batch request.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum BatchResult {
    #[serde(rename = "succeeded")]
    Succeeded { message: MessageResponse },
    #[serde(rename = "errored")]
    Errored { error: BatchResultError },
    #[serde(rename = "canceled")]
    Canceled,
    #[serde(rename = "expired")]
    Expired,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchResultError {
    #[serde(rename = "type")]
    pub error_type: String,
    pub message: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_batch_status_deserialize() {
        let status: BatchStatus = serde_json::from_str(r#""in_progress""#).unwrap();
        assert_eq!(status, BatchStatus::InProgress);

        let status: BatchStatus = serde_json::from_str(r#""ended""#).unwrap();
        assert_eq!(status, BatchStatus::Ended);
    }

    #[test]
    fn test_batch_response_deserialize() {
        let json = r#"{
            "id": "batch_123",
            "type": "message_batch",
            "processing_status": "in_progress",
            "request_counts": {
                "processing": 5,
                "succeeded": 3,
                "errored": 0,
                "canceled": 0,
                "expired": 0
            },
            "created_at": "2024-01-01T00:00:00Z"
        }"#;
        let response: BatchResponse = serde_json::from_str(json).unwrap();
        assert_eq!(response.id, "batch_123");
        assert_eq!(response.processing_status, BatchStatus::InProgress);
        assert_eq!(response.request_counts.processing, 5);
    }

    #[test]
    fn test_batch_list_response_deserialize() {
        let json = r#"{
            "data": [],
            "has_more": false,
            "first_id": null,
            "last_id": null
        }"#;
        let response: BatchListResponse = serde_json::from_str(json).unwrap();
        assert!(response.data.is_empty());
        assert!(!response.has_more);
    }

    #[test]
    fn test_batch_result_entry_succeeded() {
        let json = r#"{
            "custom_id": "req-1",
            "result": {
                "type": "succeeded",
                "message": {
                    "id": "msg_123",
                    "type": "message",
                    "role": "assistant",
                    "content": [{"type": "text", "text": "Hello"}],
                    "model": "claude-sonnet-4-6",
                    "stop_reason": "end_turn",
                    "usage": {"input_tokens": 10, "output_tokens": 5}
                }
            }
        }"#;
        let entry: BatchResultEntry = serde_json::from_str(json).unwrap();
        assert_eq!(entry.custom_id, "req-1");
        match entry.result {
            BatchResult::Succeeded { message } => {
                assert_eq!(message.id, "msg_123");
            }
            _ => panic!("Expected Succeeded"),
        }
    }

    #[test]
    fn test_batch_result_entry_errored() {
        let json = r#"{
            "custom_id": "req-2",
            "result": {
                "type": "errored",
                "error": {
                    "type": "invalid_request_error",
                    "message": "Bad request"
                }
            }
        }"#;
        let entry: BatchResultEntry = serde_json::from_str(json).unwrap();
        match entry.result {
            BatchResult::Errored { error } => {
                assert_eq!(error.error_type, "invalid_request_error");
            }
            _ => panic!("Expected Errored"),
        }
    }
}
