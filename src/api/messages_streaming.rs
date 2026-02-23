use futures_core::Stream;
use futures_util::StreamExt;
use pin_project_lite::pin_project;
use std::pin::Pin;
use std::task::{Context, Poll};

use crate::error::{AnthropicError, AnthropicSystemError};
use crate::types::content::ContentBlock;
use crate::types::message::{CreateMessageRequest, MessageResponse, StopReason};
use crate::types::streaming::{StreamDelta, StreamEvent};
use crate::types::usage::Usage;
use crate::AnthropicClient;

pin_project! {
    /// A stream of SSE events from the Messages API.
    pub struct MessageStream {
        #[pin]
        inner: Pin<Box<dyn Stream<Item = Result<StreamEvent, AnthropicError>> + Send>>,
    }
}

impl Stream for MessageStream {
    type Item = Result<StreamEvent, AnthropicError>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        self.project().inner.poll_next(cx)
    }
}

impl MessageStream {
    /// Collect all text deltas from the stream into a single string.
    pub async fn collect_text(self) -> Result<String, AnthropicError> {
        let mut text = String::new();
        let mut stream = Box::pin(self);
        while let Some(event) = stream.next().await {
            if let StreamEvent::ContentBlockDelta {
                delta: StreamDelta::TextDelta { text: t },
                ..
            } = event?
            {
                text.push_str(&t);
            }
        }
        Ok(text)
    }

    /// Collect the stream into a complete MessageResponse.
    pub async fn collect_message(self) -> Result<MessageResponse, AnthropicError> {
        let mut message: Option<MessageResponse> = None;
        let mut content_blocks: Vec<(u32, ContentBlock)> = vec![];
        let mut text_buffers: std::collections::HashMap<u32, String> =
            std::collections::HashMap::new();
        let mut json_buffers: std::collections::HashMap<u32, String> =
            std::collections::HashMap::new();
        let mut thinking_buffers: std::collections::HashMap<u32, String> =
            std::collections::HashMap::new();
        let mut signature_buffers: std::collections::HashMap<u32, String> =
            std::collections::HashMap::new();
        let mut final_stop_reason: Option<StopReason> = None;
        let mut final_usage: Option<Usage> = None;

        let mut stream = Box::pin(self);
        while let Some(event) = stream.next().await {
            match event? {
                StreamEvent::MessageStart { message: msg } => {
                    message = Some(msg);
                }
                StreamEvent::ContentBlockStart {
                    index,
                    content_block,
                } => {
                    content_blocks.push((index, content_block));
                }
                StreamEvent::ContentBlockDelta { index, delta } => match delta {
                    StreamDelta::TextDelta { text } => {
                        text_buffers.entry(index).or_default().push_str(&text);
                    }
                    StreamDelta::InputJsonDelta { partial_json } => {
                        json_buffers
                            .entry(index)
                            .or_default()
                            .push_str(&partial_json);
                    }
                    StreamDelta::ThinkingDelta { thinking } => {
                        thinking_buffers
                            .entry(index)
                            .or_default()
                            .push_str(&thinking);
                    }
                    StreamDelta::SignatureDelta { signature } => {
                        signature_buffers
                            .entry(index)
                            .or_default()
                            .push_str(&signature);
                    }
                },
                StreamEvent::MessageDelta { delta, usage } => {
                    if let Some(reason) = delta.stop_reason {
                        final_stop_reason =
                            serde_json::from_value(serde_json::Value::String(reason)).ok();
                    }
                    final_usage = Some(usage);
                }
                _ => {}
            }
        }

        let mut msg = message.ok_or_else(|| {
            AnthropicError::SystemError(AnthropicSystemError::new(
                "No message_start event received".to_string(),
            ))
        })?;

        // Rebuild content blocks with accumulated deltas
        let mut final_content: Vec<ContentBlock> = Vec::new();
        for (index, block) in content_blocks {
            match block {
                ContentBlock::Text { .. } => {
                    let text = text_buffers.remove(&index).unwrap_or_default();
                    final_content.push(ContentBlock::Text { text });
                }
                ContentBlock::ToolUse { id, name, .. } => {
                    let json_str = json_buffers.remove(&index).unwrap_or_default();
                    let input = serde_json::from_str(&json_str).unwrap_or(
                        serde_json::Value::Object(serde_json::Map::new()),
                    );
                    final_content.push(ContentBlock::ToolUse { id, name, input });
                }
                ContentBlock::Thinking { .. } => {
                    let thinking = thinking_buffers.remove(&index).unwrap_or_default();
                    let signature = signature_buffers.remove(&index).unwrap_or_default();
                    final_content.push(ContentBlock::Thinking {
                        thinking,
                        signature,
                    });
                }
                other => final_content.push(other),
            }
        }

        msg.content = final_content;
        if let Some(reason) = final_stop_reason {
            msg.stop_reason = Some(reason);
        }
        if let Some(usage) = final_usage {
            msg.usage = usage;
        }

        Ok(msg)
    }

