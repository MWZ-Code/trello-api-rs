//! Newtype wrapper for Trello entity IDs.

use serde::{Deserialize, Serialize};
use std::fmt;

/// A Trello entity ID.
///
/// Wraps a `String` for type safety. In the Trello API, IDs are opaque strings
/// (typically 24-character hex). This newtype allows future validation without
/// changing call sites.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TrelloId(String);

impl TrelloId {
    /// Create a new `TrelloId` from a string.
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    /// Get the inner string value.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Consume and return the inner string.
    pub fn into_inner(self) -> String {
        self.0
    }
}

impl fmt::Display for TrelloId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<&str> for TrelloId {
    fn from(s: &str) -> Self {
        Self(s.to_owned())
    }
}

impl From<String> for TrelloId {
    fn from(s: String) -> Self {
        Self(s)
    }
}

impl AsRef<str> for TrelloId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serialize_to_json_string() {
        let id = TrelloId::new("abc123");
        let json = serde_json::to_string(&id).unwrap();
        assert_eq!(json, r#""abc123""#);
    }

    #[test]
    fn deserialize_from_json_string() {
        let id: TrelloId = serde_json::from_str(r#""abc123""#).unwrap();
        assert_eq!(id, TrelloId::new("abc123"));
    }

    #[test]
    fn from_str_ref() {
        let id: TrelloId = "abc123".into();
        assert_eq!(id.as_str(), "abc123");
    }

    #[test]
    fn from_string() {
        let id: TrelloId = String::from("abc123").into();
        assert_eq!(id.as_str(), "abc123");
    }

    #[test]
    fn display_outputs_inner() {
        let id = TrelloId::new("abc123");
        assert_eq!(format!("{}", id), "abc123");
    }

    #[test]
    fn round_trip() {
        let original = TrelloId::new("507f1f77bcf86cd799439011");
        let json = serde_json::to_string(&original).unwrap();
        let deserialized: TrelloId = serde_json::from_str(&json).unwrap();
        assert_eq!(original, deserialized);
    }

    #[test]
    fn into_inner() {
        let id = TrelloId::new("abc123");
        let inner: String = id.into_inner();
        assert_eq!(inner, "abc123");
    }
}
