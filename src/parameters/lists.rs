//! Parameters for Lists API endpoints.

use serde::{Deserialize, Serialize};

/// Create a new list on a board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateList {
    /// Name for the list.
    pub name: String,
    /// The long ID of the board the list should be created on.
    pub id_board: String,
    /// ID of the List to copy into the new List.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_list_source: Option<String>,
    /// Position of the list. `top`, `bottom`, or a positive floating point number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pos: Option<serde_json::Value>,
}

/// Get a specific list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetList {
    /// Path parameter: The ID of the list.
    pub id: String,
    /// `all` or a comma-separated list of List field names.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
}

/// Update a list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateList {
    /// Path parameter: The ID of the list.
    pub id: String,
    /// New name for the list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Whether the list should be closed (archived).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub closed: Option<bool>,
    /// ID of a board the list should be moved to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_board: Option<String>,
    /// New position for the list: `top`, `bottom`, or a positive floating point number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pos: Option<serde_json::Value>,
    /// Whether the active member is subscribed to this list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscribed: Option<bool>,
}

/// Get actions on a list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetListActions {
    /// Path parameter: The ID of the list.
    pub id: String,
    /// A comma-separated list of action types.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
}

/// Get the board a list is on.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetListBoard {
    /// Path parameter: The ID of the list.
    pub id: String,
    /// `all` or a comma-separated list of board fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
}

/// Get cards in a list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetListCards {
    /// Path parameter: The ID of the list.
    pub id: String,
}

/// Archive all cards in a list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveAllCardsInList {
    /// Path parameter: The ID of the list.
    pub id: String,
}

/// Move all cards in a list to another board/list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MoveAllCardsInList {
    /// Path parameter: The ID of the list.
    pub id: String,
    /// The ID of the board the cards should be moved to.
    pub id_board: String,
    /// The ID of the list that the cards should be moved to.
    pub id_list: String,
}

/// Move a list to a different board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MoveListToDifferentBoard {
    /// Path parameter: The ID of the list.
    pub id: String,
    /// The ID of the board to move the list to.
    pub value: String,
}

/// Set the closed (archived) state of a list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetListCloseState {
    /// Path parameter: The ID of the list.
    pub id: String,
    /// Set to true to close (archive) the list.
    pub value: bool,
}

/// Rename a list or update a field by name.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameList {
    /// Path parameter: The ID of the list.
    pub id: String,
    /// The field on the List to be updated.
    pub field: String,
    /// The new value for the field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_list_camel_case() {
        let params = CreateList {
            name: "To Do".into(),
            id_board: "board1".into(),
            id_list_source: Some("src1".into()),
            pos: Some(serde_json::Value::String("top".into())),
        };
        let json = serde_json::to_value(&params).unwrap();
        assert_eq!(json["idBoard"], "board1");
        assert_eq!(json["idListSource"], "src1");
        assert_eq!(json["pos"], "top");
    }

    #[test]
    fn update_list_optional_fields_skipped() {
        let params = UpdateList {
            id: "list1".into(),
            name: None,
            closed: None,
            id_board: None,
            pos: None,
            subscribed: None,
        };
        let json = serde_json::to_value(&params).unwrap();
        let obj = json.as_object().unwrap();
        assert_eq!(obj.len(), 1);
        assert_eq!(json["id"], "list1");
    }
}
