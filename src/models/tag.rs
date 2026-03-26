//! Tag model.

use serde::{Deserialize, Serialize};
use super::TrelloId;

/// A Trello tag (also known as a collection).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tag {
    /// Tag ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
    /// Tag name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tag_round_trip() {
        let tag = Tag {
            id: Some(TrelloId::new("tag1")),
            name: Some("Release".into()),
        };
        let json = serde_json::to_value(&tag).unwrap();
        let round: Tag = serde_json::from_value(json).unwrap();
        assert_eq!(round, tag);
    }
}
