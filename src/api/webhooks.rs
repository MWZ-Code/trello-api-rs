//! Webhook API endpoints.

use crate::client::BaseClient;
use crate::error::TrelloError;
use crate::models;
use crate::parameters;
use reqwest::Method;
use serde_json::json;

/// API group for Trello webhook endpoints.
pub struct Webhooks<'a> {
    client: &'a BaseClient,
}

impl<'a> Webhooks<'a> {
    pub fn new(client: &'a BaseClient) -> Self {
        Self { client }
    }

    /// Create a new webhook.
    pub async fn create_webhook(
        &self,
        params: &parameters::CreateWebhook,
    ) -> Result<models::Webhook, TrelloError> {
        let query = json!({
            "description": params.description,
            "callbackURL": params.callback_url,
            "idModel": params.id_model,
            "active": params.active,
        });
        self.client
            .send_request(Method::POST, "/webhooks/", Some(&query), None)
            .await
    }

    /// Create a new webhook (callback variant).
    pub async fn create_webhook_with_callback<F>(
        &self,
        params: &parameters::CreateWebhook,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::Webhook, TrelloError>),
    {
        let result = self.create_webhook(params).await;
        callback(result);
        Ok(())
    }

    /// Get a webhook by ID.
    pub async fn get_webhook(
        &self,
        params: &parameters::GetWebhook,
    ) -> Result<models::Webhook, TrelloError> {
        self.client
            .send_request(
                Method::GET,
                &format!("/webhooks/{}", params.id),
                None,
                None,
            )
            .await
    }

    /// Get a webhook by ID (callback variant).
    pub async fn get_webhook_with_callback<F>(
        &self,
        params: &parameters::GetWebhook,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::Webhook, TrelloError>),
    {
        let result = self.get_webhook(params).await;
        callback(result);
        Ok(())
    }

    /// Update a webhook by ID.
    pub async fn update_webhook(
        &self,
        params: &parameters::UpdateWebhook,
    ) -> Result<models::Webhook, TrelloError> {
        let query = json!({
            "description": params.description,
            "callbackURL": params.callback_url,
            "idModel": params.id_model,
            "active": params.active,
        });
        self.client
            .send_request(
                Method::PUT,
                &format!("/webhooks/{}", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Update a webhook by ID (callback variant).
    pub async fn update_webhook_with_callback<F>(
        &self,
        params: &parameters::UpdateWebhook,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::Webhook, TrelloError>),
    {
        let result = self.update_webhook(params).await;
        callback(result);
        Ok(())
    }

    /// Delete a webhook by ID.
    pub async fn delete_webhook(
        &self,
        params: &parameters::DeleteWebhook,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::DELETE,
                &format!("/webhooks/{}", params.id),
                None,
                None,
            )
            .await
    }

    /// Delete a webhook by ID (callback variant).
    pub async fn delete_webhook_with_callback<F>(
        &self,
        params: &parameters::DeleteWebhook,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>),
    {
        let result = self.delete_webhook(params).await;
        callback(result);
        Ok(())
    }

    /// Get a field on a Webhook.
    pub async fn get_webhook_field(
        &self,
        params: &parameters::GetWebhookField,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::GET,
                &format!("/webhooks/{}/{}", params.id, params.field),
                None,
                None,
            )
            .await
    }

    /// Get a field on a Webhook (callback variant).
    pub async fn get_webhook_field_with_callback<F>(
        &self,
        params: &parameters::GetWebhookField,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>),
    {
        let result = self.get_webhook_field(params).await;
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
    fn webhooks_struct_is_constructible() {
        let client = make_client();
        let webhooks = Webhooks::new(&client);
        let _ = &webhooks;
    }

    #[test]
    fn webhooks_is_send_sync() {
        fn assert_send<T: Send>() {}
        fn assert_sync<T: Sync>() {}
        assert_send::<Webhooks<'_>>();
        assert_sync::<Webhooks<'_>>();
    }
}
