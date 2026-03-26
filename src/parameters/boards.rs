//! Parameters for Board API endpoints.

use serde::{Deserialize, Serialize};

/// Nested prefs object for CreateBoard.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateBoardPrefs {
    /// One of: `org`, `private`, `public`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permission_level: Option<String>,
    /// One of: `disabled`, `members`, `observers`, `org`, `public`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voting: Option<String>,
    /// One of: `disabled`, `members`, `observers`, `org`, `public`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comments: Option<String>,
    /// One of: `admins`, `members`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invitations: Option<String>,
    /// Whether users can join the board themselves.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub self_join: Option<bool>,
    /// Whether card covers are enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_covers: Option<bool>,
    /// Background color or custom background ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
    /// One of: `pirate`, `regular`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_aging: Option<String>,
}

/// Create a new board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateBoard {
    /// The new name for the board. 1 to 16384 characters long.
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_labels: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_lists: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub desc: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_organization: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_board_source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keep_from_source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power_ups: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefs: Option<CreateBoardPrefs>,
    /// @deprecated Use `prefs.permissionLevel` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefs_permission_level: Option<String>,
    /// @deprecated Use `prefs.voting` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefs_voting: Option<String>,
    /// @deprecated Use `prefs.comments` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefs_comments: Option<String>,
    /// @deprecated Use `prefs.invitations` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefs_invitations: Option<String>,
    /// @deprecated Use `prefs.selfJoin` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefs_self_join: Option<bool>,
    /// @deprecated Use `prefs.cardCovers` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefs_card_covers: Option<bool>,
    /// @deprecated Use `prefs.background` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefs_background: Option<String>,
    /// @deprecated Use `prefs.cardAging` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefs_card_aging: Option<String>,
}

/// Nested card object for GetBoard.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetBoardCard {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plugin_data: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub members: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stickers: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachments: Option<bool>,
}

/// Get a board by ID.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetBoard {
    /// Path parameter — not sent as query param.
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actions: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub board_stars: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cards: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card: Option<GetBoardCard>,
    /// @deprecated Use `card.pluginData` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_plugin_data: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checklists: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_fields: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lists: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub members: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memberships: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plugin_data: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_plugin_data: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub my_prefs: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<bool>,
}

/// Nested prefs object for UpdateBoard.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateBoardPrefs {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permission_level: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub self_join: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_covers: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hide_votes: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invitations: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voting: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comments: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_aging: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calendar_feed_enabled: Option<bool>,
}

/// Nested label names for UpdateBoard.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateBoardLabelNames {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub green: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub yellow: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub orange: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub red: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purple: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blue: Option<String>,
}

/// Update a board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateBoard {
    /// Path parameter — not sent as query param.
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub desc: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub closed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscribed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_organization: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefs: Option<UpdateBoardPrefs>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label_names: Option<UpdateBoardLabelNames>,
    /// @deprecated Use `prefs.permissionLevel` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permission_level: Option<String>,
    /// @deprecated Use `prefs.selfJoin` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub self_join: Option<bool>,
    /// @deprecated Use `prefs.cardCovers` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_covers: Option<bool>,
    /// @deprecated Use `prefs.hideVotes` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hide_votes: Option<bool>,
    /// @deprecated Use `prefs.invitations` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invitations: Option<String>,
    /// @deprecated Use `prefs.voting` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voting: Option<String>,
    /// @deprecated Use `prefs.comments` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comments: Option<String>,
    /// @deprecated Use `prefs.background` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
    /// @deprecated Use `prefs.cardAging` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_aging: Option<String>,
    /// @deprecated Use `prefs.calendarFeedEnabled` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calendar_feed_enabled: Option<bool>,
    /// @deprecated Use `labelNames.green` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub green: Option<String>,
    /// @deprecated Use `labelNames.yellow` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub yellow: Option<String>,
    /// @deprecated Use `labelNames.orange` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub orange: Option<String>,
    /// @deprecated Use `labelNames.red` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub red: Option<String>,
    /// @deprecated Use `labelNames.purple` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purple: Option<String>,
    /// @deprecated Use `labelNames.blue` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blue: Option<String>,
}

/// Delete a board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteBoard {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// Optional empty body.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<serde_json::Value>,
}

/// Get a specific field of a board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetBoardField {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// The field to retrieve.
    pub field: String,
}

/// Get actions for a board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetBoardActions {
    /// Path parameter — not sent as query param.
    pub board_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
}

/// Get a specific card on a board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetBoardCardById {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// Path parameter — the card ID.
    pub id_card: String,
}

