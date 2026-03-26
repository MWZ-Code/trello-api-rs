//! Card-related models.

use serde::{Deserialize, Serialize};
use super::{Attachment, Limits, TrelloId};

/// Trello attachment counts by type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardBadgesTrello {
    /// Number of board attachments.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub board: Option<i64>,
    /// Number of card attachments.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card: Option<i64>,
}

/// Attachments by type in card badges.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardBadgesAttachmentsByType {
    /// Trello-specific attachment counts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trello: Option<CardBadgesTrello>,
}

/// Badge counts and status indicators for a card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardBadges {
    /// Attachments by type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachments_by_type: Option<CardBadgesAttachmentsByType>,
    /// Whether the card has location data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<bool>,
    /// Number of votes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub votes: Option<i64>,
    /// Whether the viewing member voted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewing_member_voted: Option<bool>,
    /// Whether subscribed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscribed: Option<bool>,
    /// FogBugz case.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fogbugz: Option<String>,
    /// Number of check items.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_items: Option<i64>,
    /// Number of checked items.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_items_checked: Option<i64>,
    /// Number of comments.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comments: Option<i64>,
    /// Number of attachments.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachments: Option<i64>,
    /// Whether the card has a description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<bool>,
    /// Due date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due: Option<String>,
    /// Whether the due date is complete.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due_complete: Option<bool>,
}

/// Description data with emoji support.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardDescData {
    /// Emoji data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji: Option<serde_json::Value>,
}

/// Card cover image/color settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardCover {
    /// Attachment ID for the cover.
    pub id_attachment: Option<TrelloId>,
    /// Cover color.
    pub color: Option<serde_json::Value>,
    /// ID of uploaded background.
    pub id_uploaded_background: Option<bool>,
    /// Cover size.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<String>,
    /// Cover brightness.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brightness: Option<String>,
    /// Plugin ID.
    pub id_plugin: Option<String>,
    /// Whether this is a template cover.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_template: Option<bool>,
}

/// A Trello card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    /// Card ID.
    pub id: TrelloId,
    /// Address for map view.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// Card attachments.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Vec<Attachment>>,
    /// Badge counts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub badges: Option<CardBadges>,
    /// Check item states.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_item_states: Option<Vec<serde_json::Value>>,
    /// Whether the card is archived.
    pub closed: bool,
    /// Coordinates for map view.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coordinates: Option<String>,
    /// Creation method.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creation_method: Option<String>,
    /// Date of last activity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_last_activity: Option<String>,
    /// Card description.
    pub desc: String,
    /// Description data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub desc_data: Option<CardDescData>,
    /// Due date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due: Option<String>,
    /// Due date reminder.
    pub due_reminder: Option<serde_json::Value>,
    /// Email address for the card.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Board ID.
    pub id_board: TrelloId,
    /// Checklist IDs.
    pub id_checklists: Vec<String>,
    /// Label IDs.
    pub id_labels: Vec<String>,
    /// List ID.
    pub id_list: TrelloId,
    /// Member IDs.
    pub id_members: Vec<String>,
    /// Voted member IDs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_members_voted: Option<Vec<String>>,
    /// Short numeric ID.
    pub id_short: i64,
    /// Cover attachment ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_attachment_cover: Option<TrelloId>,
    /// Labels on the card.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<serde_json::Value>>,
    /// Card limits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limits: Option<Limits>,
    /// Location name for map view.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location_name: Option<String>,
    /// Whether cover was manually set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manual_cover_attachment: Option<bool>,
    /// Card name.
    pub name: String,
    /// Position.
    pub pos: f64,
    /// Short link.
    pub short_link: String,
    /// Short URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_url: Option<String>,
    /// Whether subscribed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscribed: Option<bool>,
    /// Stickers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stickers: Option<Vec<serde_json::Value>>,
    /// Full URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Whether this is a template.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_template: Option<bool>,
    /// Cover settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover: Option<CardCover>,
    /// Card role.
    pub card_role: Option<serde_json::Value>,
    /// Whether the due date is complete.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due_complete: Option<bool>,
    /// Start date.
    pub start: Option<serde_json::Value>,
}

/// Response when a card is deleted.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeletedCard {
    /// Limits from the deleted card.
    pub limits: Limits,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_card() -> Card {
        Card {
            id: TrelloId::new("card1"),
            address: None,
            attachments: Some(vec![]),
            badges: None,
            check_item_states: None,
            closed: false,
            coordinates: None,
            creation_method: None,
            date_last_activity: None,
            desc: "A test card".into(),
            desc_data: None,
            due: None,
            due_reminder: None,
            email: None,
            id_board: TrelloId::new("board1"),
            id_checklists: vec![],
            id_labels: vec![],
            id_list: TrelloId::new("list1"),
            id_members: vec![],
            id_members_voted: None,
            id_short: 42,
            id_attachment_cover: None,
            labels: None,
            limits: None,
            location_name: None,
            manual_cover_attachment: None,
            name: "Test Card".into(),
            pos: 16384.0,
            short_link: "abc123".into(),
            short_url: None,
            subscribed: Some(false),
            stickers: Some(vec![]),
            url: None,
            is_template: Some(false),
            cover: None,
            card_role: None,
            due_complete: Some(false),
            start: None,
        }
    }

    #[test]
    fn card_round_trip() {
        let card = make_card();
        let json = serde_json::to_value(&card).unwrap();
        assert_eq!(json["idBoard"], "board1");
        assert_eq!(json["idList"], "list1");
        assert_eq!(json["idShort"], 42);
        let round: Card = serde_json::from_value(json).unwrap();
        assert_eq!(round, card);
    }

    #[test]
    fn card_null_due_reminder() {
        let card = make_card();
        let json = serde_json::to_value(&card).unwrap();
        assert_eq!(json["dueReminder"], serde_json::Value::Null);
    }

    #[test]
    fn card_with_cover_null_fields() {
        let mut card = make_card();
        card.cover = Some(CardCover {
            id_attachment: None,
            color: None,
            id_uploaded_background: None,
            size: None,
            brightness: None,
            id_plugin: None,
            is_template: None,
        });
        let json = serde_json::to_value(&card).unwrap();
        assert_eq!(json["cover"]["idAttachment"], serde_json::Value::Null);
        let round: Card = serde_json::from_value(json).unwrap();
        assert_eq!(round, card);
    }

    #[test]
    fn deleted_card_round_trip() {
        let dc = DeletedCard {
            limits: Limits { attachments: None },
        };
        let json = serde_json::to_value(&dc).unwrap();
        let round: DeletedCard = serde_json::from_value(json).unwrap();
        assert_eq!(round, dc);
    }
}
