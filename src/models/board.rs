//! Board-related models.

use serde::{Deserialize, Serialize};
use super::{Limits, Preferences, TrelloId};
use super::common::deserialize_option_i64_from_string;

/// A board background.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoardBackground {
    /// Background ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
}

/// Board star (favorite).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoardStars {
    /// Star ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
    /// The board that is starred.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_board: Option<TrelloId>,
    /// Position of the star.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pos: Option<f64>,
}

/// Label names on a board, keyed by color.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoardLabelNames {
    /// Green label name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub green: Option<String>,
    /// Yellow label name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub yellow: Option<String>,
    /// Orange label name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub orange: Option<String>,
    /// Red label name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub red: Option<String>,
    /// Purple label name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purple: Option<String>,
    /// Blue label name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blue: Option<String>,
    /// Sky label name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sky: Option<String>,
    /// Lime label name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lime: Option<String>,
    /// Pink label name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pink: Option<String>,
    /// Black label name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub black: Option<String>,
}

/// A Trello board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Board {
    /// Board ID.
    pub id: TrelloId,
    /// The name of the board.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Board description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub desc: Option<String>,
    /// Board description data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub desc_data: Option<String>,
    /// Whether the board is closed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub closed: Option<bool>,
    /// ID of the member who created the board.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_member_creator: Option<TrelloId>,
    /// ID of the organization the board belongs to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_organization: Option<TrelloId>,
    /// Whether the board is pinned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pinned: Option<bool>,
    /// Full URL of the board.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Short URL of the board.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_url: Option<String>,
    /// Board preferences.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefs: Option<Preferences>,
    /// Label names by color.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label_names: Option<BoardLabelNames>,
    /// Board limits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limits: Option<Limits>,
    /// Whether the board is starred.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub starred: Option<bool>,
    /// Board memberships.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memberships: Option<Vec<serde_json::Value>>,
    /// Short link.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_link: Option<String>,
    /// Whether the current member is subscribed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscribed: Option<bool>,
    /// Power-ups.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power_ups: Option<Vec<serde_json::Value>>,
    /// Date of last activity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_last_activity: Option<String>,
    /// Date of last view.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_last_view: Option<String>,
    /// Tags.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_tags: Option<Vec<String>>,
    /// Date plugin was disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_plugin_disable: Option<String>,
    /// Creation method.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creation_method: Option<String>,
    /// Update index.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "deserialize_option_i64_from_string")]
    pub ix_update: Option<i64>,
    /// Template gallery.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_gallery: Option<String>,
    /// Whether the board is enterprise-owned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enterprise_owned: Option<bool>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn board_background_round_trip() {
        let bg = BoardBackground {
            id: Some(TrelloId::new("bg1")),
        };
        let json = serde_json::to_value(&bg).unwrap();
        let round: BoardBackground = serde_json::from_value(json).unwrap();
        assert_eq!(round, bg);
    }

    #[test]
    fn board_with_only_id() {
        let board: Board = serde_json::from_str(r#"{"id":"b1"}"#).unwrap();
        assert_eq!(board.id, TrelloId::new("b1"));
        assert!(board.name.is_none());
    }

    #[test]
    fn board_with_label_names() {
        let board = Board {
            id: TrelloId::new("b1"),
            name: Some("Test".into()),
            label_names: Some(BoardLabelNames {
                green: Some("Feature".into()),
                red: Some("Bug".into()),
                yellow: None,
                orange: None,
                purple: None,
                blue: None,
                sky: None,
                lime: None,
                pink: None,
                black: None,
            }),
            desc: None, desc_data: None, closed: None, id_member_creator: None,
            id_organization: None, pinned: None, url: None, short_url: None,
            prefs: None, limits: None, starred: None, memberships: None,
            short_link: None, subscribed: None, power_ups: None,
            date_last_activity: None, date_last_view: None, id_tags: None,
            date_plugin_disable: None, creation_method: None, ix_update: None,
            template_gallery: None, enterprise_owned: None,
        };
        let json = serde_json::to_value(&board).unwrap();
        assert_eq!(json["labelNames"]["green"], "Feature");
        let round: Board = serde_json::from_value(json).unwrap();
        assert_eq!(round, board);
    }

    #[test]
    fn board_stars_round_trip() {
        let stars = BoardStars {
            id: Some(TrelloId::new("star1")),
            id_board: Some(TrelloId::new("board1")),
            pos: Some(1024.0),
        };
        let json = serde_json::to_value(&stars).unwrap();
        assert_eq!(json["idBoard"], "board1");
        let round: BoardStars = serde_json::from_value(json).unwrap();
        assert_eq!(round, stars);
    }
}
