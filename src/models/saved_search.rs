//! Saved search model.

use serde::{Deserialize, Serialize};
use super::TrelloId;

/// A saved search for a member.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedSearch {
    /// Saved search ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
    /// Name of the saved search.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The search query.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    /// Position. Can be a string or number in the API.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pos: Option<serde_json::Value>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_search_pos_string() {
        let ss: SavedSearch = serde_json::from_str(
            r#"{"id":"ss1","name":"test","query":"label:bug","pos":"top"}"#,
        )
        .unwrap();
        assert_eq!(ss.pos.unwrap(), serde_json::json!("top"));
    }

    #[test]
    fn saved_search_pos_number() {
        let ss: SavedSearch = serde_json::from_str(
            r#"{"id":"ss1","name":"test","query":"label:bug","pos":42.5}"#,
        )
        .unwrap();
        assert_eq!(ss.pos.unwrap(), serde_json::json!(42.5));
    }
}
