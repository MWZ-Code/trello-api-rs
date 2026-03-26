//! Parameters for Labels API endpoints.

use serde::{Deserialize, Serialize};

/// Create a new label.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateLabel {
    /// Name for the label.
    pub name: String,
    /// The color for the label.
    pub color: String,
    /// The ID of the Board to create the Label on.
    pub id_board: String,
}

/// Get a specific label.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetLabel {
    /// Path parameter: The ID of the Label.
    pub id: String,
    /// All or a comma-separated list of fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
}

/// Update a label.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateLabel {
    /// Path parameter: The ID of the Label.
    pub id: String,
    /// The new name for the label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The new color for the label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
}

/// Delete a label.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteLabel {
    /// Path parameter: The ID of the Label.
    pub id: String,
}

/// Update a specific field on a label.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateLabelField {
    /// Path parameter: The ID of the Label.
    pub id: String,
    /// The field on the Label to update.
    pub field: String,
    /// The new value for the field.
    pub value: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_label_camel_case() {
        let params = CreateLabel {
            name: "Urgent".into(),
            color: "red".into(),
            id_board: "board123".into(),
        };
        let json = serde_json::to_value(&params).unwrap();
        assert_eq!(json["idBoard"], "board123");
        assert_eq!(json["name"], "Urgent");
    }

    #[test]
    fn update_label_optional_fields_skipped() {
        let params = UpdateLabel {
            id: "lbl1".into(),
            name: None,
            color: None,
        };
        let json = serde_json::to_value(&params).unwrap();
        let obj = json.as_object().unwrap();
        assert_eq!(obj.len(), 1);
        assert_eq!(json["id"], "lbl1");
    }
}
