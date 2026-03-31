//! Common types shared across multiple models.

use serde::{Deserialize, Deserializer, Serialize};
use super::TrelloId;

/// Deserialize a value that may be either a JSON number or a string-encoded number.
/// Handles Trello API fields like `ixUpdate` that are returned as `"69"` instead of `69`.
pub(crate) fn deserialize_option_i64_from_string<'de, D>(deserializer: D) -> Result<Option<i64>, D::Error>
where
    D: Deserializer<'de>,
{
    use serde::de;

    #[derive(Deserialize)]
    #[serde(untagged)]
    enum StringOrInt {
        Int(i64),
        Str(String),
        Null,
    }

    match StringOrInt::deserialize(deserializer)? {
        StringOrInt::Int(v) => Ok(Some(v)),
        StringOrInt::Str(s) => s.parse::<i64>().map(Some).map_err(de::Error::custom),
        StringOrInt::Null => Ok(None),
    }
}

/// A single limits threshold object.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LimitsObject {
    /// Limit status string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// The value at which the limit disables the feature.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_at: Option<i64>,
    /// The value at which a warning is shown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warn_at: Option<i64>,
}

/// Attachment limits container.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LimitsAttachments {
    /// Per-board attachment limits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub per_board: Option<LimitsObject>,
}

/// Limits on attachments per board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Limits {
    /// Attachment limits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachments: Option<LimitsAttachments>,
}

/// Image descriptor used in board backgrounds and preferences.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageDescriptor {
    /// The width of the image.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<i64>,
    /// The height of the image.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<i64>,
    /// The URL of the image.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Board/organization preferences.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Preferences {
    /// Associated domain for the organization.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub associated_domain: Option<String>,
    /// Attachment restrictions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachment_restrictions: Option<String>,
    /// Background ID or color.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<TrelloId>,
    /// Bottom color of the background.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background_bottom_color: Option<String>,
    /// Brightness of the background.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background_brightness: Option<String>,
    /// Background image URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background_image: Option<String>,
    /// Scaled background images.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background_image_scaled: Option<Vec<ImageDescriptor>>,
    /// Whether the background is tiled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background_tile: Option<bool>,
    /// Top color of the background.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background_top_color: Option<String>,
    /// Whether the calendar feed is enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calendar_feed_enabled: Option<bool>,
    /// Whether the board can be an enterprise board.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_be_enterprise: Option<bool>,
    /// Whether the board can be an organization board.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_be_org: Option<bool>,
    /// Whether the board can be private.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_be_private: Option<bool>,
    /// Whether the board can be public.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_be_public: Option<bool>,
    /// Whether invitations are allowed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_invite: Option<bool>,
    /// Card aging configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_aging: Option<serde_json::Value>,
    /// Whether card covers are enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_covers: Option<bool>,
    /// Comment permission level.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comments: Option<String>,
    /// Whether external members are disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_members_disabled: Option<bool>,
    /// Google Apps version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub google_apps_version: Option<i64>,
    /// Whether votes are hidden.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hide_votes: Option<bool>,
    /// Invitation settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invitations: Option<serde_json::Value>,
    /// Whether this is a template.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_template: Option<bool>,
    /// Organization invite restrictions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub org_invite_restrict: Option<Vec<String>>,
    /// Permission level.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permission_level: Option<String>,
    /// Whether self-join is enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub self_join: Option<bool>,
    /// Voting permission level.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voting: Option<String>,
}

/// Preview image for attachments.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Preview {
    /// Preview ID.
    pub id: String,
    /// Internal ID.
    #[serde(rename = "_id")]
    pub underscore_id: String,
    /// Whether the image is scaled.
    pub scaled: bool,
    /// URL of the preview image.
    pub url: String,
    /// Size in bytes.
    pub bytes: i64,
    /// Image height.
    pub height: i64,
    /// Image width.
    pub width: i64,
}

/// Trello API error response body.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApiErrorBody {
    /// Error code.
    pub code: String,
    /// Error message.
    pub message: String,
}

/// Custom field value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CFValue {
    /// Number stored as string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
}

// -- Marker types: empty interfaces from TrelloJS preserved for API compat --

/// Action fields filter.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ActionFields {}

/// Attachment fields filter.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AttachmentFields {}

/// Board fields filter.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BoardFields {}

/// Card aging configuration.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CardAging {}

/// Card fields filter.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CardFields {}

