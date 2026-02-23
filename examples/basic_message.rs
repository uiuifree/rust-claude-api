//! Basic message creation example.
//!
//! ```sh
//! ANTHROPIC_API_KEY=sk-ant-... cargo run --example basic_message
//! ```

use claude_api::{AnthropicClient, CreateMessageRequest, MessageParam, Model};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = AnthropicClient::from_env()?;

    // Simple helper
    let text = client
        .complete(Model::Claude4Sonnet, "What is Rust programming language?")
        .await?;
    println!("Simple: {text}\n");

    // Full request with builder pattern
    let request = CreateMessageRequest::new(
        Model::Claude4Sonnet,
        1024,
        vec![MessageParam::user("Explain ownership in Rust in 3 sentences.")],
    )
    .with_system("You are a concise technical writer.")
    .with_temperature(0.3);

    let response = client.messages_create(&request).await?;
    println!("Response: {}", response.text());
    println!(
        "Tokens: {} input, {} output",
        response.usage.input_tokens, response.usage.output_tokens
    );

    Ok(())
}
