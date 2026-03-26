//! API methods for the Emoji resource.

use crate::client::BaseClient;
use crate::error::TrelloError;
use crate::models;
use crate::parameters;
use reqwest::Method;
use serde_json::json;

/// Emoji API group.
///
/// Wraps a reference to [`BaseClient`] and exposes typed endpoint methods
/// for Trello Emoji.
pub struct Emoji<'a> {
    client: &'a BaseClient,
}

impl<'a> Emoji<'a> {
    /// Create a new Emoji API group backed by the given client.
    pub fn new(client: &'a BaseClient) -> Self {
        Self { client }
    }

    // ---------------------------------------------------------------
    // emoji
    // ---------------------------------------------------------------

    /// List available Emoji.
    pub async fn emoji(
        &self,
        params: Option<parameters::Emoji>,
    ) -> Result<models::Emoji, TrelloError> {
        let query = match params {
            Some(p) => json!({
                "locale": p.locale,
                "spritesheets": p.sprite_sheets,
            }),
            None => json!({}),
        };
        self.client
            .send_request(Method::GET, "/emoji", Some(&query), None)
            .await
    }

    /// List available Emoji. Callback variant.
    pub async fn emoji_with_callback<F>(
        &self,
        params: Option<parameters::Emoji>,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::Emoji, TrelloError>) + Send,
    {
        let result = self.emoji(params).await;
        callback(result);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::TrelloConfig;

    fn make_client() -> BaseClient {
        BaseClient::new(TrelloConfig::new("test_key", "test_token"))
    }

    #[test]
    fn emoji_struct_creation() {
        let client = make_client();
        let emoji = Emoji::new(&client);
        let _ = &emoji;
    }

    #[test]
    fn emoji_has_emoji_method() {
        let _ = Emoji::emoji;
        let _ = Emoji::emoji_with_callback::<fn(Result<models::Emoji, TrelloError>)>;
    }

    #[test]
    fn emoji_accepts_option_params() {
        // Compile-time check: the emoji method accepts Option<parameters::Emoji>.
        fn _check(e: &Emoji<'_>) {
            // Cannot actually call async in sync test, but the type signature compiles.
            let _ = e.emoji(None);
            let _ = e.emoji(Some(parameters::Emoji::default()));
        }
    }
}
