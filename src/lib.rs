//! # claude-api
//!
//! A Rust client library for the [Anthropic Claude API](https://docs.anthropic.com/en/api).
//!
//! ## Quick Start
//!
//! ```no_run
//! use claude_api::{AnthropicClient, CreateMessageRequest, MessageParam, Model};
//!
//! # async fn example() -> Result<(), claude_api::AnthropicError> {
//! let client = AnthropicClient::new("sk-ant-...");
//! let text = client.complete(Model::Claude4Sonnet, "Hello!").await?;
//! println!("{text}");
//! # Ok(())
//! # }
//! ```
//!
//! ## Features
//!
//! - **Messages API**: Create messages with text, images, documents, and tool use
//! - **Streaming**: Server-Sent Events streaming with `MessageStream` (feature: `streaming`)
//! - **Batch Processing**: Create and manage message batches
//! - **Token Counting**: Count tokens before sending requests
//! - **Extended Thinking**: Enable chain-of-thought reasoning
//! - **File Uploads**: Upload files for use with the API (feature: `files`)
//! - **Server Tools**: Web search and code execution (feature: `server-tools`)
//! - **Automatic Retries**: Configurable retry logic for transient errors

pub mod api;
pub mod error;
mod http;
pub mod types;

pub use error::*;
pub use types::cache::*;
pub use types::content::*;
pub use types::document::*;
pub use types::image::*;
pub use types::message::*;
pub use types::model::*;
pub use types::model_info::*;
pub use types::thinking::*;
pub use types::tool::*;
pub use types::usage::*;
pub use types::batch::*;
pub use types::file::*;
pub use types::output_config::*;

#[cfg(feature = "streaming")]
pub use types::streaming::*;

#[cfg(feature = "server-tools")]
pub use types::server_tool::*;

#[cfg(feature = "streaming")]
pub use api::messages_streaming::MessageStream;

use std::time::Duration;

const DEFAULT_BASE_URL: &str = "https://api.anthropic.com";
const DEFAULT_API_VERSION: &str = "2023-06-01";
const DEFAULT_TIMEOUT_SECS: u64 = 600;
const DEFAULT_MAX_RETRIES: u32 = 2;

/// The main client for interacting with the Anthropic API.
///
/// # Examples
///
/// ```no_run
/// use claude_api::{AnthropicClient, CreateMessageRequest, MessageParam};
///
/// # async fn example() -> Result<(), claude_api::AnthropicError> {
/// let client = AnthropicClient::new("sk-ant-...");
/// let response = client.messages_create(&CreateMessageRequest::new(
///     "claude-sonnet-4-6",
///     1024,
///     vec![MessageParam::user("Hello!")],
/// )).await?;
/// println!("{}", response.text());
/// # Ok(())
/// # }
/// ```
#[derive(Clone)]
pub struct AnthropicClient {
    pub(crate) api_key: String,
    pub(crate) base_url: String,
    pub(crate) anthropic_version: String,
    pub(crate) beta_features: Vec<String>,
    pub(crate) http_client: reqwest::Client,
    pub(crate) max_retries: u32,
}

impl AnthropicClient {
    /// Create a new client with the given API key.
    pub fn new(api_key: &str) -> Self {
        let http_client = reqwest::Client::builder()
            .timeout(Duration::from_secs(DEFAULT_TIMEOUT_SECS))
            .build()
            .expect("Failed to create HTTP client");

        Self {
            api_key: api_key.to_string(),
            base_url: DEFAULT_BASE_URL.to_string(),
            anthropic_version: DEFAULT_API_VERSION.to_string(),
            beta_features: Vec::new(),
            http_client,
            max_retries: DEFAULT_MAX_RETRIES,
        }
    }

    /// Create a client from the `ANTHROPIC_API_KEY` environment variable.
    ///
    /// Also reads optional `ANTHROPIC_BASE_URL` and `ANTHROPIC_API_VERSION`.
    pub fn from_env() -> Result<Self, AnthropicError> {
        let api_key = std::env::var("ANTHROPIC_API_KEY").map_err(|_| {
            AnthropicSystemError::new(
                "ANTHROPIC_API_KEY environment variable not set".to_string(),
            )
        })?;

        let mut client = Self::new(&api_key);

        if let Ok(base_url) = std::env::var("ANTHROPIC_BASE_URL") {
            client.base_url = base_url;
        }

        if let Ok(version) = std::env::var("ANTHROPIC_API_VERSION") {
            client.anthropic_version = version;
        }

        Ok(client)
    }

    /// Inject an externally-created `reqwest::Client` (for connection pool sharing).
    pub fn with_http_client(mut self, client: reqwest::Client) -> Self {
        self.http_client = client;
        self
    }

