//! Plugin models.

use serde::{Deserialize, Serialize};
use super::TrelloId;

/// A Trello Power-Up/plugin.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Plugin {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
}

/// Plugin data stored on a model.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginData {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_plugin: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_model: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access: Option<String>,
}

/// A plugin listing (marketplace entry).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginListing {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overview: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plugin_data_round_trip() {
        let pd = PluginData {
            id: Some(TrelloId::new("pd1")),
            id_plugin: Some(TrelloId::new("pl1")),
            scope: Some("board".into()),
            id_model: Some(TrelloId::new("b1")),
            value: Some(r#"{"key":"val"}"#.into()),
            access: Some("shared".into()),
        };
        let json = serde_json::to_value(&pd).unwrap();
        assert_eq!(json["idPlugin"], "pl1");
        let round: PluginData = serde_json::from_value(json).unwrap();
        assert_eq!(round, pd);
    }
}
