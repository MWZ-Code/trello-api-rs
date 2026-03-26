//! Webhook model.

use serde::{Deserialize, Serialize};
use super::TrelloId;

/// A Trello webhook.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Webhook {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_model: Option<TrelloId>,
    #[serde(rename = "callbackURL", skip_serializing_if = "Option::is_none")]
    pub callback_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub consecutive_failures: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_consecutive_fail_date: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn webhook_round_trip() {
        let w = Webhook {
            id: Some(TrelloId::new("wh1")),
            description: Some("My webhook".into()),
            id_model: Some(TrelloId::new("board1")),
            callback_url: Some("https://example.com/webhook".into()),
            active: Some(true),
            consecutive_failures: Some(0),
            first_consecutive_fail_date: None,
        };
        let json = serde_json::to_value(&w).unwrap();
        assert_eq!(json["callbackURL"], "https://example.com/webhook");
        let round: Webhook = serde_json::from_value(json).unwrap();
        assert_eq!(round, w);
    }
}
