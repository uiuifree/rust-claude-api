//! Streaming message example.
//!
//! ```sh
//! ANTHROPIC_API_KEY=sk-ant-... cargo run --example streaming --features streaming
//! ```

#[cfg(feature = "streaming")]
use claude_api::{AnthropicClient, CreateMessageRequest, MessageParam, Model};
#[cfg(feature = "streaming")]
use futures_util::StreamExt;

#[cfg(feature = "streaming")]
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = AnthropicClient::from_env()?;

    let request = CreateMessageRequest::new(
        Model::Claude4Sonnet,
        1024,
        vec![MessageParam::user("Write a haiku about Rust.")],
    );

    // Stream text chunks as they arrive
    let stream = client.messages_create_stream(&request).await?;
    let mut text_stream = stream.text_stream();

    print!("Streaming: ");
    while let Some(chunk) = text_stream.next().await {
        print!("{}", chunk?);
    }
    println!();

    // Or collect all text at once
    let stream = client.messages_create_stream(&request).await?;
    let full_text = stream.collect_text().await?;
    println!("\nCollected: {full_text}");

    Ok(())
}

#[cfg(not(feature = "streaming"))]
fn main() {
    eprintln!("This example requires the `streaming` feature:");
    eprintln!("  cargo run --example streaming --features streaming");
}
