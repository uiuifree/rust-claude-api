use crate::error::AnthropicError;
use crate::types::batch::{BatchListResponse, BatchResponse, CreateBatchRequest};
use crate::AnthropicClient;

impl AnthropicClient {
    /// Create a message batch.
    ///
    /// POST /v1/messages/batches
    pub async fn batches_create(
        &self,
        request: &CreateBatchRequest,
    ) -> Result<BatchResponse, AnthropicError> {
        self.send_post("/v1/messages/batches", request).await
    }

    /// Get a message batch by ID.
    ///
    /// GET /v1/messages/batches/{batch_id}
    pub async fn batches_get(&self, batch_id: &str) -> Result<BatchResponse, AnthropicError> {
        self.send_get(&format!("/v1/messages/batches/{batch_id}"))
            .await
    }

    /// List message batches.
    ///
    /// GET /v1/messages/batches
    pub async fn batches_list(&self) -> Result<BatchListResponse, AnthropicError> {
        self.send_get("/v1/messages/batches").await
    }

    /// List message batches with pagination parameters.
    ///
    /// GET /v1/messages/batches?limit=N&after_id=ID&before_id=ID
    pub async fn batches_list_with_params(
        &self,
        limit: Option<u32>,
        after_id: Option<&str>,
        before_id: Option<&str>,
    ) -> Result<BatchListResponse, AnthropicError> {
        let mut params = Vec::new();
        if let Some(limit) = limit {
            params.push(format!("limit={limit}"));
        }
        if let Some(after_id) = after_id {
            params.push(format!("after_id={after_id}"));
        }
        if let Some(before_id) = before_id {
            params.push(format!("before_id={before_id}"));
        }
        let path = if params.is_empty() {
            "/v1/messages/batches".to_string()
        } else {
            format!("/v1/messages/batches?{}", params.join("&"))
        };
        self.send_get(&path).await
    }

    /// Cancel a message batch.
    ///
    /// POST /v1/messages/batches/{batch_id}/cancel
    pub async fn batches_cancel(&self, batch_id: &str) -> Result<BatchResponse, AnthropicError> {
        self.send_post(
            &format!("/v1/messages/batches/{batch_id}/cancel"),
            &serde_json::Value::Object(serde_json::Map::new()),
        )
        .await
    }

    /// List all batches, automatically handling pagination.
    pub async fn batches_list_all(&self) -> Result<Vec<BatchResponse>, AnthropicError> {
        let mut all_batches = Vec::new();
        let mut after_id: Option<String> = None;

        loop {
            let response = self
                .batches_list_with_params(Some(100), after_id.as_deref(), None)
                .await?;
            all_batches.extend(response.data);
            if !response.has_more {
                break;
            }
            after_id = response.last_id;
            if after_id.is_none() {
                break;
            }
        }

        Ok(all_batches)
    }
}
