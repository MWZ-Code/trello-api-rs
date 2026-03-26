//! Parameters for Cards API endpoints.

use serde::{Deserialize, Serialize};

/// Create a new card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCard {
    /// The ID of the list the card should be created in.
    pub id_list: String,
    /// The name for the card.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The description for the card.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub desc: Option<String>,
    /// The position of the new card. `top`, `bottom`, or a positive float.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pos: Option<serde_json::Value>,
    /// A due date for the card.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due_complete: Option<bool>,
    /// Comma-separated list of member IDs to add to the card.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_members: Option<serde_json::Value>,
    /// Comma-separated list of label IDs to add to the card.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_labels: Option<serde_json::Value>,
    /// A URL starting with `http://` or `https://`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url_source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_source: Option<String>,
    /// The mimeType of the attachment. Max length 256.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    /// The ID of a card to copy into the new card.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_card_source: Option<String>,
    /// If using `idCardSource`, which properties to copy over. `all` or comma-separated list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keep_from_source: Option<serde_json::Value>,
    /// For use with/by the Map View.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// For use with/by the Map View.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location_name: Option<String>,
    /// For use with/by the Map View. Should take the form latitude,longitude.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coordinates: Option<String>,
}

/// Get a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetCard {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// `all` or a comma-separated list of fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
    /// See the Actions Nested Resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actions: Option<String>,
    /// `true`, `false`, or `cover`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachments: Option<String>,
    /// `all` or a comma-separated list of attachment fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachment_fields: Option<String>,
    /// Whether to return member objects for members on the card.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub members: Option<bool>,
    /// `all` or a comma-separated list of member fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_fields: Option<String>,
    /// Whether to return member objects for members who voted on the card.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub members_voted: Option<bool>,
    /// `all` or a comma-separated list of member fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_voted_fields: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_item_states: Option<bool>,
    /// Whether to return the checklists on the card. `all` or `none`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checklists: Option<String>,
    /// `all` or a comma-separated list of `idBoard,idCard,name,pos`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checklist_fields: Option<String>,
    /// Whether to return the board object the card is on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub board: Option<bool>,
    /// `all` or a comma-separated list of board fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub board_fields: Option<String>,
    /// See the Lists Nested Resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list: Option<bool>,
    /// Whether to include pluginData on the card with the response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plugin_data: Option<bool>,
    /// Whether to include sticker models with the response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stickers: Option<bool>,
    /// `all` or a comma-separated list of sticker fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sticker_fields: Option<String>,
    /// Whether to include the customFieldItems.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_field_items: Option<bool>,
}

/// Update a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCard {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// The new name for the card.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The new description for the card.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub desc: Option<String>,
    /// Whether the card should be archived (closed: true).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub closed: Option<bool>,
    /// Comma-separated list of member IDs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_members: Option<serde_json::Value>,
    /// The ID of the image attachment the card should use as its cover, or null for none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_attachment_cover: Option<String>,
    /// The ID of the list the card should be in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_list: Option<String>,
    /// Comma-separated list of label IDs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_labels: Option<serde_json::Value>,
    /// The ID of the board the card should be on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_board: Option<String>,
    /// The position of the card in its list. `top`, `bottom`, or a positive float.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pos: Option<serde_json::Value>,
    /// When the card is due, or `null`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due: Option<String>,
    /// Whether the due date should be marked complete.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due_complete: Option<bool>,
    /// Whether the member should be subscribed to the card.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscribed: Option<bool>,
    /// For use with/by the Map Power-Up.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// For use with/by the Map Power-Up.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location_name: Option<String>,
    /// For use with/by the Map Power-Up. Should be latitude,longitude.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coordinates: Option<String>,
    /// Updates the card's cover.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover: Option<UpdateCardCover>,
}

/// Nested cover object for UpdateCard.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCardCover {
    /// Cover value object.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<UpdateCardCoverValue>,
}

/// Cover value details.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCardCoverValue {
    /// One of: `pink, yellow, lime, blue, black, orange, red, purple, sky, green`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Determines whether the text on the cover should be dark or light.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brightness: Option<String>,
    /// Used if making an image the cover. Only Unsplash URLs work.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Delete a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteCard {
    /// Path parameter — not sent as query param.
    pub id: String,
}

/// Get a specific field of a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetCardField {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// Path parameter — not sent as query param. The desired field.
    pub field: String,
}

/// Get actions on a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetCardActions {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// A comma-separated list of action types.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
}

/// Get attachments on a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetCardAttachments {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// `all` or a comma-separated list of attachment fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<serde_json::Value>,
    /// Use `cover` to restrict to just the cover attachment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
}

/// Get a specific attachment on a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetCardAttachment {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// Path parameter — not sent as query param. The ID of the Attachment.
    pub id_attachment: String,
    /// The Attachment fields to be included in the response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<serde_json::Value>,
}