/// Get all cards on a board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetBoardCards {
    /// Path parameter — not sent as query param.
    pub id: String,
}

/// Get filtered cards on a board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetBoardCardsFilter {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// One of: `all`, `closed`, `none`, `open`, `visible`.
    pub filter: String,
}

/// Get checklists on a board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetBoardChecklists {
    /// Path parameter — not sent as query param.
    pub id: String,
}

/// Create a checklist on a board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateBoardChecklist {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// The name of the checklist. 1 to 16384 characters long.
    pub name: String,
}

/// Get custom fields on a board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetBoardCustomFields {
    /// Path parameter — not sent as query param.
    pub id: String,
}

/// Get labels on a board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetBoardLabels {
    /// Path parameter — not sent as query param.
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

/// Create a label on a board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateBoardLabel {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// The name of the label. 1 to 16384 characters long.
    pub name: String,
    /// The color of the label or `null`.
    pub color: String,
}

/// Get lists on a board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetBoardLists {
    /// Path parameter — not sent as query param.
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cards: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_fields: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
}

/// Create a list on a board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateBoardList {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// The name of the list. 1 to 16384 characters long.
    pub name: String,
    /// Position: `top`, `bottom`, or a positive number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pos: Option<String>,
}

/// Get filtered lists on a board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetBoardListsFilter {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// One of: `all`, `closed`, `none`, `open`.
    pub filter: String,
}

/// Get members of a board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetBoardMembers {
    /// Path parameter — not sent as query param.
    pub id: String,
}

/// Get memberships of a board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetBoardMemberships {
    /// Path parameter — not sent as query param.
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub org_member_type: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_fields: Option<Vec<String>>,
}

/// Get stars on a board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetBoardStars {
    /// Path parameter — not sent as query param.
    pub board_id: String,
    /// One of: `mine`, `none`.
    pub filter: String,
}

/// Invite a member to a board via email.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InviteMember {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// The email address of the user to invite.
    pub email: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_name: Option<String>,
}

/// Add an existing member to a board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddMemberToBoard {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// Path parameter — the member ID.
    pub id_member: String,
    /// One of: `admin`, `normal`, `observer`.
    pub r#type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_billable_guest: Option<bool>,
}

/// Remove a member from a board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoveMemberFromBoard {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// Path parameter — the member ID.
    pub id_member: String,
}

/// Update a member's role on a board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateMemberOnBoard {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// Path parameter — the membership ID.
    pub id_membership: String,
    /// One of: `admin`, `normal`, `observer`.
    pub r#type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_fields: Option<String>,
}

/// Update email position on a board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateEmailPosition {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// One of: `bottom`, `top`.
    pub value: String,
}

/// Change the email list for a board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangeEmailList {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// The ID of an email list.
    pub value: String,
}

/// Update the show list guide setting.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateShowListGuide {
    /// Path parameter — not sent as query param.
    pub id: String,
    pub value: bool,
}

/// Update the show sidebar setting.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateShowSidebar {
    /// Path parameter — not sent as query param.
    pub id: String,
    pub value: bool,
}

/// Update the show sidebar activity setting.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateShowSidebarActivity {
    /// Path parameter — not sent as query param.
    pub id: String,
    pub value: bool,
}

/// Update the show sidebar board actions setting.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateShowSidebarBoardActions {
    /// Path parameter — not sent as query param.
    pub id: String,
    pub value: bool,
}

/// Update the show sidebar members setting.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateShowSidebarMembers {
    /// Path parameter — not sent as query param.
    pub id: String,
    pub value: bool,
}

/// Create a calendar key for a board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCalendarKey {
    /// Path parameter — not sent as query param.
    pub id: String,
}

/// Create an email key for a board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateEmailKey {
    /// Path parameter — not sent as query param.
    pub id: String,
}

/// Create/add a tag to a board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateIdTags {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// The ID of the tag.
    pub value: String,
}

/// Mark a board as viewed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarkAsViewed {
    /// Path parameter — not sent as query param.
    pub id: String,
}

/// Create/enable a power-up on a board (legacy).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatePowerUp {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// One of: `calendar`, `cardAging`, `recap`, `voting`.
    pub value: String,
}

/// Delete/disable a power-up from a board (legacy).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeletePowerUp {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// The Power-Up to disable.
    pub power_up: String,
}

/// Get enabled power-ups on a board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetEnabledPowerUps {
    /// Path parameter — not sent as query param.
    pub id: String,
}

/// Enable a plugin on a board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnablePowerUp {
    /// Path parameter — not sent as query param.
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_plugin: Option<String>,
}