    /// Override the base URL (default: `https://api.anthropic.com`).
    pub fn with_base_url(mut self, url: &str) -> Self {
        self.base_url = url.trim_end_matches('/').to_string();
        self
    }

    /// Override the API version header (default: `2023-06-01`).
    pub fn with_version(mut self, version: &str) -> Self {
        self.anthropic_version = version.to_string();
        self
    }

    /// Add a beta feature flag.
    pub fn with_beta(mut self, beta: &str) -> Self {
        self.beta_features.push(beta.to_string());
        self
    }

    /// Set the maximum number of retries for retryable errors (default: 2).
    pub fn with_max_retries(mut self, max_retries: u32) -> Self {
        self.max_retries = max_retries;
        self
    }

    /// Set the request timeout (default: 600 seconds).
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.http_client = reqwest::Client::builder()
            .timeout(timeout)
            .build()
            .expect("Failed to create HTTP client");
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client_new() {
        let client = AnthropicClient::new("test-key");
        assert_eq!(client.api_key, "test-key");
        assert_eq!(client.base_url, "https://api.anthropic.com");
        assert_eq!(client.anthropic_version, "2023-06-01");
        assert!(client.beta_features.is_empty());
        assert_eq!(client.max_retries, 2);
    }

    #[test]
    fn test_client_with_base_url() {
        let client = AnthropicClient::new("test-key").with_base_url("https://custom.api.com/");
        assert_eq!(client.base_url, "https://custom.api.com");
    }

    #[test]
    fn test_client_with_version() {
        let client = AnthropicClient::new("test-key").with_version("2024-01-01");
        assert_eq!(client.anthropic_version, "2024-01-01");
    }

    #[test]
    fn test_client_with_beta() {
        let client = AnthropicClient::new("test-key")
            .with_beta("prompt-caching-2024-07-31")
            .with_beta("max-tokens-3-5-sonnet-2024-07-15");
        assert_eq!(client.beta_features.len(), 2);
    }

    #[test]
    fn test_client_with_max_retries() {
        let client = AnthropicClient::new("test-key").with_max_retries(5);
        assert_eq!(client.max_retries, 5);
    }

    #[test]
    fn test_client_with_timeout() {
        let client =
            AnthropicClient::new("test-key").with_timeout(Duration::from_secs(30));
        assert_eq!(client.api_key, "test-key");
    }

    #[test]
    fn test_client_clone() {
        let client = AnthropicClient::new("test-key").with_base_url("https://custom.com");
        let cloned = client.clone();
        assert_eq!(cloned.api_key, "test-key");
        assert_eq!(cloned.base_url, "https://custom.com");
    }

    #[test]
    fn test_client_from_env_missing_key() {
        std::env::remove_var("ANTHROPIC_API_KEY");
        let result = AnthropicClient::from_env();
        assert!(result.is_err());
    }

    #[test]
    fn test_build_url() {
        let client = AnthropicClient::new("test-key");
        assert_eq!(
            client.build_url("/v1/messages"),
            "https://api.anthropic.com/v1/messages"
        );
    }

    #[test]
    fn test_error_is_retryable() {
        let err = AnthropicError::ApiError(AnthropicApiError {
            status: 429,
            error: AnthropicApiErrorBody {
                error_type: "rate_limit_error".to_string(),
                message: "Rate limited".to_string(),
            },
            http_response_body: None,
        });
        assert!(err.is_retryable());

        let err = AnthropicError::ApiError(AnthropicApiError {
            status: 400,
            error: AnthropicApiErrorBody {
                error_type: "invalid_request_error".to_string(),
                message: "Bad request".to_string(),
            },
            http_response_body: None,
        });
        assert!(!err.is_retryable());
    }

    #[test]
    fn test_error_display() {
        let err = AnthropicError::ApiError(AnthropicApiError {
            status: 401,
            error: AnthropicApiErrorBody {
                error_type: "authentication_error".to_string(),
                message: "Invalid API key".to_string(),
            },
            http_response_body: None,
        });
        assert_eq!(format!("{}", err), "API error (401): Invalid API key");
    }

    #[test]
    fn test_error_system() {
        let err = AnthropicError::SystemError(AnthropicSystemError::new("test error".to_string()));
        assert_eq!(format!("{}", err), "System error: test error");
        assert_eq!(err.status(), 0);
    }

    #[test]
    fn test_error_http() {
        let err =
            AnthropicError::HttpError(AnthropicHttpError::new(502, "Bad gateway".to_string()));
        assert_eq!(format!("{}", err), "HTTP error (502): Bad gateway");
        assert_eq!(err.status(), 502);
    }
}