/// Create an attachment on a card.
///
/// Note: The `file` field from the TS source is omitted; file uploads are
/// handled via multipart form data at the client level.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCardAttachment {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// The name of the attachment. Max length 256.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The mimeType of the attachment. Max length 256.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    /// A URL to attach. Must start with `http://` or `https://`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Determines whether to use the new attachment as a cover for the Card.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub set_cover: Option<bool>,
}

/// Delete an attachment on a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteCardAttachment {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// Path parameter — not sent as query param. The ID of the Attachment.
    pub id_attachment: String,
}

/// Get the board for a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetCardBoard {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// `all` or a comma-separated list of board fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
}

/// Get a specific checklist item on a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetCardChecklistItem {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// Path parameter — not sent as query param. The ID of the checkitem.
    pub id_check_item: String,
    /// `all` or a comma-separated list of `name,nameData,pos,state,type`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
}

/// Get the checklists on a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetCardChecklists {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// `all` or `none`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_items: Option<String>,
    /// `all` or a comma-separated list of: `name,nameData,pos,state,type`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_item_fields: Option<String>,
    /// `all` or `none`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
    /// `all` or a comma-separated list of: `idBoard,idCard,name,pos`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
}

/// Get the completed checklists on a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetCardCompletedChecklists {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// `all` or a comma-separated list of: `idCheckItem`, `state`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
}

/// Create a checklist on a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCardChecklist {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// The name of the checklist.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The ID of a source checklist to copy into the new one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_checklist_source: Option<String>,
    /// The position of the checklist on the card. One of: `top`, `bottom`, or a positive number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pos: Option<String>,
}

/// Delete a checklist from a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteCardChecklist {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// Path parameter — not sent as query param. The ID of the checklist to delete.
    pub id_checklist: String,
}

/// Delete a checklist item from a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteCardChecklistItem {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// Path parameter — not sent as query param. The ID of the checkitem.
    pub id_check_item: String,
}

/// Update a check item on a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCardCheckItem {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// Path parameter — not sent as query param. The ID of the checkitem.
    pub id_check_item: String,
    /// The new name for the checklist item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// One of: `complete`, `incomplete`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// The ID of the checklist this item is in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_checklist: Option<String>,
    /// `top`, `bottom`, or a positive float.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pos: Option<serde_json::Value>,
}

/// Update a checklist item on a card (by checklist).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCardChecklistItem {
    /// Path parameter — not sent as query param. The ID of the Card.
    pub id_card: String,
    /// Path parameter — not sent as query param. The ID of the checklist item to update.
    pub id_check_item: String,
    /// Path parameter — not sent as query param. The ID of the checklist.
    pub id_checklist: String,
    /// `top`, `bottom`, or a positive float.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pos: Option<serde_json::Value>,
}

/// Add a comment to a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddCardComment {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// The comment text.
    pub text: String,
}

/// Delete a comment from a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteCardComment {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// Path parameter — not sent as query param. The ID of the comment action.
    pub id_action: String,
}

/// Update a comment on a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCardComment {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// Path parameter — not sent as query param. The ID of the comment action to update.
    pub id_action: String,
    /// The new text for the comment.
    pub text: String,
}

/// Get the custom field items on a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetCardCustomFieldItems {
    /// Path parameter — not sent as query param.
    pub id: String,
}

/// Alias matching the TrelloJS export name.
pub type GetCardCustomFields = GetCardCustomFieldItems;

/// Update a custom field item on a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCardCustomField {
    /// Path parameter — not sent as query param. ID of the card.
    pub id_card: String,
    /// Path parameter — not sent as query param. ID of the Custom Field on the card.
    pub id_custom_field: String,
}

/// Add a label to a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddCardLabel {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// The ID of the label to add.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

/// Remove a label from a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteCardLabel {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// Path parameter — not sent as query param. The ID of the label to remove.
    pub id_label: String,
}

/// Create a new label on a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCardLabel {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// A valid label color or `null`.
    pub color: String,
    /// A name for the label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Add a member to a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddCardMember {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// The ID of the Member to add to the card.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

/// Remove a member from a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteCardMember {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// Path parameter — not sent as query param. The ID of the member to remove.
    pub id_member: String,
}

/// Get members on a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetCardMembers {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// `all` or a comma-separated list of member fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
}

/// Get members who voted on a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetCardMembersVoted {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// `all` or a comma-separated list of member fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
}

/// Vote on a card for a given member.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddCardMemberVote {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// The ID of the member to vote 'yes' on the card.
    pub value: String,
}

/// Remove a member's vote from a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteCardMemberVote {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// Path parameter — not sent as query param. The ID of the member whose vote to remove.
    pub id_member: String,
}

/// Get plugin data on a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetCardPluginData {
    /// Path parameter — not sent as query param.
    pub id: String,
}

