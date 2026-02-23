# claude-api

[![Crates.io](https://img.shields.io/crates/v/claude-api.svg)](https://crates.io/crates/claude-api)
[![docs.rs](https://docs.rs/claude-api/badge.svg)](https://docs.rs/claude-api)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Rust client for the Anthropic Claude API.

## Features

- Messages API (create, stream, count tokens)
- Batch processing API
- Models API
- Files API (upload, list, get, delete)
- Server-side tools (web search, code execution)
- Extended thinking support
- Vision (image and document inputs)
- Tool use with builder pattern
- Prompt caching support
- SSE streaming with typed events
- Automatic retries with exponential backoff
- Type-safe model selection via `Model` enum

## Installation

Add the following to your `Cargo.toml`:

```toml
[dependencies]
claude-api = "0.1"
tokio = { version = "1", features = ["full"] }
```

To enable optional features:

```toml
[dependencies]
claude-api = { version = "0.1", features = ["streaming", "files", "server-tools"] }
```

## Quick Start

```rust,no_run
use claude_api::{AnthropicClient, Model};

#[tokio::main]
async fn main() -> Result<(), claude_api::AnthropicError> {
    let client = AnthropicClient::new("sk-ant-...");

    let response = client.complete(Model::Claude4Sonnet, "What is Rust?").await?;
    println!("{}", response);

    Ok(())
}
```

## Usage Examples

### Basic Message

```rust,no_run
use claude_api::{AnthropicClient, CreateMessageRequest, MessageParam, Model};

#[tokio::main]
async fn main() -> Result<(), claude_api::AnthropicError> {
    let client = AnthropicClient::new("sk-ant-...");

    let request = CreateMessageRequest::new(
        Model::Claude4Sonnet,
        1024,
        vec![MessageParam::user("Explain ownership in Rust in 3 sentences.")],
    )
    .with_system("You are a concise programming tutor.")
    .with_temperature(0.7);

    let response = client.messages_create(&request).await?;

    println!("Response: {}", response.text());
    println!("Input tokens: {}", response.usage.input_tokens);
    println!("Output tokens: {}", response.usage.output_tokens);

    Ok(())
}
```

### Multi-turn Conversation

```rust,no_run
use claude_api::{AnthropicClient, CreateMessageRequest, MessageParam, Model};

#[tokio::main]
async fn main() -> Result<(), claude_api::AnthropicError> {
    let client = AnthropicClient::new("sk-ant-...");

    let request = CreateMessageRequest::new(
        Model::Claude4Sonnet,
        1024,
        vec![
            MessageParam::user("What is the capital of France?"),
            MessageParam::assistant("The capital of France is Paris."),
            MessageParam::user("What is its population?"),
        ],
    );

    let response = client.messages_create(&request).await?;
    println!("{}", response.text());

    Ok(())
}
```

### Streaming

Requires the `streaming` feature.

```rust,no_run
use claude_api::{AnthropicClient, CreateMessageRequest, MessageParam, Model};
use futures_util::StreamExt;

#[tokio::main]
async fn main() -> Result<(), claude_api::AnthropicError> {
    let client = AnthropicClient::new("sk-ant-...");

    let request = CreateMessageRequest::new(
        Model::Claude4Sonnet,
        1024,
        vec![MessageParam::user("Write a haiku about Rust.")],
    );

    // Option 1: Collect all text at once
    let stream = client.messages_create_stream(&request).await?;
    let text = stream.collect_text().await?;
    println!("{}", text);

    // Option 2: Process text deltas as they arrive
    let stream = client.messages_create_stream(&request).await?;
    let mut text_stream = stream.text_stream();
    while let Some(chunk) = text_stream.next().await {
        print!("{}", chunk?);
    }

    // Option 3: Collect into a complete MessageResponse
    let stream = client.messages_create_stream(&request).await?;
    let message = stream.collect_message().await?;
    println!("\nStop reason: {:?}", message.stop_reason);

    Ok(())
}
```

### Tool Use

```rust,no_run
use claude_api::{
    AnthropicClient, ContentBlockParam, CreateMessageRequest,
    MessageParam, Model, Tool, ToolChoice, ToolResultContent,
};
use serde_json::json;

#[tokio::main]
async fn main() -> Result<(), claude_api::AnthropicError> {
    let client = AnthropicClient::new("sk-ant-...");

    let weather_tool = Tool::new(
        "get_weather",
        json!({
            "type": "object",
            "properties": {
                "location": {
                    "type": "string",
                    "description": "City name"
                }
            },
            "required": ["location"]
        }),
    )
    .with_description("Get the current weather for a location.");

    let request = CreateMessageRequest::new(
        Model::Claude4Sonnet,
        1024,
        vec![MessageParam::user("What is the weather in Tokyo?")],
    )
    .with_tools(vec![weather_tool])
    .with_tool_choice(ToolChoice::auto());

    let response = client.messages_create(&request).await?;

    if response.has_tool_use() {
        for (id, name, input) in response.tool_use_blocks() {
            println!("Tool call: {} with input: {}", name, input);

            // Send the tool result back
            let follow_up = CreateMessageRequest::new(
                Model::Claude4Sonnet,
                1024,
                vec![
                    MessageParam::user("What is the weather in Tokyo?"),
                    MessageParam::assistant(vec![
                        ContentBlockParam::text("Let me check the weather."),
                    ]),
                    MessageParam::user(vec![
                        ContentBlockParam::tool_result(
                            id,
                            Some(ToolResultContent::Text("Sunny, 25C".to_string())),
                            None,
                        ),
                    ]),
                ],
            );

            let final_response = client.messages_create(&follow_up).await?;
            println!("{}", final_response.text());
        }
    }

    Ok(())
}
```

### Vision (Image Input)

```rust,no_run
use claude_api::{
    AnthropicClient, ContentBlockParam, CreateMessageRequest,
    ImageMediaType, ImageSource, MessageParam, Model,
};

#[tokio::main]
async fn main() -> Result<(), claude_api::AnthropicError> {
    let client = AnthropicClient::new("sk-ant-...");

    // From URL
    let request = CreateMessageRequest::new(
        Model::Claude4Sonnet,
        1024,
        vec![MessageParam::user(vec![
            ContentBlockParam::image(ImageSource::url("https://example.com/photo.jpg")),
            ContentBlockParam::text("Describe this image."),
        ])],
    );

    let response = client.messages_create(&request).await?;
    println!("{}", response.text());

    // From base64
    let base64_data = "..."; // base64-encoded image data
    let request = CreateMessageRequest::new(
        Model::Claude4Sonnet,
        1024,
        vec![MessageParam::user(vec![
            ContentBlockParam::image(ImageSource::base64(ImageMediaType::Png, base64_data)),
            ContentBlockParam::text("What do you see?"),
        ])],
    );

    let response = client.messages_create(&request).await?;
    println!("{}", response.text());

    Ok(())
}
```

### Extended Thinking

```rust,no_run
use claude_api::{
    AnthropicClient, CreateMessageRequest, MessageParam, Model, ThinkingConfig,
};

#[tokio::main]
async fn main() -> Result<(), claude_api::AnthropicError> {
    let client = AnthropicClient::new("sk-ant-...");

    let request = CreateMessageRequest::new(
        Model::Claude4Sonnet,
        16000,
        vec![MessageParam::user(
            "Solve this step by step: What is 127 * 83 + 456 / 12?",
        )],
    )
    .with_thinking(ThinkingConfig::enabled(10000));

    let response = client.messages_create(&request).await?;
    println!("{}", response.text());

    Ok(())
}
```

### Batch Processing

```rust,no_run
use claude_api::{
    AnthropicClient, CreateMessageRequest, MessageParam, Model,
};
use claude_api::{BatchRequest, CreateBatchRequest};

#[tokio::main]
async fn main() -> Result<(), claude_api::AnthropicError> {
    let client = AnthropicClient::new("sk-ant-...");

    let batch_request = CreateBatchRequest {
        requests: vec![
            BatchRequest {
                custom_id: "request-1".to_string(),
                params: CreateMessageRequest::new(
                    Model::Claude3_5Haiku,
                    256,
                    vec![MessageParam::user("What is 2 + 2?")],
                ),
            },
            BatchRequest {
                custom_id: "request-2".to_string(),
                params: CreateMessageRequest::new(
                    Model::Claude3_5Haiku,
                    256,
                    vec![MessageParam::user("What is 3 + 3?")],
                ),
            },
        ],
    };

    let batch = client.batches_create(&batch_request).await?;
    println!("Batch created: {} (status: {:?})", batch.id, batch.processing_status);

    // Poll for completion
    let status = client.batches_get(&batch.id).await?;
    println!("Processing: {}", status.request_counts.processing);
    println!("Succeeded: {}", status.request_counts.succeeded);

    // List all batches
    let all_batches = client.batches_list_all().await?;
    println!("Total batches: {}", all_batches.len());

    Ok(())
}
```

### Token Counting

```rust,no_run
use claude_api::{AnthropicClient, CreateMessageRequest, MessageParam, Model};

#[tokio::main]
async fn main() -> Result<(), claude_api::AnthropicError> {
    let client = AnthropicClient::new("sk-ant-...");

    let request = CreateMessageRequest::new(
        Model::Claude4Sonnet,
        1024,
        vec![MessageParam::user("Hello, how are you?")],
    );

    let count = client.messages_count_tokens(&request).await?;
    println!("Input tokens: {}", count.input_tokens);

    Ok(())
}
```

### Error Handling

```rust,no_run
use claude_api::{AnthropicClient, AnthropicError, CreateMessageRequest, MessageParam, Model};

#[tokio::main]
async fn main() {
    let client = AnthropicClient::new("sk-ant-...");

    let request = CreateMessageRequest::new(
        Model::Claude4Sonnet,
        1024,
        vec![MessageParam::user("Hello")],
    );

    match client.messages_create(&request).await {
        Ok(response) => println!("{}", response.text()),
        Err(AnthropicError::ApiError(e)) => {
            eprintln!("API error ({}): {}", e.status, e.error.message);
            eprintln!("Error type: {}", e.error.error_type);
        }
        Err(AnthropicError::HttpError(e)) => {
            eprintln!("HTTP error ({})", e.status);
        }
        Err(AnthropicError::SystemError(e)) => {
            eprintln!("System error: {:?}", e.message);
        }
    }

    // Check if an error is retryable
    let err = client.messages_create(&request).await.unwrap_err();
    if err.is_retryable() {
        println!("This error is retryable (status: {})", err.status());
    }
}
```

## Configuration

### Builder Pattern

```rust,no_run
use claude_api::AnthropicClient;
use std::time::Duration;

let client = AnthropicClient::new("sk-ant-...")
    .with_base_url("https://custom-proxy.example.com")
    .with_version("2023-06-01")
    .with_beta("prompt-caching-2024-07-31")
    .with_max_retries(5)
    .with_timeout(Duration::from_secs(120));
```

### Environment Variables

```rust,no_run
use claude_api::AnthropicClient;

// Reads ANTHROPIC_API_KEY (required)
// Also reads ANTHROPIC_BASE_URL and ANTHROPIC_API_VERSION (optional)
let client = AnthropicClient::from_env().expect("ANTHROPIC_API_KEY must be set");
```

### Shared HTTP Client

```rust,no_run
use claude_api::AnthropicClient;

let http_client = reqwest::Client::builder()
    .pool_max_idle_per_host(10)
    .build()
    .unwrap();

let client = AnthropicClient::new("sk-ant-...")
    .with_http_client(http_client);
```

## API Coverage

| Endpoint | Method | Status |
|---|---|---|
| `POST /v1/messages` | `messages_create` | Supported |
| `POST /v1/messages` (stream) | `messages_create_stream` | Supported (feature: `streaming`) |
| `POST /v1/messages/count_tokens` | `messages_count_tokens` | Supported |
| `POST /v1/messages/batches` | `batches_create` | Supported |
| `GET /v1/messages/batches/{id}` | `batches_get` | Supported |
| `GET /v1/messages/batches` | `batches_list` | Supported |
| `POST /v1/messages/batches/{id}/cancel` | `batches_cancel` | Supported |
| `GET /v1/models` | `models_list` | Supported |
| `GET /v1/models/{id}` | `models_get` | Supported |
| `POST /v1/files` | `files_upload` | Supported (feature: `files`) |
| `GET /v1/files/{id}` | `files_get` | Supported (feature: `files`) |
| `GET /v1/files` | `files_list` | Supported (feature: `files`) |
| `DELETE /v1/files/{id}` | `files_delete` | Supported (feature: `files`) |

Helper methods with automatic pagination: `batches_list_all`, `models_list_all`, `files_list_all`.

## Feature Flags

| Feature | Description | Additional Dependencies |
|---|---|---|
| `streaming` | SSE streaming for `messages_create_stream` and `MessageStream` | `eventsource-stream`, `futures-core`, `futures-util`, `pin-project-lite` |
| `files` | File upload, list, get, and delete operations | `reqwest/multipart` |
| `server-tools` | Server-side tools: `ServerTool::web_search()`, `ServerTool::code_execution()` | None |

## Model Enum

The `Model` enum provides type-safe model selection:

| Variant | API String |
|---|---|
| `Model::Claude4Opus` | `claude-opus-4-6` |
| `Model::Claude4Sonnet` | `claude-sonnet-4-6` |
| `Model::Claude3_5Haiku` | `claude-haiku-4-5-20251001` |
| `Model::Claude3Haiku` | `claude-3-haiku-20240307` |
| `Model::Custom(String)` | Any custom model ID |

You can also pass raw model ID strings directly to `CreateMessageRequest::new()`.

## Requirements

- Rust 2021 edition (1.56+)
- Tokio async runtime
- An Anthropic API key ([console.anthropic.com](https://console.anthropic.com))

## License

MIT