/// Disable a plugin on a board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DisablePowerUp {
    /// Path parameter — not sent as query param.
    pub id: String,
    /// The ID of the Power-Up to disable.
    pub id_plugin: String,
}

/// Get power-ups on a board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetPowerUps {
    /// Path parameter — not sent as query param.
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
}

/// Update a board background.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateBoardBackground {
    /// Path parameter — the member ID or username.
    pub id: String,
    /// Path parameter — the background ID.
    pub id_background: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brightness: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tile: Option<bool>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json;

    #[test]
    fn test_create_board_with_nested_prefs() {
        let board = CreateBoard {
            name: "My Board".into(),
            default_labels: None,
            default_lists: None,
            desc: None,
            id_organization: None,
            id_board_source: None,
            keep_from_source: None,
            power_ups: None,
            prefs: Some(CreateBoardPrefs {
                permission_level: Some("private".into()),
                voting: None,
                comments: None,
                invitations: None,
                self_join: Some(true),
                card_covers: None,
                background: Some("blue".into()),
                card_aging: None,
            }),
            prefs_permission_level: None,
            prefs_voting: None,
            prefs_comments: None,
            prefs_invitations: None,
            prefs_self_join: None,
            prefs_card_covers: None,
            prefs_background: None,
            prefs_card_aging: None,
        };
        let json = serde_json::to_value(&board).unwrap();
        assert_eq!(json["name"], "My Board");
        assert_eq!(json["prefs"]["permissionLevel"], "private");
        assert_eq!(json["prefs"]["selfJoin"], true);
        assert_eq!(json["prefs"]["background"], "blue");
        // Optional None fields should not appear
        assert!(json.get("desc").is_none());
        assert!(json["prefs"].get("voting").is_none());
    }

    #[test]
    fn test_get_board_with_nested_card() {
        let board = GetBoard {
            id: "abc123".into(),
            actions: None,
            board_stars: None,
            cards: Some("all".into()),
            card: Some(GetBoardCard {
                plugin_data: Some(true),
                fields: None,
                list: None,
                members: None,
                stickers: None,
                attachments: None,
            }),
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
        let json = serde_json::to_value(&board).unwrap();
        assert_eq!(json["id"], "abc123");
        assert_eq!(json["cards"], "all");
        assert_eq!(json["card"]["pluginData"], true);
    }

    #[test]
    fn test_delete_board_with_optional_body() {
        // Without body
        let board = DeleteBoard {
            id: "board123".into(),
            body: None,
        };
        let json = serde_json::to_value(&board).unwrap();
        assert_eq!(json["id"], "board123");
        let obj = json.as_object().unwrap();
        assert_eq!(obj.len(), 1, "body=None should be skipped");

        // With empty body
        let board2 = DeleteBoard {
            id: "board456".into(),
            body: Some(serde_json::json!({})),
        };
        let json2 = serde_json::to_value(&board2).unwrap();
        assert_eq!(json2["id"], "board456");
        assert!(json2.get("body").is_some());
    }

    #[test]
    fn test_update_board_camel_case() {
        let board = UpdateBoard {
            id: "b1".into(),
            name: None,
            desc: None,
            closed: None,
            subscribed: None,
            id_organization: Some("org1".into()),
            prefs: None,
            label_names: Some(UpdateBoardLabelNames {
                green: Some("Go".into()),
                yellow: None,
                orange: None,
                red: None,
                purple: None,
                blue: None,
            }),
            permission_level: None,
            self_join: None,
            card_covers: None,
            hide_votes: None,
            invitations: None,
            voting: None,
            comments: None,
            background: None,
            card_aging: None,
            calendar_feed_enabled: None,
            green: None,
            yellow: None,
            orange: None,
            red: None,
            purple: None,
            blue: None,
        };
        let json = serde_json::to_value(&board).unwrap();
        assert_eq!(json["idOrganization"], "org1");
        assert_eq!(json["labelNames"]["green"], "Go");
    }

    #[test]
    fn test_get_board_memberships_fields() {
        let m = GetBoardMemberships {
            id: "b1".into(),
            filter: Some("all".into()),
            activity: Some(true),
            org_member_type: None,
            member: Some(true),
            member_fields: Some(vec!["fullName".into(), "username".into()]),
        };
        let json = serde_json::to_value(&m).unwrap();
        assert_eq!(json["filter"], "all");
        assert_eq!(json["activity"], true);
        assert!(json.get("orgMemberType").is_none());
        assert_eq!(json["memberFields"], serde_json::json!(["fullName", "username"]));
    }
}