/// Get stickers on a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetCardStickers {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// `all` or a comma-separated list of sticker fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
}

/// Add a sticker to a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddStickerToCard {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// For custom stickers, the id of the sticker. For default stickers, the string identifier.
    pub image: String,
    /// The top position of the sticker, from -60 to 100.
    pub top: i64,
    /// The left position of the sticker, from -60 to 100.
    pub left: i64,
    /// The z-index of the sticker.
    pub z_index: i64,
    /// The rotation of the sticker.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rotate: Option<i64>,
}

/// Get a specific sticker on a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetCardSticker {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// Path parameter — not sent as query param. The ID of the sticker.
    pub id_sticker: String,
    /// `all` or a comma-separated list of sticker fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
}

/// Update a sticker on a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCardSticker {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// Path parameter — not sent as query param. The ID of the sticker.
    pub id_sticker: String,
    /// The top position of the sticker, from -60 to 100.
    pub top: i64,
    /// The left position of the sticker, from -60 to 100.
    pub left: i64,
    /// The z-index of the sticker.
    pub z_index: i64,
    /// The rotation of the sticker.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rotate: Option<i64>,
}

/// Delete a sticker from a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteCardSticker {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// Path parameter — not sent as query param. The ID of the sticker.
    pub id_sticker: String,
}

/// Vote on a card for a given member.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VoteOnCardForGivenMember {
    /// Path parameter — not sent as query param. The ID of the Card.
    pub id: String,
    /// The ID of the member to vote 'yes' on the card.
    pub value: String,
}

/// Get the list for a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetCardList {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// `all` or a comma-separated list of list fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn create_card_with_mixed_type_pos() {
        // pos as string "top"
        let card = CreateCard {
            id_list: "list123".into(),
            name: Some("Test Card".into()),
            desc: None,
            pos: Some(json!("top")),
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
        let json_val = serde_json::to_value(&card).unwrap();
        assert_eq!(json_val["pos"], "top");
        assert_eq!(json_val["idList"], "list123");

        // pos as number
        let card2 = CreateCard {
            pos: Some(json!(42.5)),
            ..card.clone()
        };
        let json_val2 = serde_json::to_value(&card2).unwrap();
        assert_eq!(json_val2["pos"], 42.5);
    }

    #[test]
    fn create_card_attachment_serializes_without_file_field() {
        let attachment = CreateCardAttachment {
            id: "card123".into(),
            name: Some("readme.txt".into()),
            mime_type: Some("text/plain".into()),
            url: Some("https://example.com/file.txt".into()),
            set_cover: Some(true),
        };
        let json_val = serde_json::to_value(&attachment).unwrap();
        let obj = json_val.as_object().unwrap();

        // file field must not be present
        assert!(!obj.contains_key("file"));
        assert_eq!(json_val["name"], "readme.txt");
        assert_eq!(json_val["mimeType"], "text/plain");
        assert_eq!(json_val["setCover"], true);
    }

    #[test]
    fn update_card_all_optional_fields_none() {
        let card = UpdateCard {
            id: "card456".into(),
            name: None,
            desc: None,
            closed: None,
            id_members: None,
            id_attachment_cover: None,
            id_list: None,
            id_labels: None,
            id_board: None,
            pos: None,
            due: None,
            due_complete: None,
            subscribed: None,
            address: None,
            location_name: None,
            coordinates: None,
            cover: None,
        };
        let json_val = serde_json::to_value(&card).unwrap();
        let obj = json_val.as_object().unwrap();
        // Only the required `id` field should be present
        assert_eq!(obj.len(), 1);
        assert_eq!(json_val["id"], "card456");
    }

    #[test]
    fn camel_case_renaming_works() {
        let params = GetCard {
            id: "c1".into(),
            fields: None,
            actions: None,
            attachments: None,
            attachment_fields: Some("name,url".into()),
            members: None,
            member_fields: Some("fullName".into()),
            members_voted: None,
            member_voted_fields: None,
            check_item_states: Some(true),
            checklists: None,
            checklist_fields: None,
            board: None,
            board_fields: None,
            list: None,
            plugin_data: None,
            stickers: None,
            sticker_fields: None,
            custom_field_items: Some(true),
        };
        let json_val = serde_json::to_value(&params).unwrap();
        // Verify snake_case fields are serialized as camelCase
        assert_eq!(json_val["attachmentFields"], "name,url");
        assert_eq!(json_val["memberFields"], "fullName");
        assert_eq!(json_val["checkItemStates"], true);
        assert_eq!(json_val["customFieldItems"], true);
        // snake_case keys should NOT exist
        assert!(json_val.get("attachment_fields").is_none());
        assert!(json_val.get("member_fields").is_none());
        assert!(json_val.get("check_item_states").is_none());
        assert!(json_val.get("custom_field_items").is_none());
    }
}
