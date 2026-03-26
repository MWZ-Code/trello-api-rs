//! Parameters for Search API endpoints.

use serde::{Deserialize, Serialize};

/// Board-related search options.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetSearchBoard {
    /// All or a comma-separated list of board fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
    /// Filter boards by organization.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization: Option<String>,
}

/// Board-level limit options for search.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetSearchBoards {
    /// The maximum number of boards returned. Maximum: 1000.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

/// Card-related search options.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetSearchCard {
    /// All or a comma-separated list of card fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
    /// Whether to include the parent board with card results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub board: Option<bool>,
    /// Whether to include the parent list with card results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list: Option<bool>,
    /// Whether to include member objects with card results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub members: Option<bool>,
    /// Whether to include sticker objects with card results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stickers: Option<bool>,
    /// Whether to include attachment objects with card results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachments: Option<bool>,
}

/// Card-level limit and pagination options for search.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetSearchCards {
    /// The maximum number of cards to return. Maximum: 1000.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// The page of results for cards. Maximum: 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
}

/// Organization-related search options.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetSearchOrganization {
    /// All or a comma-separated list of organization fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
}

/// Organization-level limit options for search.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetSearchOrganizations {
    /// The maximum number of teams to return. Maximum: 1000.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

/// Member-related search options.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetSearchMember {
    /// All or a comma-separated list of member fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
}

/// Member-level limit options for search.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetSearchMembers {
    /// The maximum number of members to return. Maximum: 1000.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

/// Search for Trello objects.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetSearch {
    /// The search query with a length of 1 to 16384 characters.
    pub query: String,
    /// `mine` or a comma-separated list of Board IDs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_boards: Option<String>,
    /// A comma-separated list of Organization IDs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_organizations: Option<String>,
    /// A comma-separated list of Card IDs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_cards: Option<String>,
    /// What type or types of Trello objects you want to search.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_types: Option<String>,
    /// Board-related search options.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub board: Option<GetSearchBoard>,
    /// Board-level limit options.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub boards: Option<GetSearchBoards>,
    /// Card-related search options.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card: Option<GetSearchCard>,
    /// Card-level limit and pagination options.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cards: Option<GetSearchCards>,
    /// Organization-related search options.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization: Option<GetSearchOrganization>,
    /// Organization-level limit options.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organizations: Option<GetSearchOrganizations>,
    /// Member-related search options.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<GetSearchMember>,
    /// Member-level limit options.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub members: Option<GetSearchMembers>,
    /// Deprecated: Use `board.fields` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub board_fields: Option<String>,
    /// Deprecated: Use `boards.limit` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub boards_limit: Option<i64>,
    /// Deprecated: Use `card.fields` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_fields: Option<String>,
    /// Deprecated: Use `cards.limit` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cards_limit: Option<i64>,
    /// Deprecated: Use `cards.page` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cards_page: Option<i64>,
    /// Deprecated: Use `card.board` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_board: Option<bool>,
    /// Deprecated: Use `card.list` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_list: Option<bool>,
    /// Deprecated: Use `card.members` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_members: Option<bool>,
    /// Deprecated: Use `card.stickers` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_stickers: Option<bool>,
    /// Deprecated: Use `card.attachments` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_attachments: Option<String>,
    /// Deprecated: Use `organization.fields` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_fields: Option<String>,
    /// Deprecated: Use `organizations.limit` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organizations_limit: Option<i64>,
    /// Deprecated: Use `member.fields` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_fields: Option<String>,
    /// Deprecated: Use `members.limit` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub members_limit: Option<i64>,
    /// Whether to enable partial word matching.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub partial: Option<bool>,
}

/// Search for members.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetSearchMembersQuery {
    /// Search query 1 to 16384 characters long.
    pub query: String,
    /// The maximum number of results to return. Maximum of 20.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_board: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_organization: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub only_org_members: Option<bool>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_search_required_fields_only() {
        let params = GetSearch {
            query: "my search".into(),
            id_boards: None,
            id_organizations: None,
            id_cards: None,
            model_types: None,
            board: None,
            boards: None,
            card: None,
            cards: None,
            organization: None,
            organizations: None,
            member: None,
            members: None,
            board_fields: None,
            boards_limit: None,
            card_fields: None,
            cards_limit: None,
            cards_page: None,
            card_board: None,
            card_list: None,
            card_members: None,
            card_stickers: None,
            card_attachments: None,
            organization_fields: None,
            organizations_limit: None,
            member_fields: None,
            members_limit: None,
            partial: None,
        };
        let json = serde_json::to_value(&params).unwrap();
        let obj = json.as_object().unwrap();
        assert_eq!(obj.len(), 1);
        assert_eq!(json["query"], "my search");
    }

    #[test]
    fn get_search_with_nested_structs() {
        let params = GetSearch {
            query: "test".into(),
            id_boards: None,
            id_organizations: None,
            id_cards: None,
            model_types: Some("boards,cards".into()),
            board: Some(GetSearchBoard {
                fields: Some("name,url".into()),
                organization: None,
            }),
            boards: Some(GetSearchBoards { limit: Some(10) }),
            card: Some(GetSearchCard {
                fields: None,
                board: Some(true),
                list: None,
                members: None,
                stickers: None,
                attachments: None,
            }),
            cards: Some(GetSearchCards {
                limit: Some(25),
                page: Some(0),
            }),
            organization: None,
            organizations: None,
            member: None,
            members: None,
            board_fields: None,
            boards_limit: None,
            card_fields: None,
            cards_limit: None,
            cards_page: None,
            card_board: None,
            card_list: None,
            card_members: None,
            card_stickers: None,
            card_attachments: None,
            organization_fields: None,
            organizations_limit: None,
            member_fields: None,
            members_limit: None,
            partial: None,
        };
        let json = serde_json::to_value(&params).unwrap();
        assert_eq!(json["modelTypes"], "boards,cards");
        assert_eq!(json["board"]["fields"], "name,url");
        assert_eq!(json["boards"]["limit"], 10);
        assert_eq!(json["card"]["board"], true);
        assert_eq!(json["cards"]["limit"], 25);
        assert_eq!(json["cards"]["page"], 0);
    }
}
