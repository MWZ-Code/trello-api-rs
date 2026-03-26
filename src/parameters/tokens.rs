//! Parameters for Tokens API endpoints.

use serde::{Deserialize, Serialize};

/// Get information about a token.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetToken {
    /// Path parameter: The token value.
    pub token: String,
    /// `all` or a comma-separated list of `dateCreated`, `dateExpires`, `idMember`, `identifier`, `permissions`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
    /// Determines whether to include webhooks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhooks: Option<bool>,
}

/// Delete a token.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteToken {
    /// Path parameter: The token value.
    pub token: String,
}

/// Get the member associated with a token.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetTokenMember {
    /// Path parameter: The token value.
    pub token: String,
    /// `all` or a comma-separated list of valid fields for Member Object.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
}

/// Get webhooks for a token.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetTokenWebhooks {
    /// Path parameter: The token value.
    pub token: String,
}

/// Create a webhook for a token.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTokenWebhooks {
    /// Path parameter: The token value.
    pub token: String,
    /// A description to be displayed when retrieving information about the webhook.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The URL that the webhook should POST information to.
    #[serde(rename = "callbackURL")]
    pub callback_url: String,
    /// ID of the object to create a webhook on.
    pub id_model: String,
}

/// Get a specific webhook for a token.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetTokenWebhook {
    /// Path parameter: The token value.
    pub token: String,
    /// Path parameter: ID of the webhook to retrieve.
    pub id_webhook: String,
}

/// Update a webhook for a token.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateTokenWebhook {
    /// Path parameter: ID of the webhook to update.
    pub id_webhook: String,
    /// Path parameter: The token value.
    pub token: String,
    /// A description to be displayed when retrieving information about the webhook.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The URL that the webhook should POST information to.
    #[serde(rename = "callbackURL")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub callback_url: Option<String>,
    /// ID of the object that the webhook is on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_model: Option<String>,
}

/// Delete a webhook for a token.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteTokenWebhook {
    /// Path parameter: The token value.
    pub token: String,
    /// Path parameter: ID of the webhook to delete.
    pub id_webhook: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_token_optional_fields_skipped() {
        let params = GetToken {
            token: "tok123".into(),
            fields: None,
            webhooks: None,
        };
        let json = serde_json::to_value(&params).unwrap();
        let obj = json.as_object().unwrap();
        assert_eq!(obj.len(), 1);
        assert_eq!(json["token"], "tok123");
    }

    #[test]
    fn create_token_webhooks_callback_url_rename() {
        let params = CreateTokenWebhooks {
            token: "tok123".into(),
            description: Some("My webhook".into()),
            callback_url: "https://example.com/webhook".into(),
            id_model: "model1".into(),
        };
        let json = serde_json::to_value(&params).unwrap();
        assert_eq!(json["callbackURL"], "https://example.com/webhook");
        assert_eq!(json["idModel"], "model1");
        assert_eq!(json["description"], "My webhook");
    }
}
