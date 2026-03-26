//! Parameters for Notification API endpoints.

use serde::{Deserialize, Serialize};

/// Get a specific notification.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetNotification {
    /// Path parameter: The ID of the notification.
    pub id: String,
    /// Whether to include the board object.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub board: Option<bool>,
    /// `all` or a comma-separated list of board fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub board_fields: Option<serde_json::Value>,
    /// Whether to include the card object.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card: Option<bool>,
    /// `all` or a comma-separated list of card fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_fields: Option<serde_json::Value>,
    /// Whether to include the display object with the results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<bool>,
    /// Whether to include the entities object with the results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entities: Option<bool>,
    /// `all` or a comma-separated list of notification fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<serde_json::Value>,
    /// Whether to include the list object.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list: Option<bool>,
    /// Whether to include the member object.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<bool>,
    /// `all` or a comma-separated list of member fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_fields: Option<serde_json::Value>,
    /// Whether to include the member object of the creator.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_creator: Option<bool>,
    /// `all` or a comma-separated list of member fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_creator_fields: Option<serde_json::Value>,
    /// Whether to include the organization object.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization: Option<bool>,
    /// `all` or a comma-separated list of organization fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_fields: Option<serde_json::Value>,
}

/// Get the board for a notification.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetNotificationBoard {
    /// Path parameter: The ID of the notification.
    pub id: String,
    /// `all` or a comma-separated list of board fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<serde_json::Value>,
}

/// Get the card for a notification.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetNotificationCard {
    /// Path parameter: The ID of the notification.
    pub id: String,
    /// `all` or a comma-separated list of card fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<serde_json::Value>,
}

/// Get a specific field of a notification.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetNotificationField {
    /// Path parameter: The ID of the notification.
    pub id: String,
    /// Path parameter: A notification field.
    pub field: String,
}

/// Get the list for a notification.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetNotificationList {
    /// Path parameter: The ID of the notification.
    pub id: String,
    /// `all` or a comma-separated list of list fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<serde_json::Value>,
}

/// Get the member for a notification.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetNotificationMember {
    /// Path parameter: The ID of the notification.
    pub id: String,
    /// `all` or a comma-separated list of member fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<serde_json::Value>,
}

/// Get the member creator for a notification.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetNotificationMemberCreator {
    /// Path parameter: The ID of the notification.
    pub id: String,
    /// `all` or a comma-separated list of member fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<serde_json::Value>,
}

/// Get the organization for a notification.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetNotificationOrganization {
    /// Path parameter: The ID of the notification.
    pub id: String,
    /// `all` or a comma-separated list of organization fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<serde_json::Value>,
}

/// Mark all notifications as read.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarkAllNotificationsAsRead {
    /// Whether to mark as read or unread (defaults to `true`, marking as read).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read: Option<bool>,
    /// A comma-separated list of notification IDs to change the read state for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ids: Option<Vec<String>>,
}

/// Mark a card's notifications as read.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarkCardNotificationAsRead {
    /// Path parameter: The ID of the Card.
    pub id: String,
}

/// Update a notification.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateNotification {
    /// Path parameter: The ID of the notification.
    pub id: String,
    /// Whether the notification should be marked as read or not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unread: Option<bool>,
}

/// Update a notification's read status.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateNotificationReadStatus {
    /// Path parameter: The ID of the notification.
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_notification_optional_fields_skipped() {
        let params = GetNotification {
            id: "notif1".into(),
            board: None,
            board_fields: None,
            card: None,
            card_fields: None,
            display: None,
            entities: None,
            fields: None,
            list: None,
            member: None,
            member_fields: None,
            member_creator: None,
            member_creator_fields: None,
            organization: None,
            organization_fields: None,
        };
        let json = serde_json::to_value(&params).unwrap();
        let obj = json.as_object().unwrap();
        assert_eq!(obj.len(), 1);
        assert_eq!(json["id"], "notif1");
    }

    #[test]
    fn mark_all_notifications_as_read_serializes() {
        let params = MarkAllNotificationsAsRead {
            read: Some(true),
            ids: Some(vec!["id1".into(), "id2".into()]),
        };
        let json = serde_json::to_value(&params).unwrap();
        assert_eq!(json["read"], true);
        assert_eq!(json["ids"], serde_json::json!(["id1", "id2"]));
    }
}
