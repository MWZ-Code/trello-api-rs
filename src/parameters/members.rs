//! Parameters for Members API endpoints.

use serde::{Deserialize, Serialize};

use super::actions::Actions;

/// Get a member.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetMember {
    /// Path parameter: The ID or username of the member.
    pub id: String,
    /// See the Actions Nested Resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actions: Option<String>,
    /// See the Boards Nested Resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub boards: Option<String>,
    /// One of: `all`, `custom`, `default`, `none`, `premium`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub board_backgrounds: Option<String>,
    /// `all` or a comma-separated list of: closed, members, open, organization, pinned, public, starred, unpinned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub boards_invited: Option<String>,
    /// `all` or a comma-separated list of board fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub boards_invited_fields: Option<serde_json::Value>,
    /// Whether to return the boardStars or not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub board_stars: Option<bool>,
    /// See the Cards Nested Resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cards: Option<String>,
    /// `all` or `none`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_board_backgrounds: Option<String>,
    /// `all` or `none`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_emoji: Option<String>,
    /// `all` or `none`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_stickers: Option<String>,
    /// `all` or a comma-separated list of member fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<serde_json::Value>,
    /// See the Notifications Nested Resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notifications: Option<String>,
    /// One of: `all`, `members`, `none`, `public`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organizations: Option<String>,
    /// `all` or a comma-separated list of organization fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_fields: Option<serde_json::Value>,
    /// Whether to include the paid account info for organizations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_paid_account: Option<bool>,
    /// One of: `all`, `members`, `none`, `public`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organizations_invited: Option<String>,
    /// `all` or a comma-separated list of organization fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organizations_invited_fields: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paid_account: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub saved_searches: Option<bool>,
    /// `all` or `none`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tokens: Option<String>,
}

/// Update a member.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateMember {
    /// Path parameter: The ID or username of the member.
    pub id: String,
    /// New name for the member. Cannot begin or end with a space.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_name: Option<String>,
    /// New initials for the member. 1-4 characters long.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initials: Option<String>,
    /// New username for the member. At least 3 characters long, only lowercase letters, underscores, and numbers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bio: Option<String>,
    /// One of: `gravatar`, `none`, `upload`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar_source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_blind: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    /// `-1` for disabled, `1`, or `60`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minutes_between_summaries: Option<i64>,
}

/// Get a specific field of a member.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetMemberField {
    /// Path parameter: The ID or username of the member.
    pub id: String,
    /// Path parameter: One of the member fields.
    pub field: String,
}

/// Get a member's actions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetMemberActions {
    /// Path parameter: The ID or username of the member.
    pub id: String,
    /// A comma-separated list of action types.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
    /// Inherited action filter parameters.
    #[serde(flatten)]
    pub actions: Actions,
}

/// Get a member's boards.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetMemberBoards {
    /// Path parameter: The ID or username of the member.
    pub id: String,
    /// `all` or a comma-separated list of: `closed`, `members`, `open`, `organization`, `public`, `starred`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
    /// `all` or a comma-separated list of board fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<serde_json::Value>,
    /// Which lists to include with the boards. One of: `all`, `closed`, `none`, `open`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lists: Option<String>,
    /// Whether to include the Organization object with the Boards.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization: Option<bool>,
    /// `all` or a comma-separated list of organization fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_fields: Option<serde_json::Value>,
}

/// Get the boards a member has been invited to.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetMemberBoardsInvited {
    /// Path parameter: The ID or username of the member.
    pub id: String,
    /// `all` or a comma-separated list of board fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<serde_json::Value>,
}

/// Get a specific board background of a member.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetMemberBoardBackground {
    /// Path parameter: The ID or username of the member.
    pub id: String,
    /// Path parameter: The ID of the board background.
    pub id_background: String,
    /// `all` or a comma-separated list of: `brightness`, `fullSizeUrl`, `scaled`, `tile`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
}

/// Get a member's board backgrounds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetMemberBoardBackgrounds {
    /// Path parameter: The ID or username of the member.
    pub id: String,
    /// One of: `all`, `custom`, `default`, `none`, `premium`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
}

/// Upload a board background for a member.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadMemberBoardBackground {
    /// Path parameter: The ID or username of the member.
    pub id: String,
    // Note: `file` field skipped (file upload).
}

/// Delete a member's board background.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteMemberBoardBackground {
    /// Path parameter: The ID or username of the member.
    pub id: String,
    /// Path parameter: The ID of the board background.
    pub id_background: String,
}

/// Alias matching the TrelloJS export name (note typo in original).
pub type DeleteMemberBoardBackgroud = DeleteMemberBoardBackground;