/// Color type. In the Trello API, colors are string values like "green", "yellow", etc.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Color {}

/// List fields filter.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ListFields {}

/// Member fields filter.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MemberFields {}

/// Notification fields filter.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct NotificationFields {}

/// Organization fields filter.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct OrganizationFields {}

/// Token fields filter.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TokenFields {}

/// View filter.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ViewFilter {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limits_object_round_trip_all_fields() {
        let lo = LimitsObject {
            status: Some("ok".into()),
            disable_at: Some(36000),
            warn_at: Some(32400),
        };
        let json = serde_json::to_value(&lo).unwrap();
        assert_eq!(json["status"], "ok");
        assert_eq!(json["disableAt"], 36000);
        assert_eq!(json["warnAt"], 32400);
        let round: LimitsObject = serde_json::from_value(json).unwrap();
        assert_eq!(round, lo);
    }

    #[test]
    fn limits_object_none_fields_serialize_empty() {
        let lo = LimitsObject {
            status: None,
            disable_at: None,
            warn_at: None,
        };
        let json = serde_json::to_value(&lo).unwrap();
        assert_eq!(json, serde_json::json!({}));
    }

    #[test]
    fn limits_nesting() {
        let limits = Limits {
            attachments: Some(LimitsAttachments {
                per_board: Some(LimitsObject {
                    status: Some("ok".into()),
                    disable_at: Some(36000),
                    warn_at: None,
                }),
            }),
        };
        let json = serde_json::to_value(&limits).unwrap();
        assert_eq!(json["attachments"]["perBoard"]["status"], "ok");
        let round: Limits = serde_json::from_value(json).unwrap();
        assert_eq!(round, limits);
    }

    #[test]
    fn preview_id_rename() {
        let p = Preview {
            id: "prev1".into(),
            underscore_id: "prev1".into(),
            scaled: true,
            url: "https://example.com/img.png".into(),
            bytes: 1024,
            height: 100,
            width: 200,
        };
        let json = serde_json::to_value(&p).unwrap();
        // Must serialize as "_id", not "underscoreId"
        assert!(json.get("_id").is_some());
        assert!(json.get("underscoreId").is_none());
        assert!(json.get("underscore_id").is_none());
        let round: Preview = serde_json::from_value(json).unwrap();
        assert_eq!(round, p);
    }

    #[test]
    fn preferences_skip_none_fields() {
        let prefs = Preferences {
            permission_level: Some("private".into()),
            card_covers: Some(true),
            associated_domain: None,
            attachment_restrictions: None,
            background: None,
            background_bottom_color: None,
            background_brightness: None,
            background_image: None,
            background_image_scaled: None,
            background_tile: None,
            background_top_color: None,
            calendar_feed_enabled: None,
            can_be_enterprise: None,
            can_be_org: None,
            can_be_private: None,
            can_be_public: None,
            can_invite: None,
            card_aging: None,
            comments: None,
            external_members_disabled: None,
            google_apps_version: None,
            hide_votes: None,
            invitations: None,
            is_template: None,
            org_invite_restrict: None,
            self_join: None,
            voting: None,
        };
        let json = serde_json::to_value(&prefs).unwrap();
        let obj = json.as_object().unwrap();
        // Only 2 fields should be present
        assert_eq!(obj.len(), 2);
        assert_eq!(json["permissionLevel"], "private");
        assert_eq!(json["cardCovers"], true);
    }

    #[test]
    fn api_error_body_requires_both_fields() {
        let result: Result<ApiErrorBody, _> =
            serde_json::from_str(r#"{"code": "NOT_FOUND"}"#);
        assert!(result.is_err());

        let result: Result<ApiErrorBody, _> =
            serde_json::from_str(r#"{"message": "not found"}"#);
        assert!(result.is_err());

        let body: ApiErrorBody =
            serde_json::from_str(r#"{"code": "NOT_FOUND", "message": "not found"}"#).unwrap();
        assert_eq!(body.code, "NOT_FOUND");
    }

    #[test]
    fn empty_marker_types_serialize_to_empty_object() {
        assert_eq!(serde_json::to_value(&ActionFields {}).unwrap(), serde_json::json!({}));
        assert_eq!(serde_json::to_value(&Color {}).unwrap(), serde_json::json!({}));
        assert_eq!(serde_json::to_value(&ViewFilter {}).unwrap(), serde_json::json!({}));
    }
}
