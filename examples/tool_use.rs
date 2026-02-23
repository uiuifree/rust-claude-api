//! Tool use example.
//!
//! ```sh
//! ANTHROPIC_API_KEY=sk-ant-... cargo run --example tool_use
//! ```

use claude_api::{
    AnthropicClient, ContentBlockParam, CreateMessageRequest, MessageParam, Model, Tool,
    ToolChoice, ToolResultContent,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = AnthropicClient::from_env()?;

    let weather_tool = Tool::new(
        "get_weather",
        serde_json::json!({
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
        vec![MessageParam::user("What's the weather in Tokyo?")],
    )
    .with_tools(vec![weather_tool])
    .with_tool_choice(ToolChoice::auto());

    let response = client.messages_create(&request).await?;

    if response.has_tool_use() {
        for (id, name, input) in response.tool_use_blocks() {
            println!("Tool call: {name}");
            println!("  Input: {input}");

            // Reconstruct assistant content blocks for the follow-up
            let mut assistant_blocks: Vec<ContentBlockParam> = Vec::new();
            for block in &response.content {
                match block {
                    claude_api::ContentBlock::Text { text } => {
                        assistant_blocks.push(ContentBlockParam::text(text));
                    }
                    claude_api::ContentBlock::ToolUse {
                        id: tool_id,
                        name: tool_name,
                        input: tool_input,
                    } => {
                        assistant_blocks.push(ContentBlockParam::ToolUse {
                            id: tool_id.clone(),
                            name: tool_name.clone(),
                            input: tool_input.clone(),
                            cache_control: None,
                        });
                    }
                    _ => {}
                }
            }

            // Send tool result back
            let tool_result = ContentBlockParam::tool_result(
                id,
                Some(ToolResultContent::Text("Sunny, 25°C".to_string())),
                None,
            );

            let followup = CreateMessageRequest::new(
                Model::Claude4Sonnet,
                1024,
                vec![
                    MessageParam::user("What's the weather in Tokyo?"),
                    MessageParam::assistant(assistant_blocks),
                    MessageParam::user(vec![tool_result]),
                ],
            );

            let final_response = client.messages_create(&followup).await?;
            println!("\nFinal: {}", final_response.text());
        }
    } else {
        println!("{}", response.text());
    }

    Ok(())
}
