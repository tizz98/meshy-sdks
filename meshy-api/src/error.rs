//! Error types for the Meshy API client

use std::time::Duration;

/// Result type alias for Meshy API operations
pub type Result<T> = std::result::Result<T, MeshyError>;

/// Error types that can occur when using the Meshy API
#[derive(Debug, thiserror::Error)]
pub enum MeshyError {
    /// Authentication failed - invalid or missing API key
    #[error("API authentication failed: {message}")]
    AuthenticationError { message: String },

    /// Rate limit exceeded
    #[error("Rate limit exceeded. Retry after: {retry_after:?}")]
    RateLimitError { retry_after: Option<Duration> },

    /// API task failed during processing
    #[error("Task failed: {reason}")]
    TaskFailedError { reason: String },

    /// Task was cancelled or timed out
    #[error("Task timeout: operation exceeded maximum wait time")]
    TaskTimeoutError,

    /// Invalid request parameters
    #[error("Invalid request: {message}")]
    InvalidRequestError { message: String },

    /// API returned an unexpected response format
    #[error("Invalid API response: {message}")]
    InvalidResponseError { message: String },

    /// Network-related errors
    #[error("Network error: {source}")]
    NetworkError {
        #[from]
        source: reqwest::Error,
    },

    /// JSON serialization/deserialization errors
    #[error("Serialization error: {source}")]
    SerializationError {
        #[from]
        source: serde_json::Error,
    },

    /// URL parsing errors
    #[error("URL error: {source}")]
    UrlError {
        #[from]
        source: url::ParseError,
    },

    /// File I/O errors
    #[error("IO error: {source}")]
    IoError {
        #[from]
        source: std::io::Error,
    },

    /// Webhook-specific errors
    #[cfg(feature = "webhooks")]
    #[error("Webhook error: {message}")]
    WebhookError { message: String },

    /// Bambu Lab integration errors
    #[cfg(feature = "bambu")]
    #[error("Bambu integration error: {message}")]
    BambuError { message: String },

    /// Generic error for unexpected situations
    #[error("Unexpected error: {message}")]
    UnexpectedError { message: String },
}

impl MeshyError {
    /// Create a new authentication error
    pub fn authentication<S: Into<String>>(message: S) -> Self {
        Self::AuthenticationError {
            message: message.into(),
        }
    }

    /// Create a new rate limit error
    pub fn rate_limit(retry_after: Option<Duration>) -> Self {
        Self::RateLimitError { retry_after }
    }

    /// Create a new task failed error
    pub fn task_failed<S: Into<String>>(reason: S) -> Self {
        Self::TaskFailedError {
            reason: reason.into(),
        }
    }

    /// Create a new invalid request error
    pub fn invalid_request<S: Into<String>>(message: S) -> Self {
        Self::InvalidRequestError {
            message: message.into(),
        }
    }

    /// Create a new invalid response error
    pub fn invalid_response<S: Into<String>>(message: S) -> Self {
        Self::InvalidResponseError {
            message: message.into(),
        }
    }

    /// Create a new unexpected error
    pub fn unexpected<S: Into<String>>(message: S) -> Self {
        Self::UnexpectedError {
            message: message.into(),
        }
    }

    /// Check if this error is retryable
    pub fn is_retryable(&self) -> bool {
        matches!(
            self,
            MeshyError::RateLimitError { .. }
                | MeshyError::NetworkError { .. }
                | MeshyError::TaskTimeoutError
        )
    }

    /// Get the retry delay for retryable errors
    pub fn retry_after(&self) -> Option<Duration> {
        match self {
            MeshyError::RateLimitError { retry_after } => *retry_after,
            MeshyError::NetworkError { .. } => Some(Duration::from_secs(1)),
            _ => None,
        }
    }
}

/// Convert HTTP status codes to appropriate errors
impl From<reqwest::StatusCode> for MeshyError {
    fn from(status: reqwest::StatusCode) -> Self {
        match status {
            reqwest::StatusCode::UNAUTHORIZED => {
                MeshyError::authentication("Invalid or missing API key")
            }
            reqwest::StatusCode::TOO_MANY_REQUESTS => MeshyError::rate_limit(None),
            reqwest::StatusCode::BAD_REQUEST => {
                MeshyError::invalid_request("Bad request parameters")
            }
            _ => MeshyError::unexpected(format!("HTTP error: {}", status)),
        }
    }
}
