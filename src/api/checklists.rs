//! Checklists API group.

use crate::client::BaseClient;
use crate::error::TrelloError;
use crate::parameters;
use reqwest::Method;
use serde::de::DeserializeOwned;
use serde_json::json;

/// Callback type matching the TrelloJS pattern.
pub type Callback<T> = Box<dyn FnOnce(Result<T, TrelloError>) + Send>;

/// API group for Trello Checklists endpoints.
pub struct Checklists<'a> {
    client: &'a BaseClient,
}

impl<'a> Checklists<'a> {
    pub fn new(client: &'a BaseClient) -> Self {
        Self { client }
    }

    /// Create a new checklist.
    pub async fn create_checklist(
        &self,
        params: &parameters::CreateChecklist,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "idCard": params.id_card,
            "name": params.name,
            "pos": params.pos,
            "idChecklistSource": params.id_checklist_source,
        });
        self.client
            .send_request(Method::POST, "/checklists", Some(&query), None)
            .await
    }

    /// Create a new checklist, invoking `callback` with the result.
    pub async fn create_checklist_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::CreateChecklist,
        callback: Callback<T>,
    ) {
        let query = json!({
            "idCard": params.id_card,
            "name": params.name,
            "pos": params.pos,
            "idChecklistSource": params.id_checklist_source,
        });
        let result = self
            .client
            .send_request(Method::POST, "/checklists", Some(&query), None)
            .await;
        callback(result);
    }

    /// Get a checklist by ID.
    pub async fn get_checklist(
        &self,
        params: &parameters::GetChecklist,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/checklists/{}", params.id);
        let query = json!({
            "cards": params.cards,
            "checkItems": params.check_items,
            "checkItem_fields": params.check_item_fields,
            "fields": params.fields,
        });
        self.client
            .send_request(Method::GET, &path, Some(&query), None)
            .await
    }

    /// Get a checklist by ID, invoking `callback` with the result.
    pub async fn get_checklist_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::GetChecklist,
        callback: Callback<T>,
    ) {
        let path = format!("/checklists/{}", params.id);
        let query = json!({
            "cards": params.cards,
            "checkItems": params.check_items,
            "checkItem_fields": params.check_item_fields,
            "fields": params.fields,
        });
        let result = self
            .client
            .send_request(Method::GET, &path, Some(&query), None)
            .await;
        callback(result);
    }

    /// Update an existing checklist.
    pub async fn update_checklist(
        &self,
        params: &parameters::UpdateChecklist,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/checklists/{}", params.id);
        let query = json!({
            "name": params.name,
            "pos": params.pos,
        });
        self.client
            .send_request(Method::PUT, &path, Some(&query), None)
            .await
    }

    /// Update an existing checklist, invoking `callback` with the result.
    pub async fn update_checklist_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::UpdateChecklist,
        callback: Callback<T>,
    ) {
        let path = format!("/checklists/{}", params.id);
        let query = json!({
            "name": params.name,
            "pos": params.pos,
        });
        let result = self
            .client
            .send_request(Method::PUT, &path, Some(&query), None)
            .await;
        callback(result);
    }

    /// Delete a checklist.
    pub async fn delete_checklist(
        &self,
        params: &parameters::DeleteChecklist,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/checklists/{}", params.id);
        self.client
            .send_request(Method::DELETE, &path, None, None)
            .await
    }

    /// Delete a checklist, invoking `callback` with the result.
    pub async fn delete_checklist_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::DeleteChecklist,
        callback: Callback<T>,
    ) {
        let path = format!("/checklists/{}", params.id);
        let result = self
            .client
            .send_request(Method::DELETE, &path, None, None)
            .await;
        callback(result);
    }

    /// Get a specific field of a checklist.
    pub async fn get_checklist_field(
        &self,
        params: &parameters::GetChecklistField,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/checklists/{}/{}", params.id, params.field);
        self.client
            .send_request(Method::GET, &path, None, None)
            .await
    }

    /// Get a specific field of a checklist, invoking `callback` with the result.
    pub async fn get_checklist_field_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::GetChecklistField,
        callback: Callback<T>,
    ) {
        let path = format!("/checklists/{}/{}", params.id, params.field);
        let result = self
            .client
            .send_request(Method::GET, &path, None, None)
            .await;
        callback(result);
    }

    /// Update a specific field of a checklist.
    pub async fn update_checklist_field(
        &self,
        params: &parameters::UpdateChecklistField,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/checklists/{}/{}", params.id, params.field);
        let query = json!({
            "value": params.value,
        });
        self.client
            .send_request(Method::PUT, &path, Some(&query), None)
            .await
    }

    /// Update a specific field of a checklist, invoking `callback` with the result.
    pub async fn update_checklist_field_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::UpdateChecklistField,
        callback: Callback<T>,
    ) {
        let path = format!("/checklists/{}/{}", params.id, params.field);
        let query = json!({
            "value": params.value,
        });
        let result = self
            .client
            .send_request(Method::PUT, &path, Some(&query), None)
            .await;
        callback(result);
    }

    /// Get the board a checklist is on.
    pub async fn get_checklist_board(
        &self,
        params: &parameters::GetChecklistBoard,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/checklists/{}/board", params.id);
        let query = json!({
            "fields": params.fields,
        });
        self.client
            .send_request(Method::GET, &path, Some(&query), None)
            .await
    }

    /// Get the board a checklist is on, invoking `callback` with the result.
    pub async fn get_checklist_board_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::GetChecklistBoard,
        callback: Callback<T>,
    ) {
        let path = format!("/checklists/{}/board", params.id);
        let query = json!({
            "fields": params.fields,
        });
        let result = self
            .client
            .send_request(Method::GET, &path, Some(&query), None)
            .await;
        callback(result);
    }

    /// Get the cards in a checklist.
    pub async fn get_checklist_cards(
        &self,
        params: &parameters::GetChecklistCards,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/checklists/{}/cards", params.id);
        self.client
            .send_request(Method::GET, &path, None, None)
            .await
    }

    /// Get the cards in a checklist, invoking `callback` with the result.
    pub async fn get_checklist_cards_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::GetChecklistCards,
        callback: Callback<T>,
    ) {
        let path = format!("/checklists/{}/cards", params.id);
        let result = self
            .client
            .send_request(Method::GET, &path, None, None)
            .await;
        callback(result);
    }

    /// Get the check items on a checklist.
    pub async fn get_checklist_check_items(
        &self,
        params: &parameters::GetChecklistCheckItems,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/checklists/{}/checkItems", params.id);
        let query = json!({
            "filter": params.filter,
            "fields": params.fields,
        });
        self.client
            .send_request(Method::GET, &path, Some(&query), None)
            .await
    }

    /// Get the check items on a checklist, invoking `callback` with the result.
    pub async fn get_checklist_check_items_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::GetChecklistCheckItems,
        callback: Callback<T>,
    ) {
        let path = format!("/checklists/{}/checkItems", params.id);
        let query = json!({
            "filter": params.filter,
            "fields": params.fields,
        });
        let result = self
            .client
            .send_request(Method::GET, &path, Some(&query), None)
            .await;
        callback(result);
    }

    /// Create a new check item in a checklist.
    pub async fn create_checklist_check_items(
        &self,
        params: &parameters::CreateChecklistCheckItems,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/checklists/{}/checkItems", params.id);
        let query = json!({
            "name": params.name,
            "pos": params.pos,
            "checked": params.checked,
        });
        self.client
            .send_request(Method::POST, &path, Some(&query), None)
            .await
    }

    /// Create a new check item in a checklist, invoking `callback` with the result.
    pub async fn create_checklist_check_items_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::CreateChecklistCheckItems,
        callback: Callback<T>,
    ) {
        let path = format!("/checklists/{}/checkItems", params.id);
        let query = json!({
            "name": params.name,
            "pos": params.pos,
            "checked": params.checked,
        });
        let result = self
            .client
            .send_request(Method::POST, &path, Some(&query), None)
            .await;
        callback(result);
    }

    /// Get a specific check item in a checklist.
    pub async fn get_checklist_check_item(
        &self,
        params: &parameters::GetChecklistCheckItem,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!(
            "/checklists/{}/checkItems/{}",
            params.id, params.id_check_item
        );
        let query = json!({
            "fields": params.fields,
        });
        self.client
            .send_request(Method::GET, &path, Some(&query), None)
            .await
    }

    /// Get a specific check item in a checklist, invoking `callback` with the result.
    pub async fn get_checklist_check_item_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::GetChecklistCheckItem,
        callback: Callback<T>,
    ) {
        let path = format!(
            "/checklists/{}/checkItems/{}",
            params.id, params.id_check_item
        );
        let query = json!({
            "fields": params.fields,
        });
        let result = self
            .client
            .send_request(Method::GET, &path, Some(&query), None)
            .await;
        callback(result);
    }

    /// Remove an item from a checklist.
    pub async fn delete_checklist_check_item(
        &self,
        params: &parameters::DeleteChecklistCheckItem,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!(
            "/checklists/{}/checkItems/{}",
            params.id, params.id_check_item
        );
        self.client
            .send_request(Method::DELETE, &path, None, None)
            .await
    }

    /// Remove an item from a checklist, invoking `callback` with the result.
    pub async fn delete_checklist_check_item_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::DeleteChecklistCheckItem,
        callback: Callback<T>,
    ) {
        let path = format!(
            "/checklists/{}/checkItems/{}",
            params.id, params.id_check_item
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
    fn checklists_struct_creation() {
        let config = TrelloConfig::new("key", "token");
        let client = BaseClient::new(config);
        let checklists = Checklists::new(&client);
        // Verify the struct was created successfully by using it
        let _ = &checklists.client;
    }

    #[test]
    fn create_checklist_query_params_match_ts() {
        // Verify that json!() field names match TrelloJS exactly
        let params = parameters::CreateChecklist {
            id_card: "card123".into(),
            name: Some("My Checklist".into()),
            pos: None,
            id_checklist_source: None,
        };
        let query = json!({
            "idCard": params.id_card,
            "name": params.name,
            "pos": params.pos,
            "idChecklistSource": params.id_checklist_source,
        });
        assert_eq!(query["idCard"], "card123");
        assert_eq!(query["name"], "My Checklist");
        assert!(query["pos"].is_null());
        assert!(query["idChecklistSource"].is_null());
    }
}
