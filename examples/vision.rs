//! Vision (image input) example.
//!
//! ```sh
//! ANTHROPIC_API_KEY=sk-ant-... cargo run --example vision
//! ```

use claude_api::{
    AnthropicClient, ContentBlockParam, CreateMessageRequest, ImageSource, MessageContent,
    MessageParam, Model, Role,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = AnthropicClient::from_env()?;

    // Image from URL
    let image_block = ContentBlockParam::image(ImageSource::url(
        "https://upload.wikimedia.org/wikipedia/commons/thumb/a/a7/Camponotus_flavomarginatus_ant.jpg/320px-Camponotus_flavomarginatus_ant.jpg",
    ));
    let text_block = ContentBlockParam::text("What is in this image? Describe it briefly.");

    let request = CreateMessageRequest::new(
        Model::Claude4Sonnet,
        1024,
        vec![MessageParam {
            role: Role::User,
            content: MessageContent::Blocks(vec![image_block, text_block]),
        }],
    );

    let response = client.messages_create(&request).await?;
    println!("{}", response.text());

    Ok(())
}
