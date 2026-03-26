//! Export model.

use serde::{Deserialize, Serialize};
use super::TrelloId;

/// Export status.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportStatus {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attempts: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finished: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stage: Option<String>,
}

/// An organization data export.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Export {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ExportStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub export_url: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_with_status() {
        let e = Export {
            id: Some(TrelloId::new("exp1")),
            status: Some(ExportStatus {
                attempts: Some(1),
                finished: Some(true),
                stage: Some("done".into()),
            }),
            started_at: Some("2024-01-01T00:00:00Z".into()),
            size: Some("1024".into()),
            export_url: Some("https://trello.com/exports/exp1".into()),
        };
        let json = serde_json::to_value(&e).unwrap();
        assert_eq!(json["status"]["finished"], true);
        let round: Export = serde_json::from_value(json).unwrap();
        assert_eq!(round, e);
    }
}
