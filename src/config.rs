//! Configuration for the Trello API client.

use crate::error::TrelloError;
use crate::middleware::{Middleware, OnError, OnResponse};

/// Configuration required to authenticate with the Trello API.
///
/// Can be created directly via [`TrelloConfig::new`] for simple cases,
/// or via [`TrelloConfig::builder`] when middleware hooks are needed.
pub struct TrelloConfig {
    /// Trello API key.
    pub key: String,
    /// Trello API token.
    pub token: String,
    /// Optional middleware hooks for observing responses and errors.
    pub middleware: Option<Middleware>,
}

impl std::fmt::Debug for TrelloConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TrelloConfig")
            .field("key", &"[redacted]")
            .field("token", &"[redacted]")
            .field("middleware", &self.middleware)
            .finish()
    }
}

impl Clone for TrelloConfig {
    /// Clone the config without middleware (callbacks are not cloneable).
    fn clone(&self) -> Self {
        Self {
            key: self.key.clone(),
            token: self.token.clone(),
            middleware: None,
        }
    }
}

impl TrelloConfig {
    /// Create a new configuration with the given API key and token (no middleware).
    pub fn new(key: impl Into<String>, token: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            token: token.into(),
            middleware: None,
        }
    }

    /// Create a builder for more advanced configuration including middleware.
    pub fn builder() -> TrelloConfigBuilder {
        TrelloConfigBuilder::default()
    }
}

/// Builder for [`TrelloConfig`] with optional middleware hooks.
#[derive(Default)]
pub struct TrelloConfigBuilder {
    key: Option<String>,
    token: Option<String>,
    on_response: Option<OnResponse>,
    on_error: Option<OnError>,
}

impl TrelloConfigBuilder {
    /// Set the Trello API key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Set the Trello API token.
    pub fn token(mut self, token: impl Into<String>) -> Self {
        self.token = Some(token.into());
        self
    }

    /// Set a callback that is invoked with the raw JSON response on success.
    pub fn on_response(mut self, f: impl Fn(&serde_json::Value) + Send + Sync + 'static) -> Self {
        self.on_response = Some(Box::new(f));
        self
    }

    /// Set a callback that is invoked with the error before it is returned.
    pub fn on_error(mut self, f: impl Fn(&TrelloError) + Send + Sync + 'static) -> Self {
        self.on_error = Some(Box::new(f));
        self
    }

    /// Build the [`TrelloConfig`].
    ///
    /// # Panics
    ///
    /// Panics if `key` or `token` were not set.
    pub fn build(self) -> TrelloConfig {
        let key = self.key.expect("TrelloConfig requires a key");
        let token = self.token.expect("TrelloConfig requires a token");

        let middleware = if self.on_response.is_some() || self.on_error.is_some() {
            Some(Middleware {
                on_response: self.on_response,
                on_error: self.on_error,
            })
        } else {
            None
        };

        TrelloConfig {
            key,
            token,
            middleware,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    #[test]
    fn config_new() {
        let config = TrelloConfig::new("my_key", "my_token");
        assert_eq!(config.key, "my_key");
        assert_eq!(config.token, "my_token");
        assert!(config.middleware.is_none());
    }

    #[test]
    fn config_from_strings() {
        let config = TrelloConfig::new(String::from("k"), String::from("t"));
        assert_eq!(config.key, "k");
        assert_eq!(config.token, "t");
    }

    #[test]
    fn config_clone_drops_middleware() {
        let config = TrelloConfig::builder()
            .key("k")
            .token("t")
            .on_response(|_| {})
            .build();
        assert!(config.middleware.is_some());
        let cloned = config.clone();
        assert_eq!(cloned.key, "k");
        assert!(cloned.middleware.is_none());
    }

    #[test]
    fn builder_basic() {
        let config = TrelloConfig::builder()
            .key("builder_key")
            .token("builder_token")
            .build();
        assert_eq!(config.key, "builder_key");
        assert_eq!(config.token, "builder_token");
        assert!(config.middleware.is_none());
    }

    #[test]
    fn builder_with_on_response() {
        let called = Arc::new(AtomicBool::new(false));
        let called_clone = called.clone();
        let config = TrelloConfig::builder()
            .key("k")
            .token("t")
            .on_response(move |_data| {
                called_clone.store(true, Ordering::SeqCst);
            })
            .build();

        assert!(config.middleware.is_some());
        let mw = config.middleware.as_ref().unwrap();
        assert!(mw.on_response.is_some());
        assert!(mw.on_error.is_none());

        // Invoke the callback
        (mw.on_response.as_ref().unwrap())(&serde_json::json!({"ok": true}));
        assert!(called.load(Ordering::SeqCst));
    }

    #[test]
    fn builder_with_on_error() {
        let called = Arc::new(AtomicBool::new(false));
        let called_clone = called.clone();
        let config = TrelloConfig::builder()
            .key("k")
            .token("t")
            .on_error(move |_err| {
                called_clone.store(true, Ordering::SeqCst);
            })
            .build();

        assert!(config.middleware.is_some());
        let mw = config.middleware.as_ref().unwrap();
        assert!(mw.on_response.is_none());
        assert!(mw.on_error.is_some());

        // Invoke the callback
        let err = TrelloError::NotFound("test".to_string());
        (mw.on_error.as_ref().unwrap())(&err);
        assert!(called.load(Ordering::SeqCst));
    }

    #[test]
    fn builder_with_both_hooks() {
        let config = TrelloConfig::builder()
            .key("k")
            .token("t")
            .on_response(|_| {})
            .on_error(|_| {})
            .build();

        let mw = config.middleware.as_ref().unwrap();
        assert!(mw.on_response.is_some());
        assert!(mw.on_error.is_some());
    }

    #[test]
    #[should_panic(expected = "requires a key")]
    fn builder_missing_key_panics() {
        TrelloConfig::builder().token("t").build();
    }

    #[test]
    #[should_panic(expected = "requires a token")]
    fn builder_missing_token_panics() {
        TrelloConfig::builder().key("k").build();
    }

    #[test]
    fn config_debug_redacts_credentials() {
        let config = TrelloConfig::new("secret_key", "secret_token");
        let debug = format!("{:?}", config);
        assert!(!debug.contains("secret_key"));
        assert!(!debug.contains("secret_token"));
        assert!(debug.contains("[redacted]"));
    }
}
