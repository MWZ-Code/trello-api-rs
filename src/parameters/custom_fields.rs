//! Parameters for Custom Fields API endpoints.

use serde::{Deserialize, Serialize};

/// Create a new Custom Field on a board.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCustomField {
    /// The ID of the model for which the Custom Field is being defined.
    /// This should always be the ID of a board.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_model: Option<String>,
    /// The type of model that the Custom Field is being defined on.
    /// This should always be `board`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_type: Option<String>,
    /// The name of the Custom Field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The type of Custom Field to create.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "type")]
    pub field_type: Option<String>,
    /// If the type is `checkbox`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<String>,
    /// Position of the Custom Field. Can be `"top"`, `"bottom"`, or a positive number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pos: Option<serde_json::Value>,
    /// Whether this Custom Field should be shown on the front of Cards.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_card_front: Option<bool>,
}

/// Get a specific Custom Field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetCustomField {
    /// Path parameter: ID of the Custom Field.
    pub id: String,
}

/// Update a Custom Field definition.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCustomField {
    /// Path parameter: ID of the Custom Field.
    pub id: String,
    /// The name of the Custom Field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Position of the Custom Field. Can be `"top"`, `"bottom"`, or a positive number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pos: Option<serde_json::Value>,
    /// Whether to display this custom field on the front of cards.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_card_front: Option<bool>,
}

/// Delete a Custom Field definition.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteCustomField {
    /// Path parameter: ID of the Custom Field.
    pub id: String,
}

/// Get the options for a Custom Field dropdown.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetCustomFieldOptions {
    /// Path parameter: ID of the Custom Field.
    pub id: String,
}

/// Add an option to a Custom Field dropdown.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddCustomFieldOption {
    /// Path parameter: ID of the Custom Field.
    pub id: String,
}

/// Get a specific option of a Custom Field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetCustomFieldsOption {
    /// Path parameter: ID of the Custom Field.
    pub id: String,
    /// Path parameter: ID of the Custom Field option to retrieve.
    pub id_custom_field_option: String,
}

/// Delete an option from a Custom Field dropdown.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteCustomFieldsOption {
    /// Path parameter: ID of the Custom Field.
    pub id: String,
    /// Path parameter: ID of the Custom Field option to delete.
    pub id_custom_field_option: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_custom_field_optional_fields_skipped() {
        let params = CreateCustomField {
            id_model: Some("board123".into()),
            name: Some("Priority".into()),
            ..Default::default()
        };
        let json = serde_json::to_value(&params).unwrap();
        let obj = json.as_object().unwrap();
        assert_eq!(obj.len(), 2);
        assert_eq!(json["idModel"], "board123");
        assert_eq!(json["name"], "Priority");
    }

    #[test]
    fn delete_custom_fields_option_camel_case() {
        let params = DeleteCustomFieldsOption {
            id: "cf1".into(),
            id_custom_field_option: "opt1".into(),
        };
        let json = serde_json::to_value(&params).unwrap();
        assert_eq!(json["id"], "cf1");
        assert_eq!(json["idCustomFieldOption"], "opt1");
    }
}
