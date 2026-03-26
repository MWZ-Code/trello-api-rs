//! Error types for the Trello API client.

/// Errors that can occur when interacting with the Trello API.
#[derive(Debug, thiserror::Error)]
pub enum TrelloError {
    /// The requested resource was not found (HTTP 404).
    #[error("Not found: {0}")]
    NotFound(String),

    /// The Trello API returned an error response.
    #[error("API error ({status}): {message}")]
    Api {
        /// HTTP status code.
        status: u16,
        /// Error message from the API.
        message: String,
    },

    /// An HTTP transport error occurred.
    #[error("Request failed: {0}")]
    Http(#[from] reqwest::Error),

    /// A serialization or deserialization error occurred.
    #[error("Serialization error: {0}")]
    Serde(#[from] serde_json::Error),

    /// A deserialization error with the JSON path to the failing field.
    /// Only produced when the `debug-serde` feature is enabled.
    #[cfg(feature = "debug-serde")]
    #[error("Deserialization error at {path}: {source}")]
    SerdePathError {
        path: String,
        source: serde_json::Error,
    },
}
