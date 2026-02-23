//! Extended thinking example.
//!
//! ```sh
//! ANTHROPIC_API_KEY=sk-ant-... cargo run --example thinking
//! ```

use claude_api::{AnthropicClient, CreateMessageRequest, MessageParam, Model, ThinkingConfig};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = AnthropicClient::from_env()?;

    let request = CreateMessageRequest::new(
        Model::Claude4Sonnet,
        16000,
        vec![MessageParam::user(
            "How many r's are in the word 'strawberry'?",
        )],
    )
    .with_thinking(ThinkingConfig::enabled(10000));

    let response = client.messages_create(&request).await?;

    for block in &response.content {
        match block {
            claude_api::ContentBlock::Thinking { thinking, .. } => {
                println!("Thinking:\n{thinking}\n");
            }
            claude_api::ContentBlock::Text { text } => {
                println!("Answer:\n{text}");
            }
            _ => {}
        }
    }

    Ok(())
}
