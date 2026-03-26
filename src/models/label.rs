//! Label model.

use serde::{Deserialize, Serialize};
use super::TrelloId;

/// A Trello label.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Label {
    /// The ID of the label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
    /// The ID of the board the label is on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_board: Option<TrelloId>,
    /// The name displayed for the label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The color of the label. Null means no color and the label will not be
    /// shown on the front of Cards.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<serde_json::Value>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_round_trip() {
        let label = Label {
            id: Some(TrelloId::new("lab1")),
            id_board: Some(TrelloId::new("board1")),
            name: Some("Bug".into()),
            color: Some(serde_json::json!("red")),
        };
        let json = serde_json::to_value(&label).unwrap();
        assert_eq!(json["idBoard"], "board1");
        let round: Label = serde_json::from_value(json).unwrap();
        assert_eq!(round, label);
    }

    #[test]
    fn label_all_none() {
        let label = Label {
            id: None,
            id_board: None,
            name: None,
            color: None,
        };
        let json = serde_json::to_value(&label).unwrap();
        assert_eq!(json, serde_json::json!({}));
    }
}
