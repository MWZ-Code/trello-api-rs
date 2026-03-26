//! API methods for the Batch resource.

use crate::client::BaseClient;
use crate::error::TrelloError;
use crate::parameters;
use reqwest::Method;
use serde_json::json;

/// Batch API group.
///
/// Wraps a reference to [`BaseClient`] and exposes typed endpoint methods
/// for Trello Batch requests.
pub struct Batch<'a> {
    client: &'a BaseClient,
}

impl<'a> Batch<'a> {
    /// Create a new Batch API group backed by the given client.
    pub fn new(client: &'a BaseClient) -> Self {
        Self { client }
    }

    // ---------------------------------------------------------------
    // getBatch
    // ---------------------------------------------------------------

    /// Make up to 10 GET requests in a single, batched API call.
    pub async fn get_batch(
        &self,
        params: parameters::GetBatch,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "urls": params.urls,
        });
        self.client
            .send_request(Method::GET, "/batch", Some(&query), None)
            .await
    }

    /// Make up to 10 GET requests in a single, batched API call. Callback variant.
    pub async fn get_batch_with_callback<F>(
        &self,
        params: parameters::GetBatch,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.get_batch(params).await;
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
    fn batch_struct_creation() {
        let client = make_client();
        let batch = Batch::new(&client);
        let _ = &batch;
    }

    #[test]
    fn batch_has_get_batch_method() {
        let _ = Batch::get_batch;
        let _ =
            Batch::get_batch_with_callback::<fn(Result<serde_json::Value, TrelloError>)>;
    }
}
