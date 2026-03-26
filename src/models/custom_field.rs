//! Custom field models.

use serde::{Deserialize, Serialize};
use super::TrelloId;

/// Custom field display settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomFieldDisplay {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_front: Option<bool>,
}

/// A custom field option value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomFieldOptionValue {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// A custom field option.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomFieldOption {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_custom_field: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<CustomFieldOptionValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pos: Option<i64>,
}

/// A custom field definition.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomField {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field_group: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<CustomFieldDisplay>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pos: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<CustomFieldOption>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
}

/// Custom field item value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomFieldItemsValue {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checked: Option<String>,
}

/// A custom field item on a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomFieldItems {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<CustomFieldItemsValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_custom_field: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_model: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_type: Option<String>,
}

/// A custom emoji.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomEmoji {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Scaled image in a custom sticker.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomStickerScaled {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
}

/// A custom sticker.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomSticker {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scaled: Option<Vec<CustomStickerScaled>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_field_with_options() {
        let cf = CustomField {
            id: Some(TrelloId::new("cf1")),
            name: Some("Priority".into()),
            options: Some(vec![CustomFieldOption {
                id: Some(TrelloId::new("opt1")),
                id_custom_field: Some(TrelloId::new("cf1")),
                value: Some(CustomFieldOptionValue { text: Some("High".into()) }),
                color: Some("red".into()),
                pos: Some(1),
            }]),
            id_model: None, model_type: None, field_group: None,
            display: None, pos: None, r#type: None,
        };
        let json = serde_json::to_value(&cf).unwrap();
        assert_eq!(json["options"][0]["value"]["text"], "High");
        let round: CustomField = serde_json::from_value(json).unwrap();
        assert_eq!(round, cf);
    }

    #[test]
    fn custom_sticker_with_scaled() {
        let cs = CustomSticker {
            id: Some(TrelloId::new("cs1")),
            url: Some("https://example.com/sticker.png".into()),
            scaled: Some(vec![CustomStickerScaled {
                id: Some(TrelloId::new("sc1")),
            }]),
        };
        let json = serde_json::to_value(&cs).unwrap();
        let round: CustomSticker = serde_json::from_value(json).unwrap();
        assert_eq!(round, cs);
    }
}
