//! Action model.

use serde::{Deserialize, Serialize};
use super::TrelloId;

/// Card data within an action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionDataCard {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_short: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_link: Option<String>,
}

/// Board data within an action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionDataBoard {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_link: Option<String>,
}

/// List data within an action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionDataList {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Data payload of an action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionData {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card: Option<ActionDataCard>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub board: Option<ActionDataBoard>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list: Option<ActionDataList>,
}

/// Reaction limit detail.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionLimitsReactionsDetail {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_at: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warn_at: Option<i64>,
}

/// Reaction limits.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionLimitsReactions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub per_action: Option<ActionLimitsReactionsDetail>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unique_per_action: Option<ActionLimitsReactionsDetail>,
}

/// Action limits.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionLimits {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reactions: Option<ActionLimitsReactions>,
}

/// Context entity in action display.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionDisplayEntityContextOn {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub translation_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hide_if_context: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_context: Option<TrelloId>,
}

/// Card entity in action display.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionDisplayEntityCard {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hide_if_context: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_link: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// Comment entity in action display.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionDisplayEntityComment {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// Member creator entity in action display.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionDisplayEntityMemberCreator {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// Display entities for an action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionDisplayEntities {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_on: Option<ActionDisplayEntityContextOn>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card: Option<ActionDisplayEntityCard>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<ActionDisplayEntityComment>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_creator: Option<ActionDisplayEntityMemberCreator>,
}

/// Display info for an action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionDisplay {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub translation_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entities: Option<ActionDisplayEntities>,
}

/// Member creator summary within an action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionMemberCreator {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity_blocked: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar_hash: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_member_referrer: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initials: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
}

/// A Trello action (activity event).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Action {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_member_creator: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<ActionData>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limits: Option<ActionLimits>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<ActionDisplay>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_creator: Option<ActionMemberCreator>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn action_all_none_serializes_empty() {
        let a = Action {
            id: None, id_member_creator: None, data: None, r#type: None,
            date: None, limits: None, display: None, member_creator: None,
        };
        let json = serde_json::to_value(&a).unwrap();
        assert_eq!(json, serde_json::json!({}));
    }

    #[test]
    fn action_with_nested_data() {
        let a = Action {
            id: Some(TrelloId::new("act1")),
            id_member_creator: None,
            data: Some(ActionData {
                text: Some("Added card".into()),
                card: Some(ActionDataCard {
                    id: Some(TrelloId::new("c1")),
                    name: Some("My Card".into()),
                    id_short: Some(1),
                    short_link: None,
                }),
                board: None,
                list: None,
            }),
            r#type: Some("commentCard".into()),
            date: None, limits: None, display: None, member_creator: None,
        };
        let json = serde_json::to_value(&a).unwrap();
        assert_eq!(json["data"]["card"]["name"], "My Card");
        let round: Action = serde_json::from_value(json).unwrap();
        assert_eq!(round, a);
    }
}
