use serde::{Deserialize, Serialize};
use std::fmt;

/// Errors returned by the Anthropic API client.
///
/// This enum covers three categories:
/// - [`AnthropicError::ApiError`]: The API returned a structured error response (e.g., 400, 401, 429).
/// - [`AnthropicError::HttpError`]: An HTTP-level error occurred (e.g., 502 Bad Gateway).
/// - [`AnthropicError::SystemError`]: A client-side error (e.g., JSON parsing, network failure).
#[derive(Debug, Clone)]
pub enum AnthropicError {
    ApiError(AnthropicApiError),
    HttpError(AnthropicHttpError),
    SystemError(AnthropicSystemError),
}

impl AnthropicError {
    /// Returns the HTTP status code associated with this error.
    ///
    /// Returns `0` for system errors that have no HTTP status.
    pub fn status(&self) -> u16 {
        match self {
            AnthropicError::ApiError(e) => e.status,
            AnthropicError::HttpError(e) => e.status,
            AnthropicError::SystemError(_) => 0,
        }
    }

    /// Returns the API error body if this is an [`AnthropicError::ApiError`].
    pub fn api_error(&self) -> Option<&AnthropicApiErrorBody> {
        match self {
            AnthropicError::ApiError(e) => Some(&e.error),
            _ => None,
        }
    }

    /// Returns `true` if this error is retryable.
    ///
    /// Retryable errors include rate limits (429), overloaded (529),
    /// server errors (500-599), and all HTTP errors.
    pub fn is_retryable(&self) -> bool {
        match self {
            AnthropicError::ApiError(e) => matches!(e.status, 429 | 529 | 500..=599),
            AnthropicError::HttpError(_) => true,
            AnthropicError::SystemError(_) => false,
        }
    }
}

impl fmt::Display for AnthropicError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AnthropicError::ApiError(e) => write!(f, "API error ({}): {}", e.status, e.error.message),
            AnthropicError::HttpError(e) => {
                write!(f, "HTTP error ({})", e.status)?;
                if let Some(body) = &e.http_response_body {
                    write!(f, ": {body}")?;
                }
                Ok(())
            }
            AnthropicError::SystemError(e) => {
                write!(f, "System error")?;
                if let Some(msg) = &e.message {
                    write!(f, ": {msg}")?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for AnthropicError {}

impl From<AnthropicApiError> for AnthropicError {
    fn from(value: AnthropicApiError) -> Self {
        AnthropicError::ApiError(value)
    }
}

impl From<AnthropicHttpError> for AnthropicError {
    fn from(value: AnthropicHttpError) -> Self {
        AnthropicError::HttpError(value)
    }
}

impl From<AnthropicSystemError> for AnthropicError {
    fn from(value: AnthropicSystemError) -> Self {
        AnthropicError::SystemError(value)
    }
}

impl From<reqwest::Error> for AnthropicError {
    fn from(e: reqwest::Error) -> Self {
        let status = e.status().map(|s| s.as_u16()).unwrap_or(0);
        if status > 0 {
            AnthropicError::HttpError(AnthropicHttpError {
                status,
                http_response_body: Some(e.to_string()),
            })
        } else {
            AnthropicError::SystemError(AnthropicSystemError {
                message: Some(e.to_string()),
            })
        }
    }
}

impl From<serde_json::Error> for AnthropicError {
    fn from(e: serde_json::Error) -> Self {
        AnthropicError::SystemError(AnthropicSystemError {
            message: Some(format!("JSON error: {e}")),
        })
    }
}

/// A structured API error returned by the Anthropic API.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AnthropicApiError {
    pub status: u16,
    pub error: AnthropicApiErrorBody,
    pub http_response_body: Option<String>,
}

/// The error body within an API error response.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AnthropicApiErrorBody {
    #[serde(rename = "type")]
    pub error_type: String,
    pub message: String,
}

/// An HTTP-level error (non-API-formatted response).
#[derive(Debug, Clone)]
pub struct AnthropicHttpError {
    pub status: u16,
    pub http_response_body: Option<String>,
}

impl AnthropicHttpError {
    /// Create a new HTTP error with the given status code and response body.
    pub fn new(status: u16, body: String) -> Self {
        Self {
            status,
            http_response_body: Some(body),
        }
    }
}

/// A client-side system error (network failure, JSON parsing, etc.).
#[derive(Debug, Clone)]
pub struct AnthropicSystemError {
    pub message: Option<String>,
}

impl AnthropicSystemError {
    /// Create a new system error with the given message.
    pub fn new(message: String) -> Self {
        Self {
            message: Some(message),
        }
    }
}
