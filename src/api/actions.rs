//! API methods for the Actions resource.

use crate::client::BaseClient;
use crate::error::TrelloError;
use crate::models;
use crate::parameters;
use reqwest::Method;
use serde_json::json;

/// Actions API group.
///
/// Wraps a reference to [`BaseClient`] and exposes typed endpoint methods
/// for Trello Actions.
pub struct Actions<'a> {
    client: &'a BaseClient,
}

impl<'a> Actions<'a> {
    /// Create a new Actions API group backed by the given client.
    pub fn new(client: &'a BaseClient) -> Self {
        Self { client }
    }

    // ---------------------------------------------------------------
    // getAction
    // ---------------------------------------------------------------

    /// Get an Action.
    pub async fn get_action(
        &self,
        params: parameters::GetAction,
    ) -> Result<models::Action, TrelloError> {
        let path = format!("/actions/{}", params.id);
        let query = json!({
            "display": params.display,
            "entities": params.entities,
            "fields": params.fields,
            "member": params.member,
            "member_fields": params.member_fields,
            "memberCreator": params.member_creator,
            "memberCreator_fields": params.member_creator_fields,
        });
        self.client
            .send_request(Method::GET, &path, Some(&query), None)
            .await
    }

    /// Get an Action. Callback variant.
    pub async fn get_action_with_callback<F>(
        &self,
        params: parameters::GetAction,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::Action, TrelloError>) + Send,
    {
        let result = self.get_action(params).await;
        callback(result);
        Ok(())
    }

    // ---------------------------------------------------------------
    // updateAction
    // ---------------------------------------------------------------

    /// Update a specific Action. Only comment actions can be updated.
    /// Used to edit the content of a comment.
    pub async fn update_action(
        &self,
        params: parameters::UpdateAction,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/actions/{}", params.id);
        let query = json!({
            "text": params.text,
        });
        self.client
            .send_request(Method::PUT, &path, Some(&query), None)
            .await
    }

    /// Update a specific Action. Callback variant.
    pub async fn update_action_with_callback<F>(
        &self,
        params: parameters::UpdateAction,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.update_action(params).await;
        callback(result);
        Ok(())
    }

    // ---------------------------------------------------------------
    // deleteAction
    // ---------------------------------------------------------------

    /// Delete a specific action. Only comment actions can be deleted.
    pub async fn delete_action(
        &self,
        params: parameters::DeleteAction,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/actions/{}", params.id);
        self.client
            .send_request(Method::DELETE, &path, None, None)
            .await
    }

    /// Delete a specific action. Callback variant.
    pub async fn delete_action_with_callback<F>(
        &self,
        params: parameters::DeleteAction,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.delete_action(params).await;
        callback(result);
        Ok(())
    }

    // ---------------------------------------------------------------
    // getActionField
    // ---------------------------------------------------------------

    /// Get a specific property of an action.
    pub async fn get_action_field(
        &self,
        params: parameters::GetActionField,
    ) -> Result<models::Action, TrelloError> {
        let path = format!("/actions/{}/{}", params.id, params.field);
        self.client
            .send_request(Method::GET, &path, None, None)
            .await
    }

    /// Get a specific property of an action. Callback variant.
    pub async fn get_action_field_with_callback<F>(
        &self,
        params: parameters::GetActionField,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::Action, TrelloError>) + Send,
    {
        let result = self.get_action_field(params).await;
        callback(result);
        Ok(())
    }

    // ---------------------------------------------------------------
    // getActionBoard
    // ---------------------------------------------------------------

    /// Get the Board for an Action.
    pub async fn get_action_board(
        &self,
        params: parameters::GetActionBoard,
    ) -> Result<models::Board, TrelloError> {
        let path = format!("/actions/{}/board", params.id);
        let query = json!({
            "fields": params.fields,
        });
        self.client
            .send_request(Method::GET, &path, Some(&query), None)
            .await
    }

    /// Get the Board for an Action. Callback variant.
    pub async fn get_action_board_with_callback<F>(
        &self,
        params: parameters::GetActionBoard,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::Board, TrelloError>) + Send,
    {
        let result = self.get_action_board(params).await;
        callback(result);
        Ok(())
    }

    // ---------------------------------------------------------------
    // getActionCard
    // ---------------------------------------------------------------

    /// Get the card for an action.
    pub async fn get_action_card(
        &self,
        params: parameters::GetActionCard,
    ) -> Result<models::Card, TrelloError> {
        let path = format!("/actions/{}/card", params.id);
        let query = json!({
            "fields": params.fields,
        });
        self.client
            .send_request(Method::GET, &path, Some(&query), None)
            .await
    }

    /// Get the card for an action. Callback variant.
    pub async fn get_action_card_with_callback<F>(
        &self,
        params: parameters::GetActionCard,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::Card, TrelloError>) + Send,
    {
        let result = self.get_action_card(params).await;
        callback(result);
        Ok(())
    }

    // ---------------------------------------------------------------
    // getActionList
    // ---------------------------------------------------------------

