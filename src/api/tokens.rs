//! Token API endpoints.

use crate::client::BaseClient;
use crate::error::TrelloError;
use crate::models;
use crate::parameters;
use reqwest::Method;
use serde_json::json;

/// API group for Trello token endpoints.
pub struct Tokens<'a> {
    client: &'a BaseClient,
}

impl<'a> Tokens<'a> {
    pub fn new(client: &'a BaseClient) -> Self {
        Self { client }
    }

    /// Retrieve information about a token.
    pub async fn get_token(
        &self,
        params: &parameters::GetToken,
    ) -> Result<models::Token, TrelloError> {
        let query = json!({
            "fields": params.fields,
            "webhooks": params.webhooks,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/tokens/{}", params.token),
                Some(&query),
                None,
            )
            .await
    }

    /// Retrieve information about a token (callback variant).
    pub async fn get_token_with_callback<F>(
        &self,
        params: &parameters::GetToken,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::Token, TrelloError>),
    {
        let result = self.get_token(params).await;
        callback(result);
        Ok(())
    }

    /// Retrieve information about a token's owner by token.
    pub async fn get_token_member(
        &self,
        params: &parameters::GetTokenMember,
    ) -> Result<models::Member, TrelloError> {
        let query = json!({
            "fields": params.fields,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/tokens/{}/member", params.token),
                Some(&query),
                None,
            )
            .await
    }

    /// Retrieve information about a token's owner by token (callback variant).
    pub async fn get_token_member_with_callback<F>(
        &self,
        params: &parameters::GetTokenMember,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::Member, TrelloError>),
    {
        let result = self.get_token_member(params).await;
        callback(result);
        Ok(())
    }

    /// Retrieve all webhooks created with a Token.
    pub async fn get_token_webhooks(
        &self,
        params: &parameters::GetTokenWebhooks,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::GET,
                &format!("/tokens/{}/webhooks", params.token),
                None,
                None,
            )
            .await
    }

    /// Retrieve all webhooks created with a Token (callback variant).
    pub async fn get_token_webhooks_with_callback<F>(
        &self,
        params: &parameters::GetTokenWebhooks,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>),
    {
        let result = self.get_token_webhooks(params).await;
        callback(result);
        Ok(())
    }

    /// Create a new webhook for a Token.
    pub async fn create_token_webhooks(
        &self,
        params: &parameters::CreateTokenWebhooks,
    ) -> Result<models::Webhook, TrelloError> {
        let query = json!({
            "description": params.description,
            "callbackURL": params.callback_url,
            "idModel": params.id_model,
        });
        self.client
            .send_request(
                Method::POST,
                &format!("/tokens/{}/webhooks", params.token),
                Some(&query),
                None,
            )
            .await
    }

    /// Create a new webhook for a Token (callback variant).
    pub async fn create_token_webhooks_with_callback<F>(
        &self,
        params: &parameters::CreateTokenWebhooks,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::Webhook, TrelloError>),
    {
        let result = self.create_token_webhooks(params).await;
        callback(result);
        Ok(())
    }

    /// Retrieve a webhook created with a Token.
    pub async fn get_token_webhook(
        &self,
        params: &parameters::GetTokenWebhook,
    ) -> Result<models::Webhook, TrelloError> {
        self.client
            .send_request(
                Method::GET,
                &format!(
                    "/tokens/{}/webhooks/{}",
                    params.token, params.id_webhook
                ),
                None,
                None,
            )
            .await
    }

    /// Retrieve a webhook created with a Token (callback variant).
    pub async fn get_token_webhook_with_callback<F>(
        &self,
        params: &parameters::GetTokenWebhook,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::Webhook, TrelloError>),
    {
        let result = self.get_token_webhook(params).await;
        callback(result);
        Ok(())
    }

    /// Update a Webhook created by Token.
    pub async fn update_token_webhook(
        &self,
        params: &parameters::UpdateTokenWebhook,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "description": params.description,
            "callbackURL": params.callback_url,
            "idModel": params.id_model,
        });
        self.client
            .send_request(
                Method::PUT,
                &format!(
                    "/tokens/{}/webhooks/{}",
                    params.token, params.id_webhook
                ),
                Some(&query),
                None,
            )
            .await
    }

    /// Update a Webhook created by Token (callback variant).
    pub async fn update_token_webhook_with_callback<F>(
        &self,
        params: &parameters::UpdateTokenWebhook,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>),
    {
        let result = self.update_token_webhook(params).await;
        callback(result);
        Ok(())
    }

    /// Delete a webhook created with given token.
    pub async fn delete_token_webhook(
        &self,
        params: &parameters::DeleteTokenWebhook,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::DELETE,
                &format!(
                    "/tokens/{}/webhooks/{}",
                    params.token, params.id_webhook
                ),
                None,
                None,
            )
            .await
    }

    /// Delete a webhook created with given token (callback variant).
    pub async fn delete_token_webhook_with_callback<F>(
        &self,
        params: &parameters::DeleteTokenWebhook,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>),
    {
        let result = self.delete_token_webhook(params).await;
        callback(result);
        Ok(())
    }

    /// Delete a token.
    pub async fn delete_token(
        &self,
        params: &parameters::DeleteToken,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::DELETE,
                &format!("/tokens/{}/", params.token),
                None,
                None,
            )
            .await
    }

    /// Delete a token (callback variant).
    pub async fn delete_token_with_callback<F>(
        &self,
        params: &parameters::DeleteToken,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>),
    {
        let result = self.delete_token(params).await;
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
    fn tokens_struct_is_constructible() {
        let client = make_client();
        let tokens = Tokens::new(&client);
        let _ = &tokens;
    }

    #[test]
    fn tokens_is_send_sync() {
        fn assert_send<T: Send>() {}
        fn assert_sync<T: Sync>() {}
        assert_send::<Tokens<'_>>();
        assert_sync::<Tokens<'_>>();
    }
}
