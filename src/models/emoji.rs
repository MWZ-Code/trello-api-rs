//! Emoji model.

use serde::{Deserialize, Serialize};

/// A single emoji entry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EmojiEntry {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unified: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub native: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_names: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub texts: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sheet_x: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sheet_y: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tts: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keywords: Option<Vec<String>>,
}

/// Emoji API response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Emoji {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trello: Option<Vec<EmojiEntry>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emoji_with_entries() {
        let e = Emoji {
            trello: Some(vec![EmojiEntry {
                unified: Some("1F600".into()),
                name: Some("GRINNING FACE".into()),
                native: Some("\u{1F600}".into()),
                short_name: Some("grinning".into()),
                short_names: Some(vec!["grinning".into()]),
                text: None, texts: None,
                category: Some("Smileys & People".into()),
                sheet_x: Some(1), sheet_y: Some(2),
                tts: Some("grinning face".into()),
                keywords: Some(vec!["face".into(), "smile".into()]),
            }]),
        };
        let json = serde_json::to_value(&e).unwrap();
        assert_eq!(json["trello"][0]["unified"], "1F600");
        let round: Emoji = serde_json::from_value(json).unwrap();
        assert_eq!(round, e);
    }
}
