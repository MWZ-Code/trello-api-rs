//! Parameters for Checklists API endpoints.

use serde::{Deserialize, Serialize};

/// Create a new checklist.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateChecklist {
    /// The ID of the Card that the checklist should be added to.
    pub id_card: String,
    /// The name of the checklist. Should be a string of length 1 to 16384.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The position of the checklist on the card. One of: `top`, `bottom`, or a positive number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pos: Option<serde_json::Value>,
    /// The ID of a checklist to copy into the new checklist.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_checklist_source: Option<String>,
}

/// Get a checklist.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetChecklist {
    /// Path parameter: ID of a checklist.
    pub id: String,
    /// Valid values: `all`, `closed`, `none`, `open`, `visible`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cards: Option<String>,
    /// The check items on the list to return. One of: `all`, `none`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_items: Option<String>,
    /// The fields on the checkItem to return if checkItems are being returned.
    /// `all` or a comma-separated list of: `name`, `nameData`, `pos`, `state`, `type`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_item_fields: Option<String>,
    /// `all` or a comma-separated list of checklist fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
}

/// Update a checklist.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateChecklist {
    /// Path parameter: ID of a checklist.
    pub id: String,
    /// Name of the checklist. Should be length of 1 to 16384.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Determines the position of the checklist on the card. One of: `top`, `bottom`, or a positive number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pos: Option<serde_json::Value>,
}

/// Delete a checklist.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteChecklist {
    /// Path parameter: ID of a checklist.
    pub id: String,
}

/// Get the board a checklist is on.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetChecklistBoard {
    /// Path parameter: ID of a checklist.
    pub id: String,
    /// `all` or a comma-separated list of board fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
}

/// Get the cards in a checklist.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetChecklistCards {
    /// Path parameter: ID of a checklist.
    pub id: String,
}

/// Get the check items on a checklist.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetChecklistCheckItems {
    /// Path parameter: ID of a checklist.
    pub id: String,
    /// One of: `all`, `none`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
    /// One of: `all`, `name`, `nameData`, `pos`, `state`, `type`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
}

/// Create a new check item in a checklist.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateChecklistCheckItems {
    /// Path parameter: ID of a checklist.
    pub id: String,
    /// The name of the new check item on the checklist. Should be a string of length 1 to 16384.
    pub name: String,
    /// The position of the check item in the checklist. One of: `top`, `bottom`, or a positive number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pos: Option<String>,
    /// Determines whether the check item is already checked when created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checked: Option<bool>,
}

/// Get a specific check item in a checklist.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetChecklistCheckItem {
    /// Path parameter: ID of a checklist.
    pub id: String,
    /// Path parameter: ID of the check item to retrieve.
    pub id_check_item: String,
    /// One of: `all`, `name`, `nameData`, `pos`, `state`, `type`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
}

/// Delete a check item from a checklist.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteChecklistCheckItem {
    /// Path parameter: ID of a checklist.
    pub id: String,
    /// Path parameter: ID of the check item to delete.
    pub id_check_item: String,
}

/// Get a specific field of a checklist.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetChecklistField {
    /// Path parameter: ID of a checklist.
    pub id: String,
    /// Path parameter: Field to retrieve.
    pub field: String,
}

/// Update a specific field of a checklist.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateChecklistField {
    /// Path parameter: ID of a checklist.
    pub id: String,
    /// Path parameter: Field to update.
    pub field: String,
    /// The value to change the checklist name to. Should be a string of length 1 to 16384.
    pub value: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_checklist_serialization() {
        let params = CreateChecklist {
            id_card: "card123".into(),
            name: Some("My Checklist".into()),
            pos: Some(serde_json::Value::String("top".into())),
            id_checklist_source: None,
        };
        let json = serde_json::to_value(&params).unwrap();
        assert_eq!(json["idCard"], "card123");
        assert_eq!(json["name"], "My Checklist");
        assert_eq!(json["pos"], "top");
        assert!(json.get("idChecklistSource").is_none());
    }

    #[test]
    fn get_checklist_optional_fields_skipped() {
        let params = GetChecklist {
            id: "cl1".into(),
            cards: None,
            check_items: None,
            check_item_fields: None,
            fields: None,
        };
        let json = serde_json::to_value(&params).unwrap();
        let obj = json.as_object().unwrap();
        assert_eq!(obj.len(), 1);
        assert_eq!(json["id"], "cl1");
    }

    #[test]
    fn create_check_item_camel_case() {
        let params = CreateChecklistCheckItems {
            id: "cl1".into(),
            name: "Buy milk".into(),
            pos: Some("bottom".into()),
            checked: Some(true),
        };
        let json = serde_json::to_value(&params).unwrap();
        assert_eq!(json["id"], "cl1");
        assert_eq!(json["name"], "Buy milk");
        assert_eq!(json["pos"], "bottom");
        assert_eq!(json["checked"], true);
    }
}
