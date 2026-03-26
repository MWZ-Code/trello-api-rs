//! Labels API group.

use crate::client::BaseClient;
use crate::error::TrelloError;
use crate::parameters;
use reqwest::Method;
use serde::de::DeserializeOwned;
use serde_json::json;

/// Callback type matching the TrelloJS pattern.
pub type Callback<T> = Box<dyn FnOnce(Result<T, TrelloError>) + Send>;

/// API group for Trello Labels endpoints.
pub struct Labels<'a> {
    client: &'a BaseClient,
}

impl<'a> Labels<'a> {
    pub fn new(client: &'a BaseClient) -> Self {
        Self { client }
    }

    /// Get information about a single Label.
    pub async fn get_label(
        &self,
        params: &parameters::GetLabel,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/labels/{}", params.id);
        let query = json!({
            "fields": params.fields,
        });
        self.client
            .send_request(Method::GET, &path, Some(&query), None)
            .await
    }

    /// Get information about a single Label, invoking `callback` with the result.
    pub async fn get_label_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::GetLabel,
        callback: Callback<T>,
    ) {
        let path = format!("/labels/{}", params.id);
        let query = json!({
            "fields": params.fields,
        });
        let result = self
            .client
            .send_request(Method::GET, &path, Some(&query), None)
            .await;
        callback(result);
    }

    /// Update a label by ID.
    pub async fn update_label(
        &self,
        params: &parameters::UpdateLabel,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/labels/{}", params.id);
        let query = json!({
            "name": params.name,
            "color": params.color,
        });
        self.client
            .send_request(Method::PUT, &path, Some(&query), None)
            .await
    }

    /// Update a label by ID, invoking `callback` with the result.
    pub async fn update_label_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::UpdateLabel,
        callback: Callback<T>,
    ) {
        let path = format!("/labels/{}", params.id);
        let query = json!({
            "name": params.name,
            "color": params.color,
        });
        let result = self
            .client
            .send_request(Method::PUT, &path, Some(&query), None)
            .await;
        callback(result);
    }

    /// Delete a label by ID.
    pub async fn delete_label(
        &self,
        params: &parameters::DeleteLabel,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/labels/{}", params.id);
        self.client
            .send_request(Method::DELETE, &path, None, None)
            .await
    }

    /// Delete a label by ID, invoking `callback` with the result.
    pub async fn delete_label_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::DeleteLabel,
        callback: Callback<T>,
    ) {
        let path = format!("/labels/{}", params.id);
        let result = self
            .client
            .send_request(Method::DELETE, &path, None, None)
            .await;
        callback(result);
    }

    /// Update a field on a label.
    pub async fn update_label_field(
        &self,
        params: &parameters::UpdateLabelField,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/labels/{}/{}", params.id, params.field);
        let query = json!({
            "value": params.value,
        });
        self.client
            .send_request(Method::PUT, &path, Some(&query), None)
            .await
    }

    /// Update a field on a label, invoking `callback` with the result.
    pub async fn update_label_field_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::UpdateLabelField,
        callback: Callback<T>,
    ) {
        let path = format!("/labels/{}/{}", params.id, params.field);
        let query = json!({
            "value": params.value,
        });
        let result = self
            .client
            .send_request(Method::PUT, &path, Some(&query), None)
            .await;
        callback(result);
    }

    /// Create a new Label on a Board.
    pub async fn create_label(
        &self,
        params: &parameters::CreateLabel,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "name": params.name,
            "color": params.color,
            "idBoard": params.id_board,
        });
        self.client
            .send_request(Method::POST, "/labels", Some(&query), None)
            .await
    }

    /// Create a new Label on a Board, invoking `callback` with the result.
    pub async fn create_label_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::CreateLabel,
        callback: Callback<T>,
    ) {
        let query = json!({
            "name": params.name,
            "color": params.color,
            "idBoard": params.id_board,
        });
        let result = self
            .client
            .send_request(Method::POST, "/labels", Some(&query), None)
            .await;
        callback(result);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::TrelloConfig;

    #[test]
    fn labels_struct_creation() {
        let config = TrelloConfig::new("key", "token");
        let client = BaseClient::new(config);
        let labels = Labels::new(&client);
        let _ = &labels.client;
    }

    #[test]
    fn create_label_query_params_match_ts() {
        let params = parameters::CreateLabel {
            name: "Bug".into(),
            color: "red".into(),
            id_board: "board1".into(),
        };
        let query = json!({
            "name": params.name,
            "color": params.color,
            "idBoard": params.id_board,
        });
        assert_eq!(query["name"], "Bug");
        assert_eq!(query["color"], "red");
        assert_eq!(query["idBoard"], "board1");
    }
}
