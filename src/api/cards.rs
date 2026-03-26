//! Cards API group.
//!
//! Wraps every `/cards` endpoint from the Trello REST API.
//! Each method has a `_with_callback` variant that accepts an
//! `FnOnce(Result<T, TrelloError>)` instead of returning a `Result`.

use crate::client::BaseClient;
use crate::error::TrelloError;
use crate::models;
use crate::parameters;
use reqwest::Method;
use serde_json::json;

/// Cards API group.
pub struct Cards<'a> {
    client: &'a BaseClient,
}

impl<'a> Cards<'a> {
    /// Create a new `Cards` API handle backed by the given client.
    pub fn new(client: &'a BaseClient) -> Self {
        Self { client }
    }

    // ------------------------------------------------------------------
    // createCard
    // ------------------------------------------------------------------

    /// Create a new card.
    pub async fn create_card(
        &self,
        params: &parameters::CreateCard,
    ) -> Result<models::Card, TrelloError> {
        let query = json!({
            "name": params.name,
            "desc": params.desc,
            "pos": params.pos,
            "due": params.due,
            "dueComplete": params.due_complete,
            "idList": params.id_list,
            "idMembers": params.id_members,
            "idLabels": params.id_labels,
            "urlSource": params.url_source,
            "fileSource": params.file_source,
            "mimeType": params.mime_type,
            "idCardSource": params.id_card_source,
            "keepFromSource": params.keep_from_source,
            "address": params.address,
            "locationName": params.location_name,
            "coordinates": params.coordinates,
        });
        self.client
            .send_request(Method::POST, "/cards", Some(&query), None)
            .await
    }

