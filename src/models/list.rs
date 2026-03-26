//! List model.

use serde::{Deserialize, Serialize};
use super::{Limits, TrelloId};

/// A Trello list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct List {
    /// List ID.
    pub id: TrelloId,
    /// The name of the list.
    pub name: String,
    /// Whether the list is archived.
    pub closed: bool,
    /// Position.
    pub pos: f64,
    /// Soft limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub soft_limit: Option<String>,
    /// Board ID this list belongs to.
    pub id_board: String,
    /// Whether subscribed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscribed: Option<bool>,
    /// List limits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limits: Option<Limits>,
}

/// Deprecated alias for [`List`].
pub type TrelloList = List;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_round_trip() {
        let list = List {
            id: TrelloId::new("list1"),
            name: "To Do".into(),
            closed: false,
            pos: 16384.0,
            soft_limit: None,
            id_board: "board1".into(),
            subscribed: None,
            limits: None,
        };
        let json = serde_json::to_value(&list).unwrap();
        assert_eq!(json["idBoard"], "board1");
        let round: List = serde_json::from_value(json).unwrap();
        assert_eq!(round, list);
    }

    #[test]
    fn list_with_optional_fields() {
        let list = List {
            id: TrelloId::new("list1"),
            name: "Done".into(),
            closed: true,
            pos: 32768.0,
            soft_limit: Some("50".into()),
            id_board: "board1".into(),
            subscribed: Some(true),
            limits: Some(Limits { attachments: None }),
        };
        let json = serde_json::to_value(&list).unwrap();
        assert_eq!(json["softLimit"], "50");
        let round: List = serde_json::from_value(json).unwrap();
        assert_eq!(round, list);
    }
}