    /// Return a stream that yields only text deltas.
    pub fn text_stream(
        self,
    ) -> Pin<Box<dyn Stream<Item = Result<String, AnthropicError>> + Send>> {
        Box::pin(self.filter_map(|event| {
            std::future::ready(match event {
                Ok(StreamEvent::ContentBlockDelta {
                    delta: StreamDelta::TextDelta { text },
                    ..
                }) => Some(Ok(text)),
                Err(e) => Some(Err(e)),
                _ => None,
            })
        }))
    }
}

impl AnthropicClient {
    /// Create a streaming message.
    ///
    /// POST /v1/messages (with stream: true)
    pub async fn messages_create_stream(
        &self,
        request: &CreateMessageRequest,
    ) -> Result<MessageStream, AnthropicError> {
        use eventsource_stream::Eventsource;

        let mut req = request.clone();
        req.stream = Some(true);

        let url = self.build_url("/v1/messages");
        let response = self
            .build_request(reqwest::Method::POST, &url)
            .json(&req)
            .send()
            .await?;

        let status = response.status().as_u16();
        if status >= 400 {
            let body = response.text().await.unwrap_or_default();
            if let Ok(error_body) =
                serde_json::from_str::<crate::error::AnthropicApiErrorBody>(&body)
            {
                return Err(crate::error::AnthropicApiError {
                    status,
                    error: error_body,
                    http_response_body: Some(body),
                }
                .into());
            }
            if let Ok(wrapper) = serde_json::from_str::<serde_json::Value>(&body) {
                if let Some(inner) = wrapper.get("error") {
                    if let Ok(error_body) =
                        serde_json::from_value::<crate::error::AnthropicApiErrorBody>(inner.clone())
                    {
                        return Err(crate::error::AnthropicApiError {
                            status,
                            error: error_body,
                            http_response_body: Some(body),
                        }
                        .into());
                    }
                }
            }
            return Err(crate::error::AnthropicHttpError::new(status, body).into());
        }

        let byte_stream = response.bytes_stream();
        let event_stream = byte_stream.eventsource();

        let mapped = event_stream.filter_map(|result| {
            let out = match result {
                Ok(event) => {
                    if event.data == "[DONE]" {
                        None
                    } else {
                        match serde_json::from_str::<StreamEvent>(&event.data) {
                            Ok(stream_event) => Some(Ok(stream_event)),
                            Err(e) => Some(Err(AnthropicError::SystemError(
                                AnthropicSystemError::new(format!(
                                    "Failed to parse SSE event: {}. Data: {}",
                                    e, event.data
                                )),
                            ))),
                        }
                    }
                }
                Err(e) => Some(Err(AnthropicError::SystemError(
                    AnthropicSystemError::new(format!("SSE stream error: {e}")),
                ))),
            };
            std::future::ready(out)
        });

        Ok(MessageStream {
            inner: Box::pin(mapped),
        })
    }
}
