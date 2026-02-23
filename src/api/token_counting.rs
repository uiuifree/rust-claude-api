use crate::error::AnthropicError;
use crate::types::message::CreateMessageRequest;
use crate::types::usage::MessageTokensCount;
use crate::AnthropicClient;

impl AnthropicClient {
    /// Count the tokens in a message request without creating a message.
    ///
    /// POST /v1/messages/count_tokens
    pub async fn messages_count_tokens(
        &self,
        request: &CreateMessageRequest,
    ) -> Result<MessageTokensCount, AnthropicError> {
        self.send_post("/v1/messages/count_tokens", request).await
    }
}
