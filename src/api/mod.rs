//! API endpoint implementations for [`AnthropicClient`](crate::AnthropicClient).
//!
//! Each submodule adds methods to `AnthropicClient` via `impl` blocks.

pub mod messages;
pub mod token_counting;
pub mod models;
pub mod batches;

#[cfg(feature = "streaming")]
pub mod messages_streaming;

#[cfg(feature = "files")]
pub mod files;
