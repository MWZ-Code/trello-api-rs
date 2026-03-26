//! Middleware hooks for observing Trello API responses and errors.

use crate::error::TrelloError;

/// Callback invoked after a successful API response.
pub type OnResponse = Box<dyn Fn(&serde_json::Value) + Send + Sync>;

/// Callback invoked after an API error is mapped, before it is returned.
pub type OnError = Box<dyn Fn(&TrelloError) + Send + Sync>;

/// Middleware hooks that can observe API responses and errors.
///
/// These callbacks are invoked by the [`BaseClient`](crate::client::BaseClient)
/// after each request. They are for observability only (logging, metrics, etc.)
/// and cannot modify the response or error.
pub struct Middleware {
    /// Called with the raw JSON response body on success.
    pub on_response: Option<OnResponse>,
    /// Called with the mapped error before it is returned.
    pub on_error: Option<OnError>,
}

impl std::fmt::Debug for Middleware {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Middleware")
            .field("on_response", &self.on_response.as_ref().map(|_| "..."))
            .field("on_error", &self.on_error.as_ref().map(|_| "..."))
            .finish()
    }
}
