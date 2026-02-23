use crate::error::AnthropicError;
use crate::types::model_info::{ModelInfo, ModelListResponse};
use crate::AnthropicClient;

impl AnthropicClient {
    /// List available models.
    ///
    /// GET /v1/models
    pub async fn models_list(&self) -> Result<ModelListResponse, AnthropicError> {
        self.send_get("/v1/models").await
    }

    /// List models with pagination parameters.
    ///
    /// GET /v1/models?limit=N&after_id=ID&before_id=ID
    pub async fn models_list_with_params(
        &self,
        limit: Option<u32>,
        after_id: Option<&str>,
        before_id: Option<&str>,
    ) -> Result<ModelListResponse, AnthropicError> {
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
            "/v1/models".to_string()
        } else {
            format!("/v1/models?{}", params.join("&"))
        };
        self.send_get(&path).await
    }

    /// Get information about a specific model.
    ///
    /// GET /v1/models/{model_id}
    pub async fn models_get(&self, model_id: &str) -> Result<ModelInfo, AnthropicError> {
        self.send_get(&format!("/v1/models/{model_id}")).await
    }

    /// List all models, automatically handling pagination.
    pub async fn models_list_all(&self) -> Result<Vec<ModelInfo>, AnthropicError> {
        let mut all_models = Vec::new();
        let mut after_id: Option<String> = None;

        loop {
            let response = self
                .models_list_with_params(Some(100), after_id.as_deref(), None)
                .await?;
            all_models.extend(response.data);
            if !response.has_more {
                break;
            }
            after_id = response.last_id;
            if after_id.is_none() {
                break;
            }
        }

        Ok(all_models)
    }
}
