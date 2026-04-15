//! Attachment model.

use serde::{Deserialize, Serialize};
use super::{Limits, Preview, TrelloId};

/// A file or URL attachment on a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Attachment {
    /// Attachment ID.
    pub id: TrelloId,
    /// File size in bytes. Null for URL attachments.
    pub bytes: Option<i64>,
    /// Date the attachment was added.
    pub date: String,
    /// Edge color of the attachment image.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edge_color: Option<serde_json::Value>,
    /// ID of the member who added the attachment.
    pub id_member: TrelloId,
    /// Whether this is an uploaded file.
    #[serde(default)]
    pub is_upload: bool,
    /// MIME type of the attachment. Null for some URL attachments.
    #[serde(default)]
    pub mime_type: Option<String>,
    /// Display name of the attachment.
    #[serde(default)]
    pub name: String,
    /// Preview images at various sizes.
    #[serde(default)]
    pub previews: Vec<Preview>,
    /// URL of the attachment.
    #[serde(default)]
    pub url: String,
    /// Position.
    #[serde(default)]
    pub pos: f64,
    /// Original file name. Null for URL attachments.
    #[serde(default)]
    pub file_name: Option<String>,
    /// Limits for this attachment.
    #[serde(default)]
    pub limits: Option<Limits>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_attachment() -> Attachment {
        Attachment {
            id: TrelloId::new("att1"),
            bytes: Some(2048),
            date: "2024-01-15T10:30:00.000Z".into(),
            edge_color: Some(serde_json::json!("#ff0000")),
            id_member: TrelloId::new("mem1"),
            is_upload: true,
            mime_type: Some("image/png".into()),
            name: "screenshot.png".into(),
            previews: vec![],
            url: "https://trello.com/att1.png".into(),
            pos: 16384.0,
            file_name: Some("screenshot.png".into()),
            limits: Some(Limits { attachments: None }),
        }
    }

    #[test]
    fn attachment_round_trip() {
        let att = make_attachment();
        let json = serde_json::to_value(&att).unwrap();
        assert_eq!(json["idMember"], "mem1");
        assert_eq!(json["isUpload"], true);
        assert_eq!(json["mimeType"], "image/png");
        let round: Attachment = serde_json::from_value(json).unwrap();
        assert_eq!(round, att);
    }

    #[test]
    fn attachment_null_bytes_and_filename() {
        let mut att = make_attachment();
        att.bytes = None;
        att.file_name = None;
        let json = serde_json::to_value(&att).unwrap();
        assert_eq!(json["bytes"], serde_json::Value::Null);
        assert_eq!(json["fileName"], serde_json::Value::Null);
        let round: Attachment = serde_json::from_value(json).unwrap();
        assert_eq!(round.bytes, None);
        assert_eq!(round.file_name, None);
    }

    #[test]
    fn attachment_empty_previews() {
        let att = make_attachment();
        let json = serde_json::to_value(&att).unwrap();
        assert_eq!(json["previews"], serde_json::json!([]));
    }
}
