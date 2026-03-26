//! Search API endpoints.

use crate::client::BaseClient;
use crate::error::TrelloError;
use crate::models;
use crate::parameters;
use reqwest::Method;
use serde_json::json;

/// API group for Trello search endpoints.
pub struct Search<'a> {
    client: &'a BaseClient,
}

impl<'a> Search<'a> {
    pub fn new(client: &'a BaseClient) -> Self {
        Self { client }
    }

    /// Find what you're looking for in Trello.
    pub async fn get_search(
        &self,
        params: &parameters::GetSearch,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "query": params.query,
            "idBoards": params.id_boards,
            "idOrganizations": params.id_organizations,
            "idCards": params.id_cards,
            "modelTypes": params.model_types,
            "board_fields": params.board_fields.as_deref().or(params.board.as_ref().and_then(|b| b.fields.as_deref())),
            "boards_limit": params.boards_limit.or(params.boards.as_ref().and_then(|b| b.limit)),
            "board_organization": params.board.as_ref().and_then(|b| b.organization.as_deref()),
            "card_fields": params.card_fields.as_deref().or(params.card.as_ref().and_then(|c| c.fields.as_deref())),
            "cards_limit": params.cards_limit.or(params.cards.as_ref().and_then(|c| c.limit)),
            "cards_page": params.cards_page.or(params.cards.as_ref().and_then(|c| c.page)),
            "card_board": params.card_board.or(params.card.as_ref().and_then(|c| c.board)),
            "card_list": params.card_list.or(params.card.as_ref().and_then(|c| c.list)),
            "card_members": params.card_members.or(params.card.as_ref().and_then(|c| c.members)),
            "card_stickers": params.card_stickers.or(params.card.as_ref().and_then(|c| c.stickers)),
            "card_attachments": params.card_attachments.as_deref().or(params.card.as_ref().and_then(|c| if c.attachments.unwrap_or(false) { Some("true") } else { None })),
            "organization_fields": params.organization_fields.as_deref().or(params.organization.as_ref().and_then(|o| o.fields.as_deref())),
            "organizations_limit": params.organizations_limit.or(params.organizations.as_ref().and_then(|o| o.limit)),
            "member_fields": params.member_fields.as_deref().or(params.member.as_ref().and_then(|m| m.fields.as_deref())),
            "members_limit": params.members_limit.or(params.members.as_ref().and_then(|m| m.limit)),
            "partial": params.partial,
        });
        self.client
            .send_request(Method::GET, "/search", Some(&query), None)
            .await
    }

    /// Find what you're looking for in Trello (callback variant).
    pub async fn get_search_with_callback<F>(
        &self,
        params: &parameters::GetSearch,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>),
    {
        let result = self.get_search(params).await;
        callback(result);
        Ok(())
    }

    /// Search for Trello members.
    pub async fn get_search_members(
        &self,
        params: &parameters::GetSearchMembersQuery,
    ) -> Result<Vec<models::Member>, TrelloError> {
        let query = json!({
            "query": params.query,
            "limit": params.limit,
            "idBoard": params.id_board,
            "idOrganization": params.id_organization,
            "onlyOrgMembers": params.only_org_members,
        });
        self.client
            .send_request(Method::GET, "/search/members/", Some(&query), None)
            .await
    }

    /// Search for Trello members (callback variant).
    pub async fn get_search_members_with_callback<F>(
        &self,
        params: &parameters::GetSearchMembersQuery,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<Vec<models::Member>, TrelloError>),
    {
        let result = self.get_search_members(params).await;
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
    fn search_struct_is_constructible() {
        let client = make_client();
        let search = Search::new(&client);
        let _ = &search;
    }

    #[test]
    fn search_is_send_sync() {
        fn assert_send<T: Send>() {}
        fn assert_sync<T: Sync>() {}
        assert_send::<Search<'_>>();
        assert_sync::<Search<'_>>();
    }
}
