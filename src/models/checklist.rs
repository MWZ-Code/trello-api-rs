//! Checklist and check item models.

use serde::{Deserialize, Serialize};
use super::TrelloId;

/// A Trello checklist.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Checklist {
    /// Checklist ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
}

/// A check item within a checklist.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckItem {
    /// The checklist this item belongs to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_checklist: Option<TrelloId>,
    /// State: "complete" or "incomplete".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// Check item ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
    /// Name of the check item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Name data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_data: Option<String>,
    /// Position.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pos: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checklist_round_trip() {
        let cl = Checklist {
            id: Some(TrelloId::new("cl1")),
        };
        let json = serde_json::to_value(&cl).unwrap();
        let round: Checklist = serde_json::from_value(json).unwrap();
        assert_eq!(round, cl);
    }

    #[test]
    fn check_item_round_trip() {
        let ci = CheckItem {
            id_checklist: Some(TrelloId::new("cl1")),
            state: Some("complete".into()),
            id: Some(TrelloId::new("ci1")),
            name: Some("Do the thing".into()),
            name_data: None,
            pos: Some("bottom".into()),
        };
        let json = serde_json::to_value(&ci).unwrap();
        assert_eq!(json["idChecklist"], "cl1");
        let round: CheckItem = serde_json::from_value(json).unwrap();
        assert_eq!(round, ci);
    }
}
