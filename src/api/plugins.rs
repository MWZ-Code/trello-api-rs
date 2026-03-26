//! Plugins (Power-Ups) API endpoints.

use crate::client::BaseClient;
use crate::error::TrelloError;
use crate::models;
use crate::parameters;
use reqwest::Method;
use serde_json::json;

/// API group for Trello plugin (Power-Up) endpoints.
pub struct Plugins<'a> {
    client: &'a BaseClient,
}

impl<'a> Plugins<'a> {
    pub fn new(client: &'a BaseClient) -> Self {
        Self { client }
    }

    /// Get a plugin.
    pub async fn get_plugin(
        &self,
        params: &parameters::GetPlugin,
    ) -> Result<models::Plugin, TrelloError> {
        self.client
            .send_request(
                Method::GET,
                &format!("/plugins/{}/", params.id),
                None,
                None,
            )
            .await
    }

    /// Get a plugin (callback variant).
    pub async fn get_plugin_with_callback<F>(
        &self,
        params: &parameters::GetPlugin,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::Plugin, TrelloError>),
    {
        let result = self.get_plugin(params).await;
        callback(result);
        Ok(())
    }

    /// Update a Plugin.
    pub async fn update_plugin(
        &self,
        params: &parameters::UpdatePlugin,
    ) -> Result<models::Plugin, TrelloError> {
        self.client
            .send_request(
                Method::PUT,
                &format!("/plugins/{}/", params.id),
                None,
                None,
            )
            .await
    }

    /// Update a Plugin (callback variant).
    pub async fn update_plugin_with_callback<F>(
        &self,
        params: &parameters::UpdatePlugin,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::Plugin, TrelloError>),
    {
        let result = self.update_plugin(params).await;
        callback(result);
        Ok(())
    }

    /// Create a new listing for a given locale for your Power-Up.
    pub async fn create_plugin_listing(
        &self,
        params: &parameters::CreatePluginListing,
    ) -> Result<models::PluginListing, TrelloError> {
        let body = json!({
            "description": params.description,
            "locale": params.locale,
            "overview": params.overview,
            "name": params.name,
        });
        self.client
            .send_request(
                Method::POST,
                &format!("/plugins/{}/listing", params.id_plugin),
                None,
                Some(&body),
            )
            .await
    }

    /// Create a new listing for a given locale for your Power-Up (callback variant).
    pub async fn create_plugin_listing_with_callback<F>(
        &self,
        params: &parameters::CreatePluginListing,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::PluginListing, TrelloError>),
    {
        let result = self.create_plugin_listing(params).await;
        callback(result);
        Ok(())
    }

    /// Get plugin compliance member privacy data.
    pub async fn get_plugin_compliance_member_privacy(
        &self,
        params: &parameters::GetPluginComplianceMemberPrivacy,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::GET,
                &format!("/plugins/{}/compliance/memberPrivacy", params.id),
                None,
                None,
            )
            .await
    }

    /// Get plugin compliance member privacy data (callback variant).
    pub async fn get_plugin_compliance_member_privacy_with_callback<F>(
        &self,
        params: &parameters::GetPluginComplianceMemberPrivacy,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>),
    {
        let result = self.get_plugin_compliance_member_privacy(params).await;
        callback(result);
        Ok(())
    }

    /// Update an existing listing for your Power-Up.
    pub async fn update_plugin_listing(
        &self,
        params: &parameters::UpdatePluginListing,
    ) -> Result<models::PluginListing, TrelloError> {
        let body = json!({
            "description": params.description,
            "locale": params.locale,
            "overview": params.overview,
            "name": params.name,
        });
        self.client
            .send_request(
                Method::PUT,
                &format!(
                    "/plugins/{}/listings/{}",
                    params.id_plugin, params.id_listing
                ),
                None,
                Some(&body),
            )
            .await
    }

    /// Update an existing listing for your Power-Up (callback variant).
    pub async fn update_plugin_listing_with_callback<F>(
        &self,
        params: &parameters::UpdatePluginListing,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::PluginListing, TrelloError>),
    {
        let result = self.update_plugin_listing(params).await;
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
    fn plugins_struct_is_constructible() {
        let client = make_client();
        let plugins = Plugins::new(&client);
        let _ = &plugins;
    }

    #[test]
    fn plugins_is_send_sync() {
        fn assert_send<T: Send>() {}
        fn assert_sync<T: Sync>() {}
        assert_send::<Plugins<'_>>();
        assert_sync::<Plugins<'_>>();
    }
}
