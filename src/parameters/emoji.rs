//! Parameters for Emoji API endpoints.

use serde::{Deserialize, Serialize};

/// Get available emoji.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Emoji {
    /// The locale to return emoji descriptions and names in.
    /// Defaults to the logged in member's locale.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    /// `true` to return spritesheet URLs in the response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sprite_sheets: Option<bool>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emoji_default_serializes_empty() {
        let params = Emoji::default();
        let json = serde_json::to_value(&params).unwrap();
        let obj = json.as_object().unwrap();
        assert!(obj.is_empty());
    }

    #[test]
    fn emoji_camel_case() {
        let params = Emoji {
            locale: Some("en".into()),
            sprite_sheets: Some(true),
        };
        let json = serde_json::to_value(&params).unwrap();
        assert_eq!(json["locale"], "en");
        assert_eq!(json["spriteSheets"], true);
    }
}