/// Update a member's board star.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateMemberBoardStar {
    /// Path parameter: The ID or username of the member.
    pub id: String,
    /// Path parameter: The ID of the board star.
    pub id_star: String,
    /// New position for the starred board. `top`, `bottom`, or a positive float.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pos: Option<serde_json::Value>,
}

/// Get a specific board star of a member.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetMemberBoardStar {
    /// Path parameter: The ID or username of the member.
    pub id: String,
    /// Path parameter: The ID of the board star.
    pub id_star: String,
}

/// Get a member's board stars.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetMemberBoardStars {
    /// Path parameter: The ID or username of the member.
    pub id: String,
}

/// Star a board for a member.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StarMemberBoard {
    /// Path parameter: The ID or username of the member.
    pub id: String,
    /// The ID of the board to star.
    pub id_board: String,
    /// The position of the newly starred board. `top`, `bottom`, or a positive float.
    pub pos: serde_json::Value,
}

/// Unstar a board for a member.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnstarMemberBoard {
    /// Path parameter: The ID or username of the member.
    pub id: String,
    /// Path parameter: The ID of the board star.
    pub id_star: String,
}

/// Get a member's cards.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetMemberCards {
    /// Path parameter: The ID or username of the member.
    pub id: String,
    /// One of: `all`, `closed`, `none`, `open`, `visible`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
}

/// Get a specific custom board background of a member.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetMemberCustomBoardBackground {
    /// Path parameter: The ID or username of the member.
    pub id: String,
    /// Path parameter: The ID of the custom background.
    pub id_background: String,
}

/// Get a member's custom board backgrounds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetMemberCustomBoardBackgrounds {
    /// Path parameter: The ID or username of the member.
    pub id: String,
}

/// Upload a custom board background for a member.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadMemberCustomBoardBackground {
    /// Path parameter: The ID or username of the member.
    pub id: String,
    // Note: `file` field skipped (file upload).
}

/// Update a member's custom board background.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateMemberCustomBoardBackground {
    /// Path parameter: The ID or username of the member.
    pub id: String,
    /// Path parameter: The ID of the custom background.
    pub id_background: String,
    /// One of: `dark`, `light`, `unknown`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brightness: Option<String>,
    /// Whether to tile the background.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tile: Option<bool>,
}

/// Delete a member's custom board background.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteMemberCustomBoardBackground {
    /// Path parameter: The ID or username of the member.
    pub id: String,
    /// Path parameter: The ID of the custom background.
    pub id_background: String,
}

/// Get a specific custom emoji of a member.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetMemberCustomEmoji {
    /// Path parameter: The ID or username of the member.
    pub id: String,
    /// Path parameter: The ID of the custom emoji.
    pub id_emoji: String,
    /// `all` or a comma-separated list of `name`, `url`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
}

/// Get a member's custom emojis.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetMemberCustomEmojis {
    /// Path parameter: The ID or username of the member.
    pub id: String,
}

/// Create a custom emoji for a member.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateMemberCustomEmoji {
    /// Path parameter: The ID or username of the member.
    pub id: String,
    // Note: `file` field skipped (file upload).
    /// Name for the emoji. 2 - 64 characters.
    pub name: String,
}

/// Get a specific custom sticker of a member.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetMemberCustomSticker {
    /// Path parameter: The ID or username of the member.
    pub id: String,
    /// Path parameter: The ID of the uploaded sticker.
    pub id_sticker: String,
    /// `all` or a comma-separated list of `scaled`, `url`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
}

/// Get a member's custom stickers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetMemberCustomStickers {
    /// Path parameter: The ID or username of the member.
    pub id: String,
}

/// Upload a custom sticker for a member.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadMemberCustomSticker {
    /// Path parameter: The ID or username of the member.
    pub id: String,
    // Note: `file` field skipped (file upload).
}

/// Delete a member's custom sticker.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteMemberCustomSticker {
    /// Path parameter: The ID or username of the member.
    pub id: String,
    /// Path parameter: The ID of the uploaded sticker.
    pub id_sticker: String,
}

/// Get a member's notifications.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetMemberNotifications {
    /// Path parameter: The ID or username of the member.
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entities: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
    /// One of: `all`, `read`, `unread`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read_filter: Option<String>,
    /// `all` or a comma-separated list of notification fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
    /// Max 1000.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Max 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_creator: Option<bool>,
    /// `all` or a comma-separated list of member fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_creator_fields: Option<String>,
    /// Inherited action filter parameters.
    #[serde(flatten)]
    pub actions: Actions,
}

/// Get a member's organizations.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetMemberOrganizations {
    /// Path parameter: The ID or username of the member.
    pub id: String,
    /// One of: `all`, `members`, `none`, `public`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
    /// `all` or a comma-separated list of organization fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paid_account: Option<bool>,
}

