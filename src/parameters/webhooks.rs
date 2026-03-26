//! Parameters for Webhooks API endpoints.

use serde::{Deserialize, Serialize};

/// Create a webhook.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateWebhook {
    /// A string with a length from 0 to 16384.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// A valid URL that is reachable with a HEAD and POST request.
    #[serde(rename = "callbackURL")]
    pub callback_url: String,
    /// ID of the model to be monitored.
    pub id_model: String,
    /// Determines whether the webhook is active and sending POST requests.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
}

/// Get a webhook by ID.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetWebhook {
    /// Path parameter: ID of the webhook to retrieve.
    pub id: String,
}

/// Update a webhook.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateWebhook {
    /// Path parameter: ID of the webhook to update.
    pub id: String,
    /// A string with a length from 0 to 16384.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// A valid URL that is reachable with a HEAD and POST request.
    #[serde(rename = "callbackURL")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub callback_url: Option<String>,
    /// ID of the model to be monitored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_model: Option<String>,
    /// Determines whether the webhook is active and sending POST requests.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
}

/// Delete a webhook.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteWebhook {
    /// Path parameter: ID of the webhook to delete.
    pub id: String,
}

/// Get a specific field of a webhook.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetWebhookField {
    /// Path parameter: ID of the webhook.
    pub id: String,
    /// Path parameter: Field to retrieve. One of: `active`, `callbackURL`, `description`, `idModel`.
    pub field: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_webhook_callback_url_rename() {
        let params = CreateWebhook {
            description: None,
            callback_url: "https://example.com/hook".into(),
            id_model: "board1".into(),
            active: Some(true),
        };
        let json = serde_json::to_value(&params).unwrap();
        assert_eq!(json["callbackURL"], "https://example.com/hook");
        assert_eq!(json["idModel"], "board1");
        assert_eq!(json["active"], true);
        assert!(json.get("description").is_none());
    }

    #[test]
    fn update_webhook_optional_fields_skipped() {
        let params = UpdateWebhook {
            id: "wh1".into(),
            description: None,
            callback_url: None,
            id_model: None,
            active: None,
        };
        let json = serde_json::to_value(&params).unwrap();
        let obj = json.as_object().unwrap();
        assert_eq!(obj.len(), 1);
        assert_eq!(json["id"], "wh1");
    }
}
