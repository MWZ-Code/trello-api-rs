//! Lists API group.

use crate::client::BaseClient;
use crate::error::TrelloError;
use crate::models;
use crate::parameters;
use reqwest::Method;
use serde::de::DeserializeOwned;
use serde_json::json;

/// Callback type matching the TrelloJS pattern.
pub type Callback<T> = Box<dyn FnOnce(Result<T, TrelloError>) + Send>;

/// API group for Trello Lists endpoints.
pub struct Lists<'a> {
    client: &'a BaseClient,
}

impl<'a> Lists<'a> {
    pub fn new(client: &'a BaseClient) -> Self {
        Self { client }
    }

    /// Get information about a List.
    pub async fn get_list(
        &self,
        params: &parameters::GetList,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/lists/{}", params.id);
        let query = json!({
            "fields": params.fields,
        });
        self.client
            .send_request(Method::GET, &path, Some(&query), None)
            .await
    }

    /// Get information about a List, invoking `callback` with the result.
    pub async fn get_list_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::GetList,
        callback: Callback<T>,
    ) {
        let path = format!("/lists/{}", params.id);
        let query = json!({
            "fields": params.fields,
        });
        let result = self
            .client
            .send_request(Method::GET, &path, Some(&query), None)
            .await;
        callback(result);
    }

    /// Update the properties of a List.
    pub async fn update_list(
        &self,
        params: &parameters::UpdateList,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/lists/{}", params.id);
        let query = json!({
            "name": params.name,
            "closed": params.closed,
            "idBoard": params.id_board,
            "pos": params.pos,
            "subscribed": params.subscribed,
        });
        self.client
            .send_request(Method::PUT, &path, Some(&query), None)
            .await
    }

    /// Update the properties of a List, invoking `callback` with the result.
    pub async fn update_list_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::UpdateList,
        callback: Callback<T>,
    ) {
        let path = format!("/lists/{}", params.id);
        let query = json!({
            "name": params.name,
            "closed": params.closed,
            "idBoard": params.id_board,
            "pos": params.pos,
            "subscribed": params.subscribed,
        });
        let result = self
            .client
            .send_request(Method::PUT, &path, Some(&query), None)
            .await;
        callback(result);
    }

    /// Create a new List on a Board.
    pub async fn create_list(
        &self,
        params: &parameters::CreateList,
    ) -> Result<models::List, TrelloError> {
        let query = json!({
            "name": params.name,
            "idBoard": params.id_board,
            "idListSource": params.id_list_source,
            "pos": params.pos,
        });
        self.client
            .send_request(Method::POST, "/lists", Some(&query), None)
            .await
    }

    /// Create a new List on a Board, invoking `callback` with the result.
    pub async fn create_list_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::CreateList,
        callback: Callback<T>,
    ) {
        let query = json!({
            "name": params.name,
            "idBoard": params.id_board,
            "idListSource": params.id_list_source,
            "pos": params.pos,
        });
        let result = self
            .client
            .send_request(Method::POST, "/lists", Some(&query), None)
            .await;
        callback(result);
    }

    /// Archive all cards in a list.
    pub async fn archive_all_cards_in_list(
        &self,
        params: &parameters::ArchiveAllCardsInList,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/lists/{}/archiveAllCards", params.id);
        self.client
            .send_request(Method::POST, &path, None, None)
            .await
    }

    /// Archive all cards in a list, invoking `callback` with the result.
    pub async fn archive_all_cards_in_list_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::ArchiveAllCardsInList,
        callback: Callback<T>,
    ) {
        let path = format!("/lists/{}/archiveAllCards", params.id);
        let result = self
            .client
            .send_request(Method::POST, &path, None, None)
            .await;
        callback(result);
    }

    /// Move all Cards in a List.
    pub async fn move_all_cards_in_list(
        &self,
        params: &parameters::MoveAllCardsInList,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/lists/{}/moveAllCards", params.id);
        let query = json!({
            "idBoard": params.id_board,
            "idList": params.id_list,
        });
        self.client
            .send_request(Method::POST, &path, Some(&query), None)
            .await
    }

    /// Move all Cards in a List, invoking `callback` with the result.
    pub async fn move_all_cards_in_list_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::MoveAllCardsInList,
        callback: Callback<T>,
    ) {
        let path = format!("/lists/{}/moveAllCards", params.id);
        let query = json!({
            "idBoard": params.id_board,
            "idList": params.id_list,
        });
        let result = self
            .client
            .send_request(Method::POST, &path, Some(&query), None)
            .await;
        callback(result);
    }

    /// Archive or unarchive a list.
    pub async fn set_list_close_state(
        &self,
        params: &parameters::SetListCloseState,
    ) -> Result<models::List, TrelloError> {
        let path = format!("/lists/{}/closed", params.id);
        let query = json!({
            "value": params.value,
        });
        self.client
            .send_request(Method::PUT, &path, Some(&query), None)
            .await
    }

    /// Archive or unarchive a list, invoking `callback` with the result.
    pub async fn set_list_close_state_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::SetListCloseState,
        callback: Callback<T>,
    ) {
        let path = format!("/lists/{}/closed", params.id);
        let query = json!({
            "value": params.value,
        });
        let result = self
            .client
            .send_request(Method::PUT, &path, Some(&query), None)
            .await;
        callback(result);
    }

    /// Move a List to a different Board.
    pub async fn move_list_to_different_board(
        &self,
        params: &parameters::MoveListToDifferentBoard,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/lists/{}/idBoard", params.id);
        let query = json!({
            "value": params.value,
        });
        self.client
            .send_request(Method::PUT, &path, Some(&query), None)
            .await
    }

    /// Move a List to a different Board, invoking `callback` with the result.
    pub async fn move_list_to_different_board_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::MoveListToDifferentBoard,
        callback: Callback<T>,
    ) {
        let path = format!("/lists/{}/idBoard", params.id);
        let query = json!({
            "value": params.value,
        });
        let result = self
            .client
            .send_request(Method::PUT, &path, Some(&query), None)
            .await;
        callback(result);
    }

    /// Rename a list (update a field by name).
    pub async fn rename_list(
        &self,
        params: &parameters::RenameList,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/lists/{}/{}", params.id, params.field);
        let query = json!({
            "value": params.value,
        });
        self.client
            .send_request(Method::PUT, &path, Some(&query), None)
            .await
    }

    /// Rename a list (update a field by name), invoking `callback` with the result.
    pub async fn rename_list_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::RenameList,
        callback: Callback<T>,
    ) {
        let path = format!("/lists/{}/{}", params.id, params.field);
        let query = json!({
            "value": params.value,
        });
        let result = self
            .client
            .send_request(Method::PUT, &path, Some(&query), None)
            .await;
        callback(result);
    }

    /// Get the Actions on a List.
    pub async fn get_list_actions(
        &self,
        params: &parameters::GetListActions,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/lists/{}/actions", params.id);
        let query = json!({
            "filter": params.filter,
        });
        self.client
            .send_request(Method::GET, &path, Some(&query), None)
            .await
    }

    /// Get the Actions on a List, invoking `callback` with the result.
    pub async fn get_list_actions_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::GetListActions,
        callback: Callback<T>,
    ) {
        let path = format!("/lists/{}/actions", params.id);
        let query = json!({
            "filter": params.filter,
        });
        let result = self
            .client
            .send_request(Method::GET, &path, Some(&query), None)
            .await;
        callback(result);
    }

    /// Get the board a list is on.
    pub async fn get_list_board(
        &self,
        params: &parameters::GetListBoard,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/lists/{}/board", params.id);
        let query = json!({
            "fields": params.fields,
        });
        self.client
            .send_request(Method::GET, &path, Some(&query), None)
            .await
    }

    /// Get the board a list is on, invoking `callback` with the result.
    pub async fn get_list_board_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::GetListBoard,
        callback: Callback<T>,
    ) {
        let path = format!("/lists/{}/board", params.id);
        let query = json!({
            "fields": params.fields,
        });
        let result = self
            .client
            .send_request(Method::GET, &path, Some(&query), None)
            .await;
        callback(result);
    }

    /// List the cards in a list.
    pub async fn get_list_cards(
        &self,
        params: &parameters::GetListCards,
    ) -> Result<Vec<models::Card>, TrelloError> {
        let path = format!("/lists/{}/cards", params.id);
        self.client
            .send_request(Method::GET, &path, None, None)
            .await
    }

    /// List the cards in a list, invoking `callback` with the result.
    pub async fn get_list_cards_with_callback<T: DeserializeOwned>(
        &self,
        params: &parameters::GetListCards,
        callback: Callback<T>,
    ) {
        let path = format!("/lists/{}/cards", params.id);
        let result = self
            .client
            .send_request(Method::GET, &path, None, None)
            .await;
        callback(result);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::TrelloConfig;

    #[test]
    fn lists_struct_creation() {
        let config = TrelloConfig::new("key", "token");
        let client = BaseClient::new(config);
        let lists = Lists::new(&client);
        let _ = &lists.client;
    }

    #[test]
    fn update_list_query_params_match_ts() {
        let params = parameters::UpdateList {
            id: "list1".into(),
            name: Some("Done".into()),
            closed: Some(true),
            id_board: None,
            pos: None,
            subscribed: Some(false),
        };
        let query = json!({
            "name": params.name,
            "closed": params.closed,
            "idBoard": params.id_board,
            "pos": params.pos,
            "subscribed": params.subscribed,
        });
        assert_eq!(query["name"], "Done");
        assert_eq!(query["closed"], true);
        assert!(query["idBoard"].is_null());
        assert!(query["pos"].is_null());
        assert_eq!(query["subscribed"], false);
    }
}