    /// Get the List for an Action.
    pub async fn get_action_list(
        &self,
        params: parameters::GetActionList,
    ) -> Result<models::List, TrelloError> {
        let path = format!("/actions/{}/list", params.id);
        let query = json!({
            "fields": params.fields,
        });
        self.client
            .send_request(Method::GET, &path, Some(&query), None)
            .await
    }

    /// Get the List for an Action. Callback variant.
    pub async fn get_action_list_with_callback<F>(
        &self,
        params: parameters::GetActionList,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::List, TrelloError>) + Send,
    {
        let result = self.get_action_list(params).await;
        callback(result);
        Ok(())
    }

    // ---------------------------------------------------------------
    // getActionMember
    // ---------------------------------------------------------------

    /// Gets the member of an action (not the creator).
    pub async fn get_action_member(
        &self,
        params: parameters::GetActionMember,
    ) -> Result<models::Member, TrelloError> {
        let path = format!("/actions/{}/member", params.id);
        let query = json!({
            "fields": params.fields,
        });
        self.client
            .send_request(Method::GET, &path, Some(&query), None)
            .await
    }

    /// Gets the member of an action (not the creator). Callback variant.
    pub async fn get_action_member_with_callback<F>(
        &self,
        params: parameters::GetActionMember,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::Member, TrelloError>) + Send,
    {
        let result = self.get_action_member(params).await;
        callback(result);
        Ok(())
    }

    // ---------------------------------------------------------------
    // getActionMemberCreator
    // ---------------------------------------------------------------

    /// Get the Member who created the Action.
    pub async fn get_action_member_creator(
        &self,
        params: parameters::GetActionMemberCreator,
    ) -> Result<models::Member, TrelloError> {
        let path = format!("/actions/{}/memberCreator", params.id);
        let query = json!({
            "fields": params.fields,
        });
        self.client
            .send_request(Method::GET, &path, Some(&query), None)
            .await
    }

    /// Get the Member who created the Action. Callback variant.
    pub async fn get_action_member_creator_with_callback<F>(
        &self,
        params: parameters::GetActionMemberCreator,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::Member, TrelloError>) + Send,
    {
        let result = self.get_action_member_creator(params).await;
        callback(result);
        Ok(())
    }

    // ---------------------------------------------------------------
    // getActionOrganization
    // ---------------------------------------------------------------

    /// Get the Organization of an Action.
    pub async fn get_action_organization(
        &self,
        params: parameters::GetActionOrganization,
    ) -> Result<models::Organization, TrelloError> {
        let path = format!("/actions/{}/organization", params.id);
        let query = json!({
            "fields": params.fields,
        });
        self.client
            .send_request(Method::GET, &path, Some(&query), None)
            .await
    }

    /// Get the Organization of an Action. Callback variant.
    pub async fn get_action_organization_with_callback<F>(
        &self,
        params: parameters::GetActionOrganization,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::Organization, TrelloError>) + Send,
    {
        let result = self.get_action_organization(params).await;
        callback(result);
        Ok(())
    }

    // ---------------------------------------------------------------
    // updateActionText
    // ---------------------------------------------------------------

    /// Update a comment action.
    pub async fn update_action_text(
        &self,
        params: parameters::UpdateActionText,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/actions/{}/text", params.id);
        let query = json!({
            "value": params.value,
        });
        self.client
            .send_request(Method::PUT, &path, Some(&query), None)
            .await
    }

    /// Update a comment action. Callback variant.
    pub async fn update_action_text_with_callback<F>(
        &self,
        params: parameters::UpdateActionText,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.update_action_text(params).await;
        callback(result);
        Ok(())
    }

    // ---------------------------------------------------------------
    // getActionReactions
    // ---------------------------------------------------------------

    /// List reactions for an action.
    pub async fn get_action_reactions(
        &self,
        params: parameters::GetActionReactions,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/actions/{}/reactions", params.id_action);
        let query = json!({
            "member": params.member,
            "emoji": params.emoji,
        });
        self.client
            .send_request(Method::GET, &path, Some(&query), None)
            .await
    }

    /// List reactions for an action. Callback variant.
    pub async fn get_action_reactions_with_callback<F>(
        &self,
        params: parameters::GetActionReactions,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.get_action_reactions(params).await;
        callback(result);
        Ok(())
    }

    // ---------------------------------------------------------------
    // addActionReaction
    // ---------------------------------------------------------------

    /// Adds a new reaction to an action.
    pub async fn add_action_reaction(
        &self,
        params: parameters::AddActionReaction,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/actions/{}/reactions", params.id_action);
        let body = json!({
            "shortName": params.short_name,
            "skinVariation": params.skin_variation,
            "native": params.native,
            "unified": params.unified,
        });
        self.client
            .send_request(Method::POST, &path, None, Some(&body))
            .await
    }

    /// Adds a new reaction to an action. Callback variant.
    pub async fn add_action_reaction_with_callback<F>(
        &self,
        params: parameters::AddActionReaction,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.add_action_reaction(params).await;
        callback(result);
        Ok(())
    }

    // ---------------------------------------------------------------
    // getActionReaction
    // ---------------------------------------------------------------

