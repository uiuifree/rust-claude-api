use crate::error::AnthropicError;
use crate::types::message::{CreateMessageRequest, MessageParam, MessageResponse};
use crate::AnthropicClient;

impl AnthropicClient {
    /// Create a message using the Messages API.
    ///
    /// POST /v1/messages
    pub async fn messages_create(
        &self,
        request: &CreateMessageRequest,
    ) -> Result<MessageResponse, AnthropicError> {
        self.send_post("/v1/messages", request).await
    }

    /// Simple completion helper: send a single user message and get the text response.
    pub async fn complete(
        &self,
        model: impl Into<String>,
        prompt: &str,
    ) -> Result<String, AnthropicError> {
        let request = CreateMessageRequest::new(
            model,
            4096,
            vec![MessageParam::user(prompt)],
        );
        let response = self.messages_create(&request).await?;
        Ok(response.text())
    }
}
