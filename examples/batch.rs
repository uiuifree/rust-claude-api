//! Batch processing example.
//!
//! ```sh
//! ANTHROPIC_API_KEY=sk-ant-... cargo run --example batch
//! ```

use claude_api::{
    AnthropicClient, BatchRequest, CreateBatchRequest, CreateMessageRequest, MessageParam, Model,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = AnthropicClient::from_env()?;

    let batch_request = CreateBatchRequest {
        requests: vec![
            BatchRequest {
                custom_id: "request-1".to_string(),
                params: CreateMessageRequest::new(
                    Model::Claude4Sonnet,
                    256,
                    vec![MessageParam::user("What is 2 + 2?")],
                ),
            },
            BatchRequest {
                custom_id: "request-2".to_string(),
                params: CreateMessageRequest::new(
                    Model::Claude4Sonnet,
                    256,
                    vec![MessageParam::user("What is the capital of France?")],
                ),
            },
        ],
    };

    let batch = client.batches_create(&batch_request).await?;
    println!("Batch created: {}", batch.id);
    println!("Status: {:?}", batch.processing_status);

    // Poll for completion
    let status = client.batches_get(&batch.id).await?;
    println!(
        "Processing: {} succeeded, {} processing",
        status.request_counts.succeeded, status.request_counts.processing,
    );

    Ok(())
}
