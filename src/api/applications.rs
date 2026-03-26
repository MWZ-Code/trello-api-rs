//! API methods for the Applications resource.

use crate::client::BaseClient;
use crate::error::TrelloError;
use crate::parameters;
use reqwest::Method;

/// Applications API group.
///
/// Wraps a reference to [`BaseClient`] and exposes typed endpoint methods
/// for Trello Applications.
pub struct Applications<'a> {
    client: &'a BaseClient,
}

impl<'a> Applications<'a> {
    /// Create a new Applications API group backed by the given client.
    pub fn new(client: &'a BaseClient) -> Self {
        Self { client }
    }

    // ---------------------------------------------------------------
    // applicationsKeyCompliance
    // ---------------------------------------------------------------

    /// Get application key compliance information.
    pub async fn applications_key_compliance(
        &self,
        params: parameters::ApplicationsKeyCompliance,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/applications/{}/compliance", params.key);
        self.client
            .send_request(Method::GET, &path, None, None)
            .await
    }

    /// Get application key compliance information. Callback variant.
    pub async fn applications_key_compliance_with_callback<F>(
        &self,
        params: parameters::ApplicationsKeyCompliance,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.applications_key_compliance(params).await;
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
    fn applications_struct_creation() {
        let client = make_client();
        let apps = Applications::new(&client);
        let _ = &apps;
    }

    #[test]
    fn applications_has_key_compliance_method() {
        let _ = Applications::applications_key_compliance;
        let _ = Applications::applications_key_compliance_with_callback::<
            fn(Result<serde_json::Value, TrelloError>),
        >;
    }
}
