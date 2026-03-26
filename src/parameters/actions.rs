//! Parameters for Actions API endpoints.

use serde::{Deserialize, Serialize};

/// Shared action filter parameters.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Actions {
    /// An action ID to filter before.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    /// An action ID to filter since.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
}

/// Get a specific action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetAction {
    /// Path parameter: The ID of the Action.
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entities: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_fields: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_creator: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_creator_fields: Option<serde_json::Value>,
}

/// Update an action's text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAction {
    /// Path parameter: The ID of the Action.
    pub id: String,
    /// The new text for the comment.
    pub text: String,
}

/// Delete an action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteAction {
    /// Path parameter: The ID of the Action.
    pub id: String,
}

/// Get a specific field of an action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetActionField {
    /// Path parameter: The ID of the Action.
    pub id: String,
    /// Path parameter: An action field.
    pub field: String,
}

/// Get the board for an action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetActionBoard {
    /// Path parameter: The ID of the action.
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<serde_json::Value>,
}

/// Get the card for an action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetActionCard {
    /// Path parameter: The ID of the action.
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<serde_json::Value>,
}

/// Get the list for an action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetActionList {
    /// Path parameter: The ID of the action.
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<serde_json::Value>,
}

/// Get the member for an action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetActionMember {
    /// Path parameter: The ID of the Action.
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<serde_json::Value>,
}

/// Get the member creator for an action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetActionMemberCreator {
    /// Path parameter: The ID of the Action.
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<serde_json::Value>,
}

/// Get the organization for an action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetActionOrganization {
    /// Path parameter: The ID of the action.
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<serde_json::Value>,
}

/// Update an action's text (by value).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateActionText {
    /// Path parameter: The ID of the action to update.
    pub id: String,
    /// The new text for the comment.
    pub value: String,
}

/// Get reactions on an action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetActionReactions {
    /// Path parameter: The ID of the action.
    pub id_action: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji: Option<bool>,
}

/// Add a reaction to an action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddActionReaction {
    /// Path parameter: The ID of the action.
    pub id_action: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skin_variation: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub native: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unified: Option<String>,
}

/// Get a specific reaction on an action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetActionReaction {
    /// Path parameter: The ID of the Action.
    pub id_action: String,
    /// Path parameter: The ID of the reaction.
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji: Option<bool>,
}

/// Delete a reaction from an action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteActionReaction {
    /// Path parameter: The ID of the Action.
    pub id_action: String,
    /// Path parameter: The ID of the reaction.
    pub id: String,
}

/// Get the reaction summary for an action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetActionReactionSummary {
    /// Path parameter: The ID of the action.
    pub id_action: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_action_required_fields() {
        let result: Result<GetAction, _> = serde_json::from_str(r#"{}"#);
        assert!(result.is_err(), "id is required");
    }

    #[test]
    fn get_action_optional_fields_skipped() {
        let params = GetAction {
            id: "act1".into(),
            display: None,
            entities: None,
            fields: None,
            member: None,
            member_fields: None,
            member_creator: None,
            member_creator_fields: None,
        };
        let json = serde_json::to_value(&params).unwrap();
        let obj = json.as_object().unwrap();
        assert_eq!(obj.len(), 1);
        assert_eq!(json["id"], "act1");
    }

    #[test]
    fn add_action_reaction_camel_case() {
        let params = AddActionReaction {
            id_action: "act1".into(),
            short_name: Some("thumbsup".into()),
            skin_variation: None,
            native: None,
            unified: None,
        };
        let json = serde_json::to_value(&params).unwrap();
        assert_eq!(json["idAction"], "act1");
        assert_eq!(json["shortName"], "thumbsup");
    }

    #[test]
    fn update_action_text() {
        let params = UpdateActionText {
            id: "act1".into(),
            value: "New comment text".into(),
        };
        let json = serde_json::to_value(&params).unwrap();
        assert_eq!(json["value"], "New comment text");
    }
}