/// Get the organizations a member has been invited to.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetMemberOrganizationsInvited {
    /// Path parameter: The ID or username of the member.
    pub id: String,
    /// `all` or a comma-separated list of organization fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<serde_json::Value>,
}

/// Get a member's saved searches.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetMemberSavedSearches {
    /// Path parameter: The ID or username of the member.
    pub id: String,
}

/// Create a saved search for a member.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateMemberSavedSearch {
    /// Path parameter: The ID or username of the member.
    pub id: String,
    /// The name for the saved search.
    pub name: String,
    /// The search query.
    pub query: String,
    /// The position of the saved search. `top`, `bottom`, or a positive float.
    pub pos: serde_json::Value,
}

/// Get a specific saved search of a member.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetMemberSavedSearch {
    /// Path parameter: The ID or username of the member.
    pub id: String,
    /// Path parameter: The ID of the saved search.
    pub id_search: String,
}

/// Update a member's saved search.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateMemberSavedSearch {
    /// Path parameter: The ID or username of the member.
    pub id: String,
    /// Path parameter: The ID of the saved search.
    pub id_search: String,
    /// The new name for the saved search.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The new search query.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    /// New position for the saved search. `top`, `bottom`, or a positive float.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pos: Option<String>,
}

/// Alias matching the TrelloJS export name (note typo in original).
pub type UpdateMemberSavedSerch = UpdateMemberSavedSearch;

/// Delete a member's saved search.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteMemberSavedSearch {
    /// Path parameter: The ID or username of the member.
    pub id: String,
    /// Path parameter: The ID of the saved search.
    pub id_search: String,
}

/// Get a member's tokens.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetMemberTokens {
    /// Path parameter: The ID or username of the member.
    pub id: String,
    /// Whether to include webhooks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhooks: Option<bool>,
}

/// Dismiss a message for a member.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DismissMemberMessage {
    /// Path parameter: The ID or username of the member.
    pub id: String,
    /// The message to dismiss.
    pub value: String,
}

/// Create an avatar for a member.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateMemberAvatar {
    /// Path parameter: The ID or username of the member.
    pub id: String,
    // Note: `file` field skipped (file upload).
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_get_member_serialization() {
        let params = GetMember {
            id: "me".to_string(),
            actions: None,
            boards: Some("open".to_string()),
            board_backgrounds: None,
            boards_invited: None,
            boards_invited_fields: None,
            board_stars: Some(true),
            cards: None,
            custom_board_backgrounds: None,
            custom_emoji: None,
            custom_stickers: None,
            fields: None,
            notifications: None,
            organizations: None,
            organization_fields: None,
            organization_paid_account: None,
            organizations_invited: None,
            organizations_invited_fields: None,
            paid_account: None,
            saved_searches: None,
            tokens: None,
        };
        let value = serde_json::to_value(&params).unwrap();
        assert_eq!(value["id"], "me");
        assert_eq!(value["boards"], "open");
        assert_eq!(value["boardStars"], true);
        assert!(value.get("actions").is_none());
    }

    #[test]
    fn test_update_member_serialization() {
        let params = UpdateMember {
            id: "abc123".to_string(),
            full_name: Some("John Doe".to_string()),
            initials: None,
            username: None,
            bio: None,
            avatar_source: None,
            color_blind: Some(false),
            locale: None,
            minutes_between_summaries: Some(60),
        };
        let value = serde_json::to_value(&params).unwrap();
        assert_eq!(value["fullName"], "John Doe");
        assert_eq!(value["colorBlind"], false);
        assert_eq!(value["minutesBetweenSummaries"], 60);
        assert!(value.get("initials").is_none());
    }

    #[test]
    fn test_star_member_board_serialization() {
        let params = StarMemberBoard {
            id: "me".to_string(),
            id_board: "board123".to_string(),
            pos: json!("top"),
        };
        let value = serde_json::to_value(&params).unwrap();
        assert_eq!(value["idBoard"], "board123");
        assert_eq!(value["pos"], "top");
    }

    #[test]
    fn test_get_member_notifications_with_actions() {
        let params = GetMemberNotifications {
            id: "me".to_string(),
            entities: None,
            display: None,
            filter: Some("unread".to_string()),
            read_filter: Some("unread".to_string()),
            fields: None,
            limit: Some(50),
            page: None,
            member_creator: None,
            member_creator_fields: None,
            actions: Actions {
                before: Some("action123".to_string()),
                since: None,
            },
        };
        let value = serde_json::to_value(&params).unwrap();
        assert_eq!(value["filter"], "unread");
        assert_eq!(value["readFilter"], "unread");
        assert_eq!(value["limit"], 50);
        assert_eq!(value["before"], "action123");
        assert!(value.get("since").is_none());
    }
}