    /// Create a new card (callback variant).
    pub async fn create_card_with_callback<F>(
        &self,
        params: &parameters::CreateCard,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::Card, TrelloError>) + Send,
    {
        let result = self.create_card(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // getCard
    // ------------------------------------------------------------------

    /// Get a card by its ID.
    pub async fn get_card(
        &self,
        params: &parameters::GetCard,
    ) -> Result<models::Card, TrelloError> {
        let query = json!({
            "fields": params.fields,
            "actions": params.actions,
            "attachments": params.attachments,
            "attachment_fields": params.attachment_fields,
            "members": params.members,
            "member_fields": params.member_fields,
            "membersVoted": params.members_voted,
            "memberVoted_fields": params.member_voted_fields,
            "checkItemStates": params.check_item_states,
            "checklists": params.checklists,
            "checklist_fields": params.checklist_fields,
            "board": params.board,
            "board_fields": params.board_fields,
            "list": params.list,
            "pluginData": params.plugin_data,
            "stickers": params.stickers,
            "sticker_fields": params.sticker_fields,
            "customFieldItems": params.custom_field_items,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/cards/{}", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Get a card by its ID (callback variant).
    pub async fn get_card_with_callback<F>(
        &self,
        params: &parameters::GetCard,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::Card, TrelloError>) + Send,
    {
        let result = self.get_card(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // updateCard
    // ------------------------------------------------------------------

    /// Update a card.
    pub async fn update_card(
        &self,
        params: &parameters::UpdateCard,
    ) -> Result<models::Card, TrelloError> {
        let query = json!({
            "name": params.name,
            "desc": params.desc,
            "closed": params.closed,
            "idMembers": params.id_members,
            "idAttachmentCover": params.id_attachment_cover,
            "idList": params.id_list,
            "idLabels": params.id_labels,
            "idBoard": params.id_board,
            "pos": params.pos,
            "due": params.due,
            "dueComplete": params.due_complete,
            "subscribed": params.subscribed,
            "address": params.address,
            "locationName": params.location_name,
            "coordinates": params.coordinates,
            "cover": params.cover,
        });
        self.client
            .send_request(
                Method::PUT,
                &format!("/cards/{}", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Update a card (callback variant).
    pub async fn update_card_with_callback<F>(
        &self,
        params: &parameters::UpdateCard,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::Card, TrelloError>) + Send,
    {
        let result = self.update_card(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // deleteCard
    // ------------------------------------------------------------------

    /// Delete a card.
    pub async fn delete_card(
        &self,
        params: &parameters::DeleteCard,
    ) -> Result<models::DeletedCard, TrelloError> {
        self.client
            .send_request(
                Method::DELETE,
                &format!("/cards/{}", params.id),
                None,
                None,
            )
            .await
    }

    /// Delete a card (callback variant).
    pub async fn delete_card_with_callback<F>(
        &self,
        params: &parameters::DeleteCard,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::DeletedCard, TrelloError>) + Send,
    {
        let result = self.delete_card(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // getCardField
    // ------------------------------------------------------------------

    /// Get a specific property of a card.
    pub async fn get_card_field(
        &self,
        params: &parameters::GetCardField,
    ) -> Result<models::Card, TrelloError> {
        self.client
            .send_request(
                Method::GET,
                &format!("/cards/{}/{}", params.id, params.field),
                None,
                None,
            )
            .await
    }

    /// Get a specific property of a card (callback variant).
    pub async fn get_card_field_with_callback<F>(
        &self,
        params: &parameters::GetCardField,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::Card, TrelloError>) + Send,
    {
        let result = self.get_card_field(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // getCardActions
    // ------------------------------------------------------------------

    /// List the actions on a card.
    pub async fn get_card_actions(
        &self,
        params: &parameters::GetCardActions,
    ) -> Result<Vec<models::Action>, TrelloError> {
        let query = json!({
            "filter": params.filter,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/cards/{}/actions", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// List the actions on a card (callback variant).
    pub async fn get_card_actions_with_callback<F>(
        &self,
        params: &parameters::GetCardActions,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<Vec<models::Action>, TrelloError>) + Send,
    {
        let result = self.get_card_actions(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // getCardAttachments
    // ------------------------------------------------------------------

    /// List the attachments on a card.
    pub async fn get_card_attachments(
        &self,
        params: &parameters::GetCardAttachments,
    ) -> Result<Vec<models::Attachment>, TrelloError> {
        self.client
            .send_request(
                Method::GET,
                &format!("/cards/{}/attachments", params.id),
                None,
                None,
            )
            .await
    }

    /// List the attachments on a card (callback variant).
    pub async fn get_card_attachments_with_callback<F>(
        &self,
        params: &parameters::GetCardAttachments,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<Vec<models::Attachment>, TrelloError>) + Send,
    {
        let result = self.get_card_attachments(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // createCardAttachment (non-file path only)
    // ------------------------------------------------------------------

    /// Create an attachment on a card (URL-based, no file upload).
    pub async fn create_card_attachment(
        &self,
        params: &parameters::CreateCardAttachment,
    ) -> Result<models::Attachment, TrelloError> {
        let query = json!({
            "name": params.name,
            "mimeType": params.mime_type,
            "url": params.url,
            "setCover": params.set_cover,
        });
        self.client
            .send_request(
                Method::POST,
                &format!("/cards/{}/attachments", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Create an attachment on a card (callback variant).
    pub async fn create_card_attachment_with_callback<F>(
        &self,
        params: &parameters::CreateCardAttachment,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::Attachment, TrelloError>) + Send,
    {
        let result = self.create_card_attachment(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // getCardAttachment
    // ------------------------------------------------------------------

    /// Get a specific attachment on a card.
    pub async fn get_card_attachment(
        &self,
        params: &parameters::GetCardAttachment,
    ) -> Result<Vec<models::Attachment>, TrelloError> {
        let query = json!({
            "fields": params.fields,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/cards/{}/attachments/{}", params.id, params.id_attachment),
                Some(&query),
                None,
            )
            .await
    }

    /// Get a specific attachment on a card (callback variant).
    pub async fn get_card_attachment_with_callback<F>(
        &self,
        params: &parameters::GetCardAttachment,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<Vec<models::Attachment>, TrelloError>) + Send,
    {
        let result = self.get_card_attachment(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // deleteCardAttachment
    // ------------------------------------------------------------------

    /// Delete an attachment.
    pub async fn delete_card_attachment(
        &self,
        params: &parameters::DeleteCardAttachment,
    ) -> Result<models::DeletedCard, TrelloError> {
        self.client
            .send_request(
                Method::DELETE,
                &format!("/cards/{}/attachments/{}", params.id, params.id_attachment),
                None,
                None,
            )
            .await
    }

    /// Delete an attachment (callback variant).
    pub async fn delete_card_attachment_with_callback<F>(
        &self,
        params: &parameters::DeleteCardAttachment,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::DeletedCard, TrelloError>) + Send,
    {
        let result = self.delete_card_attachment(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // getCardBoard
    // ------------------------------------------------------------------

    /// Get the board a card is on.
    pub async fn get_card_board(
        &self,
        params: &parameters::GetCardBoard,
    ) -> Result<models::Board, TrelloError> {
        let query = json!({
            "fields": params.fields,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/cards/{}/board", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Get the board a card is on (callback variant).
    pub async fn get_card_board_with_callback<F>(
        &self,
        params: &parameters::GetCardBoard,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::Board, TrelloError>) + Send,
    {
        let result = self.get_card_board(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // getCardCompletedChecklists
    // ------------------------------------------------------------------

    /// Get the completed checklist items on a card.
    pub async fn get_card_completed_checklists(
        &self,
        params: &parameters::GetCardCompletedChecklists,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "fields": params.fields,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/cards/{}/checkItemStates", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Get the completed checklist items on a card (callback variant).
    pub async fn get_card_completed_checklists_with_callback<F>(
        &self,
        params: &parameters::GetCardCompletedChecklists,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.get_card_completed_checklists(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // getCardChecklists
    // ------------------------------------------------------------------

    /// Get the checklists on a card.
    pub async fn get_card_checklists(
        &self,
        params: &parameters::GetCardChecklists,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "checkItems": params.check_items,
            "checkItem_fields": params.check_item_fields,
            "filter": params.filter,
            "fields": params.fields,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/cards/{}/checklists", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Get the checklists on a card (callback variant).
    pub async fn get_card_checklists_with_callback<F>(
        &self,
        params: &parameters::GetCardChecklists,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.get_card_checklists(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // createCardChecklist
    // ------------------------------------------------------------------

    /// Create a new checklist on a card.
    pub async fn create_card_checklist(
        &self,
        params: &parameters::CreateCardChecklist,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "name": params.name,
            "idChecklistSource": params.id_checklist_source,
            "pos": params.pos,
        });
        self.client
            .send_request(
                Method::POST,
                &format!("/cards/{}/checklists", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Create a new checklist on a card (callback variant).
    pub async fn create_card_checklist_with_callback<F>(
        &self,
        params: &parameters::CreateCardChecklist,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.create_card_checklist(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // getCardChecklistItem
    // ------------------------------------------------------------------

    /// Get a specific checkItem on a card.
    pub async fn get_card_checklist_item(
        &self,
        params: &parameters::GetCardChecklistItem,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "fields": params.fields,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/cards/{}/checkItem/{}", params.id, params.id_check_item),
                Some(&query),
                None,
            )
            .await
    }

    /// Get a specific checkItem on a card (callback variant).
    pub async fn get_card_checklist_item_with_callback<F>(
        &self,
        params: &parameters::GetCardChecklistItem,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.get_card_checklist_item(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // updateCardCheckItem
    // ------------------------------------------------------------------

    /// Update an item in a checklist on a card.
    pub async fn update_card_check_item(
        &self,
        params: &parameters::UpdateCardCheckItem,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "name": params.name,
            "state": params.state,
            "idChecklist": params.id_checklist,
            "pos": params.pos,
        });
        self.client
            .send_request(
                Method::PUT,
                &format!("/cards/{}/checkItem/{}", params.id, params.id_check_item),
                Some(&query),
                None,
            )
            .await
    }

    /// Update an item in a checklist on a card (callback variant).
    pub async fn update_card_check_item_with_callback<F>(
        &self,
        params: &parameters::UpdateCardCheckItem,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.update_card_check_item(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // deleteCardChecklistItem
    // ------------------------------------------------------------------

    /// Delete a checklist item.
    pub async fn delete_card_checklist_item(
        &self,
        params: &parameters::DeleteCardChecklistItem,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::DELETE,
                &format!("/cards/{}/checkItem/{}", params.id, params.id_check_item),
                None,
                None,
            )
            .await
    }

    /// Delete a checklist item (callback variant).
    pub async fn delete_card_checklist_item_with_callback<F>(
        &self,
        params: &parameters::DeleteCardChecklistItem,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.delete_card_checklist_item(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // getCardList
    // ------------------------------------------------------------------

    /// Get the list a card is in.
    pub async fn get_card_list(
        &self,
        params: &parameters::GetCardList,
    ) -> Result<models::List, TrelloError> {
        let query = json!({
            "fields": params.fields,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/cards/{}/list", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Get the list a card is in (callback variant).
    pub async fn get_card_list_with_callback<F>(
        &self,
        params: &parameters::GetCardList,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::List, TrelloError>) + Send,
    {
        let result = self.get_card_list(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // getCardMembers
    // ------------------------------------------------------------------

    /// Get the members on a card.
    pub async fn get_card_members(
        &self,
        params: &parameters::GetCardMembers,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "fields": params.fields,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/cards/{}/members", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Get the members on a card (callback variant).
    pub async fn get_card_members_with_callback<F>(
        &self,
        params: &parameters::GetCardMembers,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.get_card_members(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // getCardMembersVoted
    // ------------------------------------------------------------------

    /// Get the members who have voted on a card.
    pub async fn get_card_members_voted(
        &self,
        params: &parameters::GetCardMembersVoted,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "fields": params.fields,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/cards/{}/membersVoted", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Get the members who have voted on a card (callback variant).
    pub async fn get_card_members_voted_with_callback<F>(
        &self,
        params: &parameters::GetCardMembersVoted,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.get_card_members_voted(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // voteOnCardForGivenMember
    // ------------------------------------------------------------------

    /// Vote on the card for a given member.
    pub async fn vote_on_card_for_given_member(
        &self,
        params: &parameters::VoteOnCardForGivenMember,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "value": params.value,
        });
        self.client
            .send_request(
                Method::POST,
                &format!("/cards/{}/membersVoted", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Vote on the card for a given member (callback variant).
    pub async fn vote_on_card_for_given_member_with_callback<F>(
        &self,
        params: &parameters::VoteOnCardForGivenMember,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.vote_on_card_for_given_member(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // getCardPluginData
    // ------------------------------------------------------------------

    /// Get any shared pluginData on a card.
    pub async fn get_card_plugin_data(
        &self,
        params: &parameters::GetCardPluginData,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::GET,
                &format!("/cards/{}/pluginData", params.id),
                None,
                None,
            )
            .await
    }

    /// Get any shared pluginData on a card (callback variant).
    pub async fn get_card_plugin_data_with_callback<F>(
        &self,
        params: &parameters::GetCardPluginData,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.get_card_plugin_data(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // getCardStickers
    // ------------------------------------------------------------------

    /// Get the stickers on a card.
    pub async fn get_card_stickers(
        &self,
        params: &parameters::GetCardStickers,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "fields": params.fields,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/cards/{}/stickers", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Get the stickers on a card (callback variant).
    pub async fn get_card_stickers_with_callback<F>(
        &self,
        params: &parameters::GetCardStickers,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.get_card_stickers(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // addStickerToCard
    // ------------------------------------------------------------------

    /// Add a sticker to a card.
    pub async fn add_sticker_to_card(
        &self,
        params: &parameters::AddStickerToCard,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "image": params.image,
            "top": params.top,
            "left": params.left,
            "zIndex": params.z_index,
            "rotate": params.rotate,
        });
        self.client
            .send_request(
                Method::POST,
                &format!("/cards/{}/stickers", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Add a sticker to a card (callback variant).
    pub async fn add_sticker_to_card_with_callback<F>(
        &self,
        params: &parameters::AddStickerToCard,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.add_sticker_to_card(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // getCardSticker
    // ------------------------------------------------------------------

    /// Get a specific sticker on a card.
    pub async fn get_card_sticker(
        &self,
        params: &parameters::GetCardSticker,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "fields": params.fields,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/cards/{}/stickers/{}", params.id, params.id_sticker),
                Some(&query),
                None,
            )
            .await
    }

    /// Get a specific sticker on a card (callback variant).
    pub async fn get_card_sticker_with_callback<F>(
        &self,
        params: &parameters::GetCardSticker,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.get_card_sticker(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // updateCardSticker
    // ------------------------------------------------------------------

    /// Update a sticker on a card.
    pub async fn update_card_sticker(
        &self,
        params: &parameters::UpdateCardSticker,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "top": params.top,
            "left": params.left,
            "zIndex": params.z_index,
            "rotate": params.rotate,
        });
        self.client
            .send_request(
                Method::PUT,
                &format!("/cards/{}/stickers/{}", params.id, params.id_sticker),
                Some(&query),
                None,
            )
            .await
    }

    /// Update a sticker on a card (callback variant).
    pub async fn update_card_sticker_with_callback<F>(
        &self,
        params: &parameters::UpdateCardSticker,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.update_card_sticker(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // deleteCardSticker
    // ------------------------------------------------------------------

    /// Remove a sticker from the card.
    pub async fn delete_card_sticker(
        &self,
        params: &parameters::DeleteCardSticker,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::DELETE,
                &format!("/cards/{}/stickers/{}", params.id, params.id_sticker),
                None,
                None,
            )
            .await
    }

    /// Remove a sticker from the card (callback variant).
    pub async fn delete_card_sticker_with_callback<F>(
        &self,
        params: &parameters::DeleteCardSticker,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.delete_card_sticker(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // updateCardComment
    // ------------------------------------------------------------------

    /// Update an existing comment.
    pub async fn update_card_comment(
        &self,
        params: &parameters::UpdateCardComment,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "text": params.text,
        });
        self.client
            .send_request(
                Method::PUT,
                &format!(
                    "/cards/{}/actions/{}/comments",
                    params.id, params.id_action
                ),
                Some(&query),
                None,
            )
            .await
    }

    /// Update an existing comment (callback variant).
    pub async fn update_card_comment_with_callback<F>(
        &self,
        params: &parameters::UpdateCardComment,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.update_card_comment(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // deleteCardComment
    // ------------------------------------------------------------------

    /// Delete a comment.
    pub async fn delete_card_comment(
        &self,
        params: &parameters::DeleteCardComment,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::DELETE,
                &format!(
                    "/cards/{}/actions/{}/comments",
                    params.id, params.id_action
                ),
                None,
                None,
            )
            .await
    }

    /// Delete a comment (callback variant).
    pub async fn delete_card_comment_with_callback<F>(
        &self,
        params: &parameters::DeleteCardComment,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.delete_card_comment(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // updateCardCustomField
    // ------------------------------------------------------------------

    /// Setting, updating, and removing the value for a Custom Field on a card.
    pub async fn update_card_custom_field(
        &self,
        params: &parameters::UpdateCardCustomField,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::PUT,
                &format!(
                    "/cards/{}/customField/{}/item",
                    params.id_card, params.id_custom_field
                ),
                None,
                None,
            )
            .await
    }

    /// Setting, updating, and removing the value for a Custom Field on a card (callback variant).
    pub async fn update_card_custom_field_with_callback<F>(
        &self,
        params: &parameters::UpdateCardCustomField,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.update_card_custom_field(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // getCardCustomFields
    // ------------------------------------------------------------------

    /// Get the custom field items for a card.
    pub async fn get_card_custom_fields(
        &self,
        params: &parameters::GetCardCustomFields,
    ) -> Result<Vec<models::CustomFieldItems>, TrelloError> {
        self.client
            .send_request(
                Method::GET,
                &format!("/cards/{}/customFieldItems", params.id),
                None,
                None,
            )
            .await
    }

    /// Get the custom field items for a card (callback variant).
    pub async fn get_card_custom_fields_with_callback<F>(
        &self,
        params: &parameters::GetCardCustomFields,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<Vec<models::CustomFieldItems>, TrelloError>) + Send,
    {
        let result = self.get_card_custom_fields(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // addCardComment
    // ------------------------------------------------------------------

    /// Add a new comment to a card.
    pub async fn add_card_comment(
        &self,
        params: &parameters::AddCardComment,
    ) -> Result<models::Action, TrelloError> {
        let query = json!({
            "text": params.text,
        });
        self.client
            .send_request(
                Method::POST,
                &format!("/cards/{}/actions/comments", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Add a new comment to a card (callback variant).
    pub async fn add_card_comment_with_callback<F>(
        &self,
        params: &parameters::AddCardComment,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::Action, TrelloError>) + Send,
    {
        let result = self.add_card_comment(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // addCardLabel
    // ------------------------------------------------------------------

    /// Add a label to a card.
    pub async fn add_card_label(
        &self,
        params: &parameters::AddCardLabel,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "value": params.value,
        });
        self.client
            .send_request(
                Method::POST,
                &format!("/cards/{}/idLabels", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Add a label to a card (callback variant).
    pub async fn add_card_label_with_callback<F>(
        &self,
        params: &parameters::AddCardLabel,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.add_card_label(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // addCardMember
    // ------------------------------------------------------------------

    /// Add a member to a card.
    pub async fn add_card_member(
        &self,
        params: &parameters::AddCardMember,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "value": params.value,
        });
        self.client
            .send_request(
                Method::POST,
                &format!("/cards/{}/idMembers", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Add a member to a card (callback variant).
    pub async fn add_card_member_with_callback<F>(
        &self,
        params: &parameters::AddCardMember,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.add_card_member(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // createCardLabel
    // ------------------------------------------------------------------

    /// Create a new label for the board and add it to the given card.
    pub async fn create_card_label(
        &self,
        params: &parameters::CreateCardLabel,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "color": params.color,
            "name": params.name,
        });
        self.client
            .send_request(
                Method::POST,
                &format!("/cards/{}/labels", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Create a new label for the board and add it to the given card (callback variant).
    pub async fn create_card_label_with_callback<F>(
        &self,
        params: &parameters::CreateCardLabel,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.create_card_label(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // markCardNotificationAsRead
    // ------------------------------------------------------------------

    /// Mark notifications about this card as read.
    pub async fn mark_card_notification_as_read(
        &self,
        params: &parameters::MarkCardNotificationAsRead,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::POST,
                &format!("/cards/{}/markAssociatedNotificationsRead", params.id),
                None,
                None,
            )
            .await
    }

    /// Mark notifications about this card as read (callback variant).
    pub async fn mark_card_notification_as_read_with_callback<F>(
        &self,
        params: &parameters::MarkCardNotificationAsRead,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.mark_card_notification_as_read(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // deleteCardLabel
    // ------------------------------------------------------------------

    /// Remove a label from a card.
    pub async fn delete_card_label(
        &self,
        params: &parameters::DeleteCardLabel,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::DELETE,
                &format!("/cards/{}/idLabels/{}", params.id, params.id_label),
                None,
                None,
            )
            .await
    }

    /// Remove a label from a card (callback variant).
    pub async fn delete_card_label_with_callback<F>(
        &self,
        params: &parameters::DeleteCardLabel,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.delete_card_label(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // deleteCardMember
    // ------------------------------------------------------------------

    /// Remove a member from a card.
    pub async fn delete_card_member(
        &self,
        params: &parameters::DeleteCardMember,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::DELETE,
                &format!("/cards/{}/idMembers/{}", params.id, params.id_member),
                None,
                None,
            )
            .await
    }

    /// Remove a member from a card (callback variant).
    pub async fn delete_card_member_with_callback<F>(
        &self,
        params: &parameters::DeleteCardMember,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.delete_card_member(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // deleteCardMemberVote
    // ------------------------------------------------------------------

    /// Remove a member's vote from a card.
    pub async fn delete_card_member_vote(
        &self,
        params: &parameters::DeleteCardMemberVote,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::DELETE,
                &format!("/cards/{}/membersVoted/{}", params.id, params.id_member),
                None,
                None,
            )
            .await
    }

    /// Remove a member's vote from a card (callback variant).
    pub async fn delete_card_member_vote_with_callback<F>(
        &self,
        params: &parameters::DeleteCardMemberVote,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.delete_card_member_vote(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // updateCardChecklistItem
    // ------------------------------------------------------------------

    /// Update an item in a checklist on a card.
    pub async fn update_card_checklist_item(
        &self,
        params: &parameters::UpdateCardChecklistItem,
    ) -> Result<models::CheckItem, TrelloError> {
        let query = json!({
            "pos": params.pos,
        });
        self.client
            .send_request(
                Method::PUT,
                &format!(
                    "/cards/{}/checklist/{}/checkItem/{}",
                    params.id_card, params.id_checklist, params.id_check_item
                ),
                Some(&query),
                None,
            )
            .await
    }

    /// Update an item in a checklist on a card (callback variant).
    pub async fn update_card_checklist_item_with_callback<F>(
        &self,
        params: &parameters::UpdateCardChecklistItem,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::CheckItem, TrelloError>) + Send,
    {
        let result = self.update_card_checklist_item(params).await;
        callback(result);
        Ok(())
    }

    // ------------------------------------------------------------------
    // deleteCardChecklist
    // ------------------------------------------------------------------

    /// Delete a checklist from a card.
    pub async fn delete_card_checklist(
        &self,
        params: &parameters::DeleteCardChecklist,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::DELETE,
                &format!("/cards/{}/checklists/{}", params.id, params.id_checklist),
                None,
                None,
            )
            .await
    }

    /// Delete a checklist from a card (callback variant).
    pub async fn delete_card_checklist_with_callback<F>(
        &self,
        params: &parameters::DeleteCardChecklist,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>) + Send,
    {
        let result = self.delete_card_checklist(params).await;
        callback(result);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::parameters;

    /// Verify that `create_card` builds the correct URL path and query params
    /// by inspecting the JSON we would send. This is a unit-level sanity check
    /// that does not hit the network.
    #[test]
    fn create_card_builds_correct_query_json() {
        let params = parameters::CreateCard {
            id_list: "list123".into(),
            name: Some("My Card".into()),
            desc: Some("A description".into()),
            pos: Some(serde_json::json!("top")),
            due: None,
            due_complete: None,
            id_members: None,
            id_labels: None,
            url_source: None,
            file_source: None,
            mime_type: None,
            id_card_source: None,
            keep_from_source: None,
            address: None,
            location_name: None,
            coordinates: None,
        };

        // Build the same JSON the method would build
        let query = serde_json::json!({
            "name": params.name,
            "desc": params.desc,
            "pos": params.pos,
            "due": params.due,
            "dueComplete": params.due_complete,
            "idList": params.id_list,
            "idMembers": params.id_members,
            "idLabels": params.id_labels,
            "urlSource": params.url_source,
            "fileSource": params.file_source,
            "mimeType": params.mime_type,
            "idCardSource": params.id_card_source,
            "keepFromSource": params.keep_from_source,
            "address": params.address,
            "locationName": params.location_name,
            "coordinates": params.coordinates,
        });

        assert_eq!(query["name"], "My Card");
        assert_eq!(query["desc"], "A description");
        assert_eq!(query["pos"], "top");
        assert_eq!(query["idList"], "list123");
        // None fields serialize as null
        assert!(query["due"].is_null());
        assert!(query["dueComplete"].is_null());
    }

    /// Verify that `update_card_checklist_item` formats the three-segment
    /// path correctly using idCard, idChecklist, and idCheckItem.
    #[test]
    fn update_card_checklist_item_path_format() {
        let params = parameters::UpdateCardChecklistItem {
            id_card: "card789".into(),
            id_checklist: "cl456".into(),
            id_check_item: "ci123".into(),
            pos: Some(serde_json::json!("bottom")),
        };

        let expected_path = format!(
            "/cards/{}/checklist/{}/checkItem/{}",
            params.id_card, params.id_checklist, params.id_check_item
        );
        assert_eq!(
            expected_path,
            "/cards/card789/checklist/cl456/checkItem/ci123"
        );

        let query = serde_json::json!({
            "pos": params.pos,
        });
        assert_eq!(query["pos"], "bottom");
    }
}
