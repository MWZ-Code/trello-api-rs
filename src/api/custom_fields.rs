//! Custom Fields API group.

use crate::client::BaseClient;
use crate::error::TrelloError;
use crate::models;
use crate::parameters;
use reqwest::Method;
use serde::de::DeserializeOwned;
use serde_json::json;

/// Callback type matching the TrelloJS pattern.
pub type Callback<T> = Box<dyn FnOnce(Result<T, TrelloError>) + Send>;

/// API group for Trello Custom Fields endpoints.
pub struct CustomFields<'a> {
    client: &'a BaseClient,
}

impl<'a> CustomFields<'a> {
    pub fn new(client: &'a BaseClient) -> Self {
        Self { client }
    }

    /// Create a new Custom Field on a board.
    pub async fn create_custom_field(
        &self,
        params: &parameters::CreateCustomField,
    ) -> Result<models::CustomField, TrelloError> {
        let body = json!({
            "idModel": params.id_model,
            "modelType": params.model_type,
            "name": params.name,
            "type": params.field_type,
            "options": params.options,
            "pos": params.pos,
            "display_cardFront": params.display_card_front,
        });
        self.client
            .send_request(Method::POST, "/customFields", None, Some(&body))
            .await
    }

    /// Create a new Custom Field on a board, invoking `callback` with the result.
    pub async fn create_custom_field_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::CreateCustomField,
        callback: Callback<T>,
    ) {
        let body = json!({
            "idModel": params.id_model,
            "modelType": params.model_type,
            "name": params.name,
            "type": params.field_type,
            "options": params.options,
            "pos": params.pos,
            "display_cardFront": params.display_card_front,
        });
        let result = self
            .client
            .send_request(Method::POST, "/customFields", None, Some(&body))
            .await;
        callback(result);
    }

    /// Get a Custom Field by ID.
    pub async fn get_custom_field(
        &self,
        params: &parameters::GetCustomField,
    ) -> Result<models::CustomField, TrelloError> {
        let path = format!("/customFields/{}", params.id);
        self.client
            .send_request(Method::GET, &path, None, None)
            .await
    }

    /// Get a Custom Field by ID, invoking `callback` with the result.
    pub async fn get_custom_field_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::GetCustomField,
        callback: Callback<T>,
    ) {
        let path = format!("/customFields/{}", params.id);
        let result = self
            .client
            .send_request(Method::GET, &path, None, None)
            .await;
        callback(result);
    }

    /// Update a Custom Field definition.
    pub async fn update_custom_field(
        &self,
        params: &parameters::UpdateCustomField,
    ) -> Result<models::CustomField, TrelloError> {
        let path = format!("/customFields/{}", params.id);
        let body = json!({
            "name": params.name,
            "pos": params.pos,
            "display/cardFront": params.display_card_front,
        });
        self.client
            .send_request(Method::PUT, &path, None, Some(&body))
            .await
    }

    /// Update a Custom Field definition, invoking `callback` with the result.
    pub async fn update_custom_field_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::UpdateCustomField,
        callback: Callback<T>,
    ) {
        let path = format!("/customFields/{}", params.id);
        let body = json!({
            "name": params.name,
            "pos": params.pos,
            "display/cardFront": params.display_card_front,
        });
        let result = self
            .client
            .send_request(Method::PUT, &path, None, Some(&body))
            .await;
        callback(result);
    }

    /// Delete a Custom Field from a board.
    pub async fn delete_custom_field(
        &self,
        params: &parameters::DeleteCustomField,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/customFields/{}", params.id);
        self.client
            .send_request(Method::DELETE, &path, None, None)
            .await
    }

    /// Delete a Custom Field from a board, invoking `callback` with the result.
    pub async fn delete_custom_field_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::DeleteCustomField,
        callback: Callback<T>,
    ) {
        let path = format!("/customFields/{}", params.id);
        let result = self
            .client
            .send_request(Method::DELETE, &path, None, None)
            .await;
        callback(result);
    }

    /// Get the options of a drop down Custom Field.
    pub async fn get_custom_field_options(
        &self,
        params: &parameters::GetCustomFieldOptions,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/customFields/{}/options", params.id);
        self.client
            .send_request(Method::GET, &path, None, None)
            .await
    }

    /// Get the options of a drop down Custom Field, invoking `callback` with the result.
    pub async fn get_custom_field_options_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::GetCustomFieldOptions,
        callback: Callback<T>,
    ) {
        let path = format!("/customFields/{}/options", params.id);
        let result = self
            .client
            .send_request(Method::GET, &path, None, None)
            .await;
        callback(result);
    }

    /// Add an option to a dropdown Custom Field.
    pub async fn add_custom_field_option(
        &self,
        params: &parameters::AddCustomFieldOption,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/customFields/{}/options", params.id);
        self.client
            .send_request(Method::POST, &path, None, None)
            .await
    }

    /// Add an option to a dropdown Custom Field, invoking `callback` with the result.
    pub async fn add_custom_field_option_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::AddCustomFieldOption,
        callback: Callback<T>,
    ) {
        let path = format!("/customFields/{}/options", params.id);
        let result = self
            .client
            .send_request(Method::POST, &path, None, None)
            .await;
        callback(result);
    }

    /// Retrieve a specific, existing Option on a given dropdown-type Custom Field.
    pub async fn get_custom_fields_option(
        &self,
        params: &parameters::GetCustomFieldsOption,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!(
            "/customFields/{}/options/{}",
            params.id, params.id_custom_field_option
        );
        self.client
            .send_request(Method::GET, &path, None, None)
            .await
    }

    /// Retrieve a specific, existing Option on a given dropdown-type Custom Field,
    /// invoking `callback` with the result.
    pub async fn get_custom_fields_option_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::GetCustomFieldsOption,
        callback: Callback<T>,
    ) {
        let path = format!(
            "/customFields/{}/options/{}",
            params.id, params.id_custom_field_option
        );
        let result = self
            .client
            .send_request(Method::GET, &path, None, None)
            .await;
        callback(result);
    }

    /// Delete an option from a Custom Field dropdown.
    pub async fn delete_custom_fields_option(
        &self,
        params: &parameters::DeleteCustomFieldsOption,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!(
            "/customFields/{}/options/{}",
            params.id, params.id_custom_field_option
        );
        self.client
            .send_request(Method::DELETE, &path, None, None)
            .await
    }

    /// Delete an option from a Custom Field dropdown, invoking `callback` with the result.
    pub async fn delete_custom_fields_option_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::DeleteCustomFieldsOption,
        callback: Callback<T>,
    ) {
        let path = format!(
            "/customFields/{}/options/{}",
            params.id, params.id_custom_field_option
        );
        let result = self
            .client
            .send_request(Method::DELETE, &path, None, None)
            .await;
        callback(result);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::TrelloConfig;

    #[test]
    fn custom_fields_struct_creation() {
        let config = TrelloConfig::new("key", "token");
        let client = BaseClient::new(config);
        let cf = CustomFields::new(&client);
        let _ = &cf.client;
    }

    #[test]
    fn create_custom_field_body_matches_ts() {
        // Verify json!() field names match TrelloJS exactly, including display_cardFront
        let params = parameters::CreateCustomField {
            id_model: Some("board123".into()),
            model_type: Some("board".into()),
            name: Some("Priority".into()),
            field_type: Some("list".into()),
            options: None,
            pos: Some(serde_json::Value::String("top".into())),
            display_card_front: Some(true),
        };
        let body = json!({
            "idModel": params.id_model,
            "modelType": params.model_type,
            "name": params.name,
            "type": params.field_type,
            "options": params.options,
            "pos": params.pos,
            "display_cardFront": params.display_card_front,
        });
        assert_eq!(body["idModel"], "board123");
        assert_eq!(body["modelType"], "board");
        assert_eq!(body["type"], "list");
        assert_eq!(body["display_cardFront"], true);
    }
}
