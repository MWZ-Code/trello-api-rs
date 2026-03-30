//! Boards API group — async methods for all `/boards` endpoints.

use crate::client::BaseClient;
use crate::error::TrelloError;
use crate::models;
use crate::parameters;
use reqwest::Method;
use serde_json::json;

/// Provides methods for interacting with Trello Board endpoints.
pub struct Boards<'a> {
    client: &'a BaseClient,
}

impl<'a> Boards<'a> {
    /// Create a new `Boards` API group backed by the given client.
    pub fn new(client: &'a BaseClient) -> Self {
        Self { client }
    }

    // -----------------------------------------------------------------------
    // getBoardMemberships
    // -----------------------------------------------------------------------

    /// Get information about the memberships users have to the board.
    pub async fn get_board_memberships(
        &self,
        params: &parameters::GetBoardMemberships,
    ) -> Result<models::Memberships, TrelloError> {
        let path = format!("/boards/{}/memberships", params.id);
        let query = json!({
            "filter": params.filter,
            "activity": params.activity,
            "orgMemberType": params.org_member_type,
            "member": params.member,
            "member_fields": params.member_fields,
        });
        self.client
            .send_request(Method::GET, &path, Some(&query), None)
            .await
    }

    /// Get information about the memberships users have to the board (callback variant).
    pub async fn get_board_memberships_with_callback<F>(
        &self,
        params: &parameters::GetBoardMemberships,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::Memberships, TrelloError>) + Send,
    {
        let result = self.get_board_memberships(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // getBoard
    // -----------------------------------------------------------------------

    /// Request a single board.
    pub async fn get_board(
        &self,
        params: &parameters::GetBoard,
    ) -> Result<models::Board, TrelloError> {
        let path = format!("/boards/{}", params.id);
        let query = json!({
            "actions": params.actions,
            "boardStars": params.board_stars,
            "cards": params.cards,
            "card_fields": params.card.as_ref().and_then(|c| c.fields.clone()),
            "card_list": params.card.as_ref().and_then(|c| c.list),
            "card_members": params.card.as_ref().and_then(|c| c.members),
            "card_stickers": params.card.as_ref().and_then(|c| c.stickers),
            "card_attachments": params.card.as_ref().and_then(|c| c.attachments),
            "card_pluginData": params.card_plugin_data.or_else(|| params.card.as_ref().and_then(|c| c.plugin_data)),
            "checklists": params.checklists,
            "customFields": params.custom_fields,
            "fields": params.fields,
            "labels": params.labels,
            "lists": params.lists,
            "members": params.members,
            "memberships": params.memberships,
            "pluginData": params.plugin_data,
            "organization": params.organization,
            "organization_pluginData": params.organization_plugin_data,
            "myPrefs": params.my_prefs,
            "tags": params.tags,
        });
        self.client
            .send_request(Method::GET, &path, Some(&query), None)
            .await
    }

    /// Request a single board (callback variant).
    pub async fn get_board_with_callback<F>(
        &self,
        params: &parameters::GetBoard,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::Board, TrelloError>) + Send,
    {
        let result = self.get_board(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // updateBoard
    // -----------------------------------------------------------------------

    /// Update an existing board by id.
    pub async fn update_board(
        &self,
        params: &parameters::UpdateBoard,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/boards/{}", params.id);
        let query = json!({
            "name": params.name,
            "desc": params.desc,
            "closed": params.closed,
            "subscribed": params.subscribed,
            "idOrganization": params.id_organization,
            "prefs/permissionLevel": params.permission_level.as_ref().or_else(|| params.prefs.as_ref().and_then(|p| p.permission_level.as_ref())),
            "prefs/selfJoin": params.self_join.or_else(|| params.prefs.as_ref().and_then(|p| p.self_join)),
            "prefs/cardCovers": params.card_covers.or_else(|| params.prefs.as_ref().and_then(|p| p.card_covers)),
            "prefs/hideVotes": params.hide_votes.or_else(|| params.prefs.as_ref().and_then(|p| p.hide_votes)),
            "prefs/invitations": params.invitations.as_ref().or_else(|| params.prefs.as_ref().and_then(|p| p.invitations.as_ref())),
            "prefs/voting": params.voting.as_ref().or_else(|| params.prefs.as_ref().and_then(|p| p.voting.as_ref())),
            "prefs/comments": params.comments.as_ref().or_else(|| params.prefs.as_ref().and_then(|p| p.comments.as_ref())),
            "prefs/background": params.background.as_ref().or_else(|| params.prefs.as_ref().and_then(|p| p.background.as_ref())),
            "prefs/cardAging": params.card_aging.as_ref().or_else(|| params.prefs.as_ref().and_then(|p| p.card_aging.as_ref())),
            "prefs/calendarFeedEnabled": params.calendar_feed_enabled.or_else(|| params.prefs.as_ref().and_then(|p| p.calendar_feed_enabled)),
            "labelNames/green": params.green.as_ref().or_else(|| params.label_names.as_ref().and_then(|l| l.green.as_ref())),
            "labelNames/yellow": params.yellow.as_ref().or_else(|| params.label_names.as_ref().and_then(|l| l.yellow.as_ref())),
            "labelNames/orange": params.orange.as_ref().or_else(|| params.label_names.as_ref().and_then(|l| l.orange.as_ref())),
            "labelNames/red": params.red.as_ref().or_else(|| params.label_names.as_ref().and_then(|l| l.red.as_ref())),
            "labelNames/purple": params.purple.as_ref().or_else(|| params.label_names.as_ref().and_then(|l| l.purple.as_ref())),
            "labelNames/blue": params.blue.as_ref().or_else(|| params.label_names.as_ref().and_then(|l| l.blue.as_ref())),
        });
        self.client
            .send_request(Method::PUT, &path, Some(&query), None)
            .await
    }

    /// Update an existing board by id (callback variant).
    pub async fn update_board_with_callback<F>(
        &self,
        params: &parameters::UpdateBoard,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.update_board(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // deleteBoard
    // -----------------------------------------------------------------------

    /// Delete a board.
    pub async fn delete_board(
        &self,
        params: &parameters::DeleteBoard,
    ) -> Result<(), TrelloError> {
        let path = format!("/boards/{}", params.id);
        let body = params.body.as_ref();
        self.client
            .send_request::<serde_json::Value>(Method::DELETE, &path, None, body)
            .await?;
        Ok(())
    }

    /// Delete a board (callback variant).
    pub async fn delete_board_with_callback<F>(
        &self,
        params: &parameters::DeleteBoard,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<(), TrelloError>) + Send,
    {
        let result = self.delete_board(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // getBoardField
    // -----------------------------------------------------------------------

    /// Get a single, specific field on a board.
    pub async fn get_board_field(
        &self,
        params: &parameters::GetBoardField,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/boards/{}/{}", params.id, params.field);
        self.client
            .send_request(Method::GET, &path, None, None)
            .await
    }

    /// Get a single, specific field on a board (callback variant).
    pub async fn get_board_field_with_callback<F>(
        &self,
        params: &parameters::GetBoardField,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.get_board_field(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // getBoardActions
    // -----------------------------------------------------------------------

    /// Get Actions on a Board.
    pub async fn get_board_actions(
        &self,
        params: &parameters::GetBoardActions,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/boards/{}/actions", params.board_id);
        let query = json!({
            "filter": params.filter,
        });
        self.client
            .send_request(Method::GET, &path, Some(&query), None)
            .await
    }

    /// Get Actions on a Board (callback variant).
    pub async fn get_board_actions_with_callback<F>(
        &self,
        params: &parameters::GetBoardActions,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.get_board_actions(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // getBoardCard
    // -----------------------------------------------------------------------

    /// Get a single Card on a Board.
    pub async fn get_board_card(
        &self,
        params: &parameters::GetBoardCardById,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/boards/{}/cards/{}", params.id, params.id_card);
        self.client
            .send_request(Method::GET, &path, None, None)
            .await
    }

    /// Get a single Card on a Board (callback variant).
    pub async fn get_board_card_with_callback<F>(
        &self,
        params: &parameters::GetBoardCardById,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.get_board_card(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // getBoardStars
    // -----------------------------------------------------------------------

    /// Get Stars on a Board.
    pub async fn get_board_stars(
        &self,
        params: &parameters::GetBoardStars,
    ) -> Result<Vec<models::BoardStars>, TrelloError> {
        let path = format!("/boards/{}/boardStars", params.board_id);
        self.client
            .send_request(Method::GET, &path, None, None)
            .await
    }

    /// Get Stars on a Board (callback variant).
    pub async fn get_board_stars_with_callback<F>(
        &self,
        params: &parameters::GetBoardStars,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<Vec<models::BoardStars>, TrelloError>) + Send,
    {
        let result = self.get_board_stars(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // getBoardChecklists
    // -----------------------------------------------------------------------

    /// Get all of the checklists on a Board.
    pub async fn get_board_checklists(
        &self,
        params: &parameters::GetBoardChecklists,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/boards/{}/checklists", params.id);
        self.client
            .send_request(Method::GET, &path, None, None)
            .await
    }

    /// Get all of the checklists on a Board (callback variant).
    pub async fn get_board_checklists_with_callback<F>(
        &self,
        params: &parameters::GetBoardChecklists,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.get_board_checklists(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // createBoardChecklist
    // -----------------------------------------------------------------------

    /// Create a new checklist on a board.
    pub async fn create_board_checklist(
        &self,
        params: &parameters::CreateBoardChecklist,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/boards/{}/checklists", params.id);
        let query = json!({
            "name": params.name,
        });
        self.client
            .send_request(Method::POST, &path, Some(&query), None)
            .await
    }

    /// Create a new checklist on a board (callback variant).
    pub async fn create_board_checklist_with_callback<F>(
        &self,
        params: &parameters::CreateBoardChecklist,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.create_board_checklist(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // getBoardCards
    // -----------------------------------------------------------------------

    /// Get all of the open Cards on a Board.
    pub async fn get_board_cards(
        &self,
        params: &parameters::GetBoardCards,
    ) -> Result<Vec<models::Card>, TrelloError> {
        let path = format!("/boards/{}/cards", params.id);
        self.client
            .send_request(Method::GET, &path, None, None)
            .await
    }

    /// Get all of the open Cards on a Board (callback variant).
    pub async fn get_board_cards_with_callback<F>(
        &self,
        params: &parameters::GetBoardCards,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<Vec<models::Card>, TrelloError>) + Send,
    {
        let result = self.get_board_cards(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // getBoardCardsFilter
    // -----------------------------------------------------------------------

    /// Get the Cards on a Board that match a given filter.
    pub async fn get_board_cards_filter(
        &self,
        params: &parameters::GetBoardCardsFilter,
    ) -> Result<Vec<models::Card>, TrelloError> {
        let path = format!("/boards/{}/cards/{}", params.id, params.filter);
        self.client
            .send_request(Method::GET, &path, None, None)
            .await
    }

    /// Get the Cards on a Board that match a given filter (callback variant).
    pub async fn get_board_cards_filter_with_callback<F>(
        &self,
        params: &parameters::GetBoardCardsFilter,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<Vec<models::Card>, TrelloError>) + Send,
    {
        let result = self.get_board_cards_filter(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // getBoardCustomFields
    // -----------------------------------------------------------------------

    /// Get the Custom Field Definitions that exist on a board.
    pub async fn get_board_custom_fields(
        &self,
        params: &parameters::GetBoardCustomFields,
    ) -> Result<Vec<models::CustomField>, TrelloError> {
        let path = format!("/boards/{}/customFields", params.id);
        self.client
            .send_request(Method::GET, &path, None, None)
            .await
    }

    /// Get the Custom Field Definitions that exist on a board (callback variant).
    pub async fn get_board_custom_fields_with_callback<F>(
        &self,
        params: &parameters::GetBoardCustomFields,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<Vec<models::CustomField>, TrelloError>) + Send,
    {
        let result = self.get_board_custom_fields(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // getBoardLabels
    // -----------------------------------------------------------------------

    /// Get all of the Labels on a Board.
    pub async fn get_board_labels(
        &self,
        params: &parameters::GetBoardLabels,
    ) -> Result<Vec<models::Label>, TrelloError> {
        let path = format!("/boards/{}/labels", params.id);
        let query = json!({
            "fields": params.fields,
            "limit": params.limit,
        });
        self.client
            .send_request(Method::GET, &path, Some(&query), None)
            .await
    }

    /// Get all of the Labels on a Board (callback variant).
    pub async fn get_board_labels_with_callback<F>(
        &self,
        params: &parameters::GetBoardLabels,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<Vec<models::Label>, TrelloError>) + Send,
    {
        let result = self.get_board_labels(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // createBoardLabel
    // -----------------------------------------------------------------------

    /// Create a new Label on a Board.
    pub async fn create_board_label(
        &self,
        params: &parameters::CreateBoardLabel,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/boards/{}/labels", params.id);
        let query = json!({
            "name": params.name,
            "color": params.color,
        });
        self.client
            .send_request(Method::POST, &path, Some(&query), None)
            .await
    }

    /// Create a new Label on a Board (callback variant).
    pub async fn create_board_label_with_callback<F>(
        &self,
        params: &parameters::CreateBoardLabel,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.create_board_label(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // getBoardLists
    // -----------------------------------------------------------------------

    /// Get the Lists on a Board.
    pub async fn get_board_lists(
        &self,
        params: &parameters::GetBoardLists,
    ) -> Result<Vec<models::List>, TrelloError> {
        let path = format!("/boards/{}/lists", params.id);
        let query = json!({
            "cards": params.cards,
            "card_fields": params.card_fields,
            "filter": params.filter,
            "fields": params.fields,
        });
        self.client
            .send_request(Method::GET, &path, Some(&query), None)
            .await
    }

    /// Get the Lists on a Board (callback variant).
    pub async fn get_board_lists_with_callback<F>(
        &self,
        params: &parameters::GetBoardLists,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<Vec<models::List>, TrelloError>) + Send,
    {
        let result = self.get_board_lists(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // createBoardList
    // -----------------------------------------------------------------------

    /// Create a new List on a Board.
    pub async fn create_board_list(
        &self,
        params: &parameters::CreateBoardList,
    ) -> Result<models::List, TrelloError> {
        let path = format!("/boards/{}/lists", params.id);
        let query = json!({
            "name": params.name,
            "pos": params.pos,
        });
        self.client
            .send_request(Method::POST, &path, Some(&query), None)
            .await
    }

    /// Create a new List on a Board (callback variant).
    pub async fn create_board_list_with_callback<F>(
        &self,
        params: &parameters::CreateBoardList,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::List, TrelloError>) + Send,
    {
        let result = self.create_board_list(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // getBoardListsFilter
    // -----------------------------------------------------------------------

    /// Get filtered Lists on a Board.
    pub async fn get_board_lists_filter(
        &self,
        params: &parameters::GetBoardListsFilter,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/boards/{}/lists/{}", params.id, params.filter);
        self.client
            .send_request(Method::GET, &path, None, None)
            .await
    }

    /// Get filtered Lists on a Board (callback variant).
    pub async fn get_board_lists_filter_with_callback<F>(
        &self,
        params: &parameters::GetBoardListsFilter,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.get_board_lists_filter(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // getBoardMembers
    // -----------------------------------------------------------------------

    /// Get the Members for a board.
    pub async fn get_board_members(
        &self,
        params: &parameters::GetBoardMembers,
    ) -> Result<Vec<models::Member>, TrelloError> {
        let path = format!("/boards/{}/members", params.id);
        self.client
            .send_request(Method::GET, &path, None, None)
            .await
    }

    /// Get the Members for a board (callback variant).
    pub async fn get_board_members_with_callback<F>(
        &self,
        params: &parameters::GetBoardMembers,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<Vec<models::Member>, TrelloError>) + Send,
    {
        let result = self.get_board_members(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // inviteMember
    // -----------------------------------------------------------------------

    /// Invite a Member to a Board via their email address.
    pub async fn invite_member(
        &self,
        params: &parameters::InviteMember,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/boards/{}/members", params.id);
        let query = json!({
            "email": params.email,
            "type": params.r#type,
        });
        let body = json!({
            "fullName": params.full_name,
        });
        self.client
            .send_request(Method::PUT, &path, Some(&query), Some(&body))
            .await
    }

    /// Invite a Member to a Board via their email address (callback variant).
    pub async fn invite_member_with_callback<F>(
        &self,
        params: &parameters::InviteMember,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.invite_member(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // addMemberToBoard
    // -----------------------------------------------------------------------

    /// Add a member to the board.
    pub async fn add_member_to_board(
        &self,
        params: &parameters::AddMemberToBoard,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/boards/{}/members/{}", params.id, params.id_member);
        let query = json!({
            "type": params.r#type,
            "allowBillableGuest": params.allow_billable_guest,
        });
        self.client
            .send_request(Method::PUT, &path, Some(&query), None)
            .await
    }

    /// Add a member to the board (callback variant).
    pub async fn add_member_to_board_with_callback<F>(
        &self,
        params: &parameters::AddMemberToBoard,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.add_member_to_board(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // removeMemberFromBoard
    // -----------------------------------------------------------------------

    /// Remove a member from a board.
    pub async fn remove_member_from_board(
        &self,
        params: &parameters::RemoveMemberFromBoard,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/boards/{}/members/{}", params.id, params.id_member);
        self.client
            .send_request(Method::DELETE, &path, None, None)
            .await
    }

    /// Remove a member from a board (callback variant).
    pub async fn remove_member_from_board_with_callback<F>(
        &self,
        params: &parameters::RemoveMemberFromBoard,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.remove_member_from_board(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // updateMemberOnBoard
    // -----------------------------------------------------------------------

    /// Update an existing board membership by id.
    pub async fn update_member_on_board(
        &self,
        params: &parameters::UpdateMemberOnBoard,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!(
            "/boards/{}/memberships/{}",
            params.id, params.id_membership
        );
        let query = json!({
            "type": params.r#type,
            "member_fields": params.member_fields,
        });
        self.client
            .send_request(Method::PUT, &path, Some(&query), None)
            .await
    }

    /// Update an existing board membership by id (callback variant).
    pub async fn update_member_on_board_with_callback<F>(
        &self,
        params: &parameters::UpdateMemberOnBoard,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.update_member_on_board(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // updateEmailPosition
    // -----------------------------------------------------------------------

    /// Update emailPosition Pref on a Board.
    pub async fn update_email_position(
        &self,
        params: &parameters::UpdateEmailPosition,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/boards/{}/myPrefs/emailPosition", params.id);
        let query = json!({
            "value": params.value,
        });
        self.client
            .send_request(Method::PUT, &path, Some(&query), None)
            .await
    }

    /// Update emailPosition Pref on a Board (callback variant).
    pub async fn update_email_position_with_callback<F>(
        &self,
        params: &parameters::UpdateEmailPosition,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.update_email_position(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // changeEmailList
    // -----------------------------------------------------------------------

    /// Change the default list that email-to-board cards are created in.
    pub async fn change_email_list(
        &self,
        params: &parameters::ChangeEmailList,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/boards/{}/myPrefs/idEmailList", params.id);
        let query = json!({
            "value": params.value,
        });
        self.client
            .send_request(Method::PUT, &path, Some(&query), None)
            .await
    }

    /// Change the default list that email-to-board cards are created in (callback variant).
    pub async fn change_email_list_with_callback<F>(
        &self,
        params: &parameters::ChangeEmailList,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.change_email_list(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // updateShowListGuide
    // -----------------------------------------------------------------------

    /// Update showListGuide pref on a Board.
    pub async fn update_show_list_guide(
        &self,
        params: &parameters::UpdateShowListGuide,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/boards/{}/myPrefs/showListGuide", params.id);
        let query = json!({
            "value": params.value,
        });
        self.client
            .send_request(Method::PUT, &path, Some(&query), None)
            .await
    }

    /// Update showListGuide pref on a Board (callback variant).
    pub async fn update_show_list_guide_with_callback<F>(
        &self,
        params: &parameters::UpdateShowListGuide,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.update_show_list_guide(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // updateShowSidebar
    // -----------------------------------------------------------------------

    /// Update showSidebar pref on a Board.
    pub async fn update_show_sidebar(
        &self,
        params: &parameters::UpdateShowSidebar,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/boards/{}/myPrefs/showSidebar", params.id);
        let query = json!({
            "value": params.value,
        });
        self.client
            .send_request(Method::PUT, &path, Some(&query), None)
            .await
    }

    /// Update showSidebar pref on a Board (callback variant).
    pub async fn update_show_sidebar_with_callback<F>(
        &self,
        params: &parameters::UpdateShowSidebar,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.update_show_sidebar(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // updateShowSidebarActivity
    // -----------------------------------------------------------------------

    /// Update showSidebarActivity pref on a Board.
    pub async fn update_show_sidebar_activity(
        &self,
        params: &parameters::UpdateShowSidebarActivity,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/boards/{}/myPrefs/showSidebarActivity", params.id);
        let query = json!({
            "value": params.value,
        });
        self.client
            .send_request(Method::PUT, &path, Some(&query), None)
            .await
    }

    /// Update showSidebarActivity pref on a Board (callback variant).
    pub async fn update_show_sidebar_activity_with_callback<F>(
        &self,
        params: &parameters::UpdateShowSidebarActivity,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.update_show_sidebar_activity(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // updateShowSidebarBoardActions
    // -----------------------------------------------------------------------

    /// Update showSidebarBoardActions pref on a Board.
    pub async fn update_show_sidebar_board_actions(
        &self,
        params: &parameters::UpdateShowSidebarBoardActions,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/boards/{}/myPrefs/showSidebarBoardActions", params.id);
        let query = json!({
            "value": params.value,
        });
        self.client
            .send_request(Method::PUT, &path, Some(&query), None)
            .await
    }

    /// Update showSidebarBoardActions pref on a Board (callback variant).
    pub async fn update_show_sidebar_board_actions_with_callback<F>(
        &self,
        params: &parameters::UpdateShowSidebarBoardActions,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.update_show_sidebar_board_actions(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // updateShowSidebarMembers
    // -----------------------------------------------------------------------

    /// Update showSidebarMembers pref on a Board.
    pub async fn update_show_sidebar_members(
        &self,
        params: &parameters::UpdateShowSidebarMembers,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/boards/{}/myPrefs/showSidebarMembers", params.id);
        let query = json!({
            "value": params.value,
        });
        self.client
            .send_request(Method::PUT, &path, Some(&query), None)
            .await
    }

    /// Update showSidebarMembers pref on a Board (callback variant).
    pub async fn update_show_sidebar_members_with_callback<F>(
        &self,
        params: &parameters::UpdateShowSidebarMembers,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.update_show_sidebar_members(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // createBoard
    // -----------------------------------------------------------------------

    /// Create a new board.
    pub async fn create_board(
        &self,
        params: &parameters::CreateBoard,
    ) -> Result<models::Board, TrelloError> {
        let query = json!({
            "name": params.name,
            "defaultLabels": params.default_labels,
            "defaultLists": params.default_lists,
            "desc": params.desc,
            "idOrganization": params.id_organization,
            "idBoardSource": params.id_board_source,
            "keepFromSource": params.keep_from_source,
            "powerUps": params.power_ups,
            "prefs_permissionLevel": params.prefs_permission_level.as_ref().or_else(|| params.prefs.as_ref().and_then(|p| p.permission_level.as_ref())),
            "prefs_voting": params.prefs_voting.as_ref().or_else(|| params.prefs.as_ref().and_then(|p| p.voting.as_ref())),
            "prefs_comments": params.prefs_comments.as_ref().or_else(|| params.prefs.as_ref().and_then(|p| p.comments.as_ref())),
            "prefs_invitations": params.prefs_invitations.as_ref().or_else(|| params.prefs.as_ref().and_then(|p| p.invitations.as_ref())),
            "prefs_selfJoin": params.prefs_self_join.or_else(|| params.prefs.as_ref().and_then(|p| p.self_join)),
            "prefs_cardCovers": params.prefs_card_covers.or_else(|| params.prefs.as_ref().and_then(|p| p.card_covers)),
            "prefs_background": params.prefs_background.as_ref().or_else(|| params.prefs.as_ref().and_then(|p| p.background.as_ref())),
            "prefs_cardAging": params.prefs_card_aging.as_ref().or_else(|| params.prefs.as_ref().and_then(|p| p.card_aging.as_ref())),
        });
        self.client
            .send_request(Method::POST, "/boards/", Some(&query), None)
            .await
    }

    /// Create a new board (callback variant).
    pub async fn create_board_with_callback<F>(
        &self,
        params: &parameters::CreateBoard,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::Board, TrelloError>) + Send,
    {
        let result = self.create_board(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // createCalendarKey
    // -----------------------------------------------------------------------

    /// Generate a calendar key for a board.
    pub async fn create_calendar_key(
        &self,
        params: &parameters::CreateCalendarKey,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/boards/{}/calendarKey/generate", params.id);
        self.client
            .send_request(Method::POST, &path, None, None)
            .await
    }

    /// Generate a calendar key for a board (callback variant).
    pub async fn create_calendar_key_with_callback<F>(
        &self,
        params: &parameters::CreateCalendarKey,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.create_calendar_key(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // createEmailKey
    // -----------------------------------------------------------------------

    /// Generate an email key for a board.
    pub async fn create_email_key(
        &self,
        params: &parameters::CreateEmailKey,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/boards/{}/emailKey/generate", params.id);
        self.client
            .send_request(Method::POST, &path, None, None)
            .await
    }

    /// Generate an email key for a board (callback variant).
    pub async fn create_email_key_with_callback<F>(
        &self,
        params: &parameters::CreateEmailKey,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.create_email_key(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // createIdTags
    // -----------------------------------------------------------------------

    /// Create/add a tag to a board.
    pub async fn create_id_tags(
        &self,
        params: &parameters::CreateIdTags,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/boards/{}/idTags", params.id);
        let query = json!({
            "value": params.value,
        });
        self.client
            .send_request(Method::POST, &path, Some(&query), None)
            .await
    }

    /// Create/add a tag to a board (callback variant).
    pub async fn create_id_tags_with_callback<F>(
        &self,
        params: &parameters::CreateIdTags,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.create_id_tags(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // markAsViewed
    // -----------------------------------------------------------------------

    /// Mark a board as viewed.
    pub async fn mark_as_viewed(
        &self,
        params: &parameters::MarkAsViewed,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/boards/{}/markedAsViewed", params.id);
        self.client
            .send_request(Method::POST, &path, None, None)
            .await
    }

    /// Mark a board as viewed (callback variant).
    pub async fn mark_as_viewed_with_callback<F>(
        &self,
        params: &parameters::MarkAsViewed,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.mark_as_viewed(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // createPowerUp (deprecated)
    // -----------------------------------------------------------------------

    /// Create/enable a power-up on a board (legacy, deprecated).
    #[deprecated(note = "Was removed from API")]
    pub async fn create_power_up(
        &self,
        params: &parameters::CreatePowerUp,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/boards/{}/powerUps", params.id);
        let query = json!({
            "value": params.value,
        });
        self.client
            .send_request(Method::POST, &path, Some(&query), None)
            .await
    }

    /// Create/enable a power-up on a board (legacy, deprecated, callback variant).
    #[deprecated(note = "Was removed from API")]
    pub async fn create_power_up_with_callback<F>(
        &self,
        params: &parameters::CreatePowerUp,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        #[allow(deprecated)]
        let result = self.create_power_up(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // deletePowerUp (deprecated)
    // -----------------------------------------------------------------------

    /// Delete/disable a power-up from a board (legacy, deprecated).
    #[deprecated(note = "Was removed from API")]
    pub async fn delete_power_up(
        &self,
        params: &parameters::DeletePowerUp,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/boards/{}/powerUps/{}", params.id, params.power_up);
        self.client
            .send_request(Method::DELETE, &path, None, None)
            .await
    }

    /// Delete/disable a power-up from a board (legacy, deprecated, callback variant).
    #[deprecated(note = "Was removed from API")]
    pub async fn delete_power_up_with_callback<F>(
        &self,
        params: &parameters::DeletePowerUp,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        #[allow(deprecated)]
        let result = self.delete_power_up(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // getEnabledPowerUps (deprecated)
    // -----------------------------------------------------------------------

    /// Get the enabled Power-Ups on a board (deprecated).
    #[deprecated(note = "Will be removed from API")]
    pub async fn get_enabled_power_ups(
        &self,
        params: &parameters::GetEnabledPowerUps,
    ) -> Result<Vec<models::Plugin>, TrelloError> {
        let path = format!("/boards/{}/boardPlugins", params.id);
        self.client
            .send_request(Method::GET, &path, None, None)
            .await
    }

    /// Get the enabled Power-Ups on a board (deprecated, callback variant).
    #[deprecated(note = "Will be removed from API")]
    pub async fn get_enabled_power_ups_with_callback<F>(
        &self,
        params: &parameters::GetEnabledPowerUps,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<Vec<models::Plugin>, TrelloError>) + Send,
    {
        #[allow(deprecated)]
        let result = self.get_enabled_power_ups(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // enablePowerUp (deprecated)
    // -----------------------------------------------------------------------

    /// Enable a Power-Up on a Board (deprecated).
    #[deprecated(note = "Will be removed from API")]
    pub async fn enable_power_up(
        &self,
        params: &parameters::EnablePowerUp,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/boards/{}/boardPlugins", params.id);
        let query = json!({
            "idPlugin": params.id_plugin,
        });
        self.client
            .send_request(Method::POST, &path, Some(&query), None)
            .await
    }

    /// Enable a Power-Up on a Board (deprecated, callback variant).
    #[deprecated(note = "Will be removed from API")]
    pub async fn enable_power_up_with_callback<F>(
        &self,
        params: &parameters::EnablePowerUp,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        #[allow(deprecated)]
        let result = self.enable_power_up(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // disablePowerUp (deprecated)
    // -----------------------------------------------------------------------

    /// Disable a Power-Up on a board (deprecated).
    #[deprecated(note = "Will be removed from API")]
    pub async fn disable_power_up(
        &self,
        params: &parameters::DisablePowerUp,
    ) -> Result<serde_json::Value, TrelloError> {
        let path = format!("/boards/{}/boardPlugins/{}", params.id, params.id_plugin);
        self.client
            .send_request(Method::DELETE, &path, None, None)
            .await
    }

    /// Disable a Power-Up on a board (deprecated, callback variant).
    #[deprecated(note = "Will be removed from API")]
    pub async fn disable_power_up_with_callback<F>(
        &self,
        params: &parameters::DisablePowerUp,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        #[allow(deprecated)]
        let result = self.disable_power_up(params).await;
        callback(result);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // getPowerUps (deprecated)
    // -----------------------------------------------------------------------

    /// List the Power-Ups on a board (deprecated).
    #[deprecated(note = "Will be removed from API")]
    pub async fn get_power_ups(
        &self,
        params: &parameters::GetPowerUps,
    ) -> Result<models::Plugin, TrelloError> {
        let path = format!("/boards/{}/plugins", params.id);
        let query = json!({
            "filter": params.filter,
        });
        self.client
            .send_request(Method::GET, &path, Some(&query), None)
            .await
    }

    /// List the Power-Ups on a board (deprecated, callback variant).
    #[deprecated(note = "Will be removed from API")]
    pub async fn get_power_ups_with_callback<F>(
        &self,
        params: &parameters::GetPowerUps,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::Plugin, TrelloError>) + Send,
    {
        #[allow(deprecated)]
        let result = self.get_power_ups(params).await;
        callback(result);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::TrelloConfig;

    #[test]
    fn boards_struct_holds_client_ref() {
        let config = TrelloConfig::new("key", "token");
        let client = BaseClient::new(config);
        let boards = Boards::new(&client);
        // Ensure the struct is constructable and the lifetime is valid.
        let _ = boards;
    }

    #[tokio::test]
    async fn callback_variant_invokes_callback() {
        let config = TrelloConfig::new("key", "token");
        let client = BaseClient::new(config);
        let boards = Boards::new(&client);

        // The request will fail (no real server), but the callback should be called
        // with an Err result. This validates the callback plumbing.
        let called = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let called_clone = called.clone();

        let params = parameters::GetBoard {
            id: "nonexistent".into(),
            actions: None,
            board_stars: None,
            cards: None,
            card: None,
            card_plugin_data: None,
            checklists: None,
            custom_fields: None,
            fields: None,
            labels: None,
            lists: None,
            members: None,
            memberships: None,
            plugin_data: None,
            organization: None,
            organization_plugin_data: None,
            my_prefs: None,
            tags: None,
        };

        // This will error because there is no real server, but the callback
        // pattern is exercised.
        let _ = boards
            .get_board_with_callback(&params, move |result| {
                called_clone.store(true, std::sync::atomic::Ordering::SeqCst);
                assert!(result.is_err(), "expected error from fake server");
            })
            .await;

        assert!(
            called.load(std::sync::atomic::Ordering::SeqCst),
            "callback should have been invoked"
        );
    }
}
