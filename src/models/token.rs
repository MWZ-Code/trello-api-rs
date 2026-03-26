//! Token models.

use serde::{Deserialize, Serialize};
use super::TrelloId;

/// A token permission entry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenPermission {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub write: Option<bool>,
}

/// A Trello API token.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Token {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identifier: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_member: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_created: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_expires: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permissions: Option<Vec<TokenPermission>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_with_permissions() {
        let t = Token {
            id: Some(TrelloId::new("tok1")),
            identifier: Some("My App".into()),
            id_member: Some(TrelloId::new("mem1")),
            date_created: Some("2024-01-01T00:00:00.000Z".into()),
            date_expires: None,
            permissions: Some(vec![TokenPermission {
                id_model: Some("*".into()),
                model_type: Some("*".into()),
                read: Some(true),
                write: Some(true),
            }]),
        };
        let json = serde_json::to_value(&t).unwrap();
        assert_eq!(json["permissions"][0]["read"], true);
        let round: Token = serde_json::from_value(json).unwrap();
        assert_eq!(round, t);
    }
}