    /// Get information for a reaction.
    pub async fn get_action_reaction(
        &self,
        params: parameters::GetActionReaction,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/actions/{}/reactions/{}", params.id_action, params.id);
        let query = json!({
            "member": params.member,
            "emoji": params.emoji,
        });
        self.client
            .send_request(Method::GET, &path, Some(&query), None)
            .await
    }

    /// Get information for a reaction. Callback variant.
    pub async fn get_action_reaction_with_callback<F>(
        &self,
        params: parameters::GetActionReaction,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.get_action_reaction(params).await;
        callback(result);
        Ok(())
    }

    // ---------------------------------------------------------------
    // deleteActionReaction
    // ---------------------------------------------------------------

    /// Deletes a reaction.
    pub async fn delete_action_reaction(
        &self,
        params: parameters::DeleteActionReaction,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/actions/{}/reactions/{}", params.id_action, params.id);
        self.client
            .send_request(Method::DELETE, &path, None, None)
            .await
    }

    /// Deletes a reaction. Callback variant.
    pub async fn delete_action_reaction_with_callback<F>(
        &self,
        params: parameters::DeleteActionReaction,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.delete_action_reaction(params).await;
        callback(result);
        Ok(())
    }

    // ---------------------------------------------------------------
    // getActionReactionSummary
    // ---------------------------------------------------------------

    /// List a summary of all reactions for an action.
    pub async fn get_action_reaction_summary(
        &self,
        params: parameters::GetActionReactionSummary,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/actions/{}/reactionsSummary", params.id_action);
        self.client
            .send_request(Method::GET, &path, None, None)
            .await
    }

    /// List a summary of all reactions for an action. Callback variant.
    pub async fn get_action_reaction_summary_with_callback<F>(
        &self,
        params: parameters::GetActionReactionSummary,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.get_action_reaction_summary(params).await;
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
    fn actions_struct_creation() {
        let client = make_client();
        let actions = Actions::new(&client);
        // Verify it holds a reference (just check it compiles and doesn't panic).
        let _ = &actions;
    }

    #[test]
    fn actions_method_count() {
        // Verify the struct has 16 primary methods (+ 16 callback variants = 32 total).
        // This is a compile-time check; the methods below must resolve.
        let client = make_client();
        let a = Actions::new(&client);
        // We cannot call async methods in a sync test, but we can verify they exist
        // by taking references to them as method pointers on the type.
        let _ = Actions::get_action;
        let _ = Actions::get_action_with_callback::<fn(Result<models::Action, TrelloError>)>;
        let _ = Actions::update_action;
        let _ = Actions::delete_action;
        let _ = Actions::get_action_field;
        let _ = Actions::get_action_board;
        let _ = Actions::get_action_card;
        let _ = Actions::get_action_list;
        let _ = Actions::get_action_member;
        let _ = Actions::get_action_member_creator;
        let _ = Actions::get_action_organization;
        let _ = Actions::update_action_text;
        let _ = Actions::get_action_reactions;
        let _ = Actions::add_action_reaction;
        let _ = Actions::get_action_reaction;
        let _ = Actions::delete_action_reaction;
        let _ = Actions::get_action_reaction_summary;
        let _ = a;
    }

    #[test]
    fn actions_callback_variants_exist() {
        let _ = Actions::update_action_with_callback::<fn(Result<serde_json::Value, TrelloError>)>;
        let _ = Actions::delete_action_with_callback::<fn(Result<serde_json::Value, TrelloError>)>;
        let _ = Actions::get_action_field_with_callback::<fn(Result<models::Action, TrelloError>)>;
        let _ = Actions::get_action_board_with_callback::<fn(Result<models::Board, TrelloError>)>;
        let _ = Actions::get_action_card_with_callback::<fn(Result<models::Card, TrelloError>)>;
        let _ = Actions::get_action_list_with_callback::<fn(Result<models::List, TrelloError>)>;
        let _ =
            Actions::get_action_member_with_callback::<fn(Result<models::Member, TrelloError>)>;
        let _ = Actions::get_action_member_creator_with_callback::<
            fn(Result<models::Member, TrelloError>),
        >;
        let _ = Actions::get_action_organization_with_callback::<
            fn(Result<models::Organization, TrelloError>),
        >;
        let _ = Actions::update_action_text_with_callback::<
            fn(Result<serde_json::Value, TrelloError>),
        >;
        let _ = Actions::get_action_reactions_with_callback::<
            fn(Result<serde_json::Value, TrelloError>),
        >;
        let _ = Actions::add_action_reaction_with_callback::<
            fn(Result<serde_json::Value, TrelloError>),
        >;
        let _ = Actions::get_action_reaction_with_callback::<
            fn(Result<serde_json::Value, TrelloError>),
        >;
        let _ = Actions::delete_action_reaction_with_callback::<
            fn(Result<serde_json::Value, TrelloError>),
        >;
        let _ = Actions::get_action_reaction_summary_with_callback::<
            fn(Result<serde_json::Value, TrelloError>),
        >;
    }
}
