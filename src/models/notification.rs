//! Notification model.

use serde::{Deserialize, Serialize};
use super::{Board, Card, TrelloId};

/// A Trello notification.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Notification {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unread: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_read: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card: Option<Box<Card>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub board: Option<Box<Board>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_member_creator: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_action: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reactions: Option<Vec<serde_json::Value>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notification_round_trip() {
        let n = Notification {
            id: Some("notif1".into()),
            unread: Some(true),
            r#type: Some("mentionedOnCard".into()),
            date: None, date_read: None, data: None,
            card: None, board: None,
            id_member_creator: Some(TrelloId::new("mem1")),
            id_action: None, reactions: None,
        };
        let json = serde_json::to_value(&n).unwrap();
        let round: Notification = serde_json::from_value(json).unwrap();
        assert_eq!(round, n);
    }
}
