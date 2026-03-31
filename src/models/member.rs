//! Member-related models.

use serde::{Deserialize, Serialize};
use super::{LimitsObject, TrelloId};

/// A board/organization membership.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Memberships {
    /// Membership ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
}

/// Timezone info in member preferences.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemberPrefsTimezoneInfo {
    /// Current offset in minutes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset_current: Option<i64>,
    /// Current timezone name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone_current: Option<String>,
    /// Next offset in minutes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset_next: Option<i64>,
    /// Date of next timezone change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_next: Option<String>,
    /// Next timezone name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone_next: Option<String>,
}

/// Privacy settings in member preferences.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemberPrefsPrivacy {
    /// Full name visibility.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_name: Option<String>,
    /// Avatar visibility.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
}

/// Two-factor auth settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemberPrefsTwoFactor {
    /// Whether 2FA is enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// Whether new backup codes are needed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub needs_new_backups: Option<bool>,
}

/// Member preferences.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemberPrefs {
    /// Timezone info.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone_info: Option<MemberPrefsTimezoneInfo>,
    /// Privacy settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub privacy: Option<MemberPrefsPrivacy>,
    /// Whether to send summary emails.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_summaries: Option<bool>,
    /// Minutes between summary emails.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minutes_between_summaries: Option<i64>,
    /// Minutes before deadline to notify.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minutes_before_deadline_to_notify: Option<i64>,
    /// Whether color blind mode is enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_blind: Option<bool>,
    /// Locale.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    /// Timezone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    /// Two-factor auth settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub two_factor: Option<MemberPrefsTwoFactor>,
}

/// Bio data with emoji.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemberBioData {
    /// Emoji data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji: Option<serde_json::Value>,
}

/// Marketing opt-in info.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemberMarketingOptIn {
    /// Whether opted in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opted_in: Option<bool>,
    /// Opt-in date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
}

/// Dismissed message info.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemberMessagesDismissed {
    /// Message name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Dismiss count.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<String>,
    /// Last dismissed date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_dismissed: Option<String>,
    /// Message ID. Note: uppercase I in source.
    #[serde(rename = "Id", skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
}

/// A Trello member.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Member {
    /// Member ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
    /// Whether activity is blocked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity_blocked: Option<bool>,
    /// Avatar hash.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar_hash: Option<String>,
    /// Avatar URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar_url: Option<String>,
    /// Bio text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bio: Option<String>,
    /// Bio data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bio_data: Option<MemberBioData>,
    /// Whether the member is confirmed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirmed: Option<bool>,
    /// Full name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_name: Option<String>,
    /// Enterprise ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_enterprise: Option<TrelloId>,
    /// Deactivated enterprise IDs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_enterprises_deactivated: Option<Vec<String>>,
    /// Referrer member ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_member_referrer: Option<TrelloId>,
    /// Premium org admin IDs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_prem_orgs_admin: Option<Vec<TrelloId>>,
    /// Initials.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initials: Option<String>,
    /// Member type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_type: Option<String>,
    /// Non-public data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub non_public: Option<serde_json::Value>,
    /// Whether non-public data is available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub non_public_available: Option<bool>,
    /// Products.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub products: Option<Vec<i64>>,
    /// Profile URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Username.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// Status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Atlassian Account email.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aa_email: Option<String>,
    /// Atlassian Account enrolled date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aa_enrolled_date: Option<String>,
    /// Atlassian Account ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aa_id: Option<String>,
    /// Avatar source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar_source: Option<String>,
    /// Email.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Gravatar hash.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gravatar_hash: Option<String>,
    /// Board IDs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_boards: Option<Vec<TrelloId>>,
    /// Organization IDs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_organizations: Option<Vec<TrelloId>>,
    /// Enterprise admin IDs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_enterprises_admin: Option<Vec<TrelloId>>,
    /// Limits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limits: Option<LimitsObject>,
    /// Login types.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub login_types: Option<Vec<String>>,
    /// Marketing opt-in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub marketing_opt_in: Option<MemberMarketingOptIn>,
    /// Dismissed messages.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messages_dismissed: Option<MemberMessagesDismissed>,
    /// One-time messages dismissed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub one_time_messages_dismissed: Option<Vec<String>>,
    /// Preferences.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefs: Option<MemberPrefs>,
    /// Trophies.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trophies: Option<Vec<String>>,
    /// Uploaded avatar hash.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uploaded_avatar_hash: Option<String>,
    /// Uploaded avatar URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uploaded_avatar_url: Option<String>,
    /// Premium features.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub premium_features: Option<Vec<String>>,
    /// Whether AA mastered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_aa_mastered: Option<bool>,
    /// Update index.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "super::common::deserialize_option_i64_from_string")]
    pub ix_update: Option<i64>,
    /// Pinned board IDs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_boards_pinned: Option<Vec<TrelloId>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memberships_round_trip() {
        let m = Memberships {
            id: Some(TrelloId::new("ms1")),
        };
        let json = serde_json::to_value(&m).unwrap();
        let round: Memberships = serde_json::from_value(json).unwrap();
        assert_eq!(round, m);
    }

    #[test]
    fn member_minimal_round_trip() {
        let m: Member = serde_json::from_str(r#"{"id":"mem1","username":"testuser"}"#).unwrap();
        assert_eq!(m.id, Some(TrelloId::new("mem1")));
        assert_eq!(m.username, Some("testuser".into()));
        assert!(m.prefs.is_none());
    }

    #[test]
    fn member_with_prefs() {
        let m = Member {
            id: Some(TrelloId::new("mem1")),
            username: Some("testuser".into()),
            prefs: Some(MemberPrefs {
                timezone: Some("America/New_York".into()),
                color_blind: Some(false),
                two_factor: Some(MemberPrefsTwoFactor {
                    enabled: Some(true),
                    needs_new_backups: Some(false),
                }),
                timezone_info: None,
                privacy: None,
                send_summaries: None,
                minutes_between_summaries: None,
                minutes_before_deadline_to_notify: None,
                locale: None,
            }),
            activity_blocked: None, avatar_hash: None, avatar_url: None,
            bio: None, bio_data: None, confirmed: None, full_name: None,
            id_enterprise: None, id_enterprises_deactivated: None,
            id_member_referrer: None, id_prem_orgs_admin: None, initials: None,
            member_type: None, non_public: None, non_public_available: None,
            products: None, url: None, status: None, aa_email: None,
            aa_enrolled_date: None, aa_id: None, avatar_source: None,
            email: None, gravatar_hash: None, id_boards: None,
            id_organizations: None, id_enterprises_admin: None, limits: None,
            login_types: None, marketing_opt_in: None, messages_dismissed: None,
            one_time_messages_dismissed: None, trophies: None,
            uploaded_avatar_hash: None, uploaded_avatar_url: None,
            premium_features: None, is_aa_mastered: None, ix_update: None,
            id_boards_pinned: None,
        };
        let json = serde_json::to_value(&m).unwrap();
        assert_eq!(json["prefs"]["timezone"], "America/New_York");
        assert_eq!(json["prefs"]["twoFactor"]["enabled"], true);
        let round: Member = serde_json::from_value(json).unwrap();
        assert_eq!(round, m);
    }

    #[test]
    fn member_messages_dismissed_uppercase_id() {
        let md = MemberMessagesDismissed {
            name: Some("welcome".into()),
            count: Some("1".into()),
            last_dismissed: None,
            id: Some(TrelloId::new("msg1")),
        };
        let json = serde_json::to_value(&md).unwrap();
        // Field should be "Id" not "id" per TS source
        assert!(json.get("Id").is_some());
        assert!(json.get("id").is_none());
    }
}
