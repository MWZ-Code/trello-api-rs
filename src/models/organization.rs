//! Organization model.

use serde::{Deserialize, Serialize};
use super::{Memberships, Preferences, TrelloId};

/// A Trello organization (workspace).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Organization {
    pub id: TrelloId,
    pub active_billable_member_count: Option<i64>,
    pub all_admins_enabled: bool,
    pub available_license_count: Option<i64>,
    pub billable_collaborator_count: Option<i64>,
    pub billable_member_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creation_method: Option<String>,
    pub credits: Vec<serde_json::Value>,
    pub desc: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub desc_data: Option<serde_json::Value>,
    pub display_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enterprise_join_request: Option<serde_json::Value>,
    pub id_boards: Vec<String>,
    pub id_enterprise: Option<String>,
    pub id_member_creator: String,
    pub invitations: Vec<String>,
    pub invited: bool,
    pub ix_update: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limits: Option<serde_json::Value>,
    pub logo_hash: Option<String>,
    pub logo_url: Option<String>,
    pub maximum_license_count: Option<i64>,
    pub memberships: Vec<Memberships>,
    pub name: String,
    pub power_ups: Vec<String>,
    pub prefs: Preferences,
    pub premium_features: Vec<String>,
    pub products: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub promotions: Option<Vec<serde_json::Value>>,
    pub standard_variation: Option<serde_json::Value>,
    pub team_type: Option<serde_json::Value>,
    pub url: String,
    pub website: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn organization_round_trip() {
        let org = Organization {
            id: TrelloId::new("org1"),
            active_billable_member_count: Some(5),
            all_admins_enabled: true,
            available_license_count: None,
            billable_collaborator_count: None,
            billable_member_count: Some(5),
            creation_method: None,
            credits: vec![],
            desc: "Test org".into(),
            desc_data: None,
            display_name: "Test Org".into(),
            enterprise_join_request: None,
            id_boards: vec!["b1".into()],
            id_enterprise: None,
            id_member_creator: "mem1".into(),
            invitations: vec![],
            invited: false,
            ix_update: "1".into(),
            limits: None,
            logo_hash: None,
            logo_url: None,
            maximum_license_count: None,
            memberships: vec![],
            name: "test-org".into(),
            power_ups: vec![],
            prefs: Preferences {
                associated_domain: None, attachment_restrictions: None,
                background: None, background_bottom_color: None,
                background_brightness: None, background_image: None,
                background_image_scaled: None, background_tile: None,
                background_top_color: None, calendar_feed_enabled: None,
                can_be_enterprise: None, can_be_org: None,
                can_be_private: None, can_be_public: None, can_invite: None,
                card_aging: None, card_covers: None, comments: None,
                external_members_disabled: None, google_apps_version: None,
                hide_votes: None, invitations: None, is_template: None,
                org_invite_restrict: None, permission_level: None,
                self_join: None, voting: None,
            },
            premium_features: vec![],
            products: vec![],
            promotions: None,
            standard_variation: None,
            team_type: None,
            url: "https://trello.com/test-org".into(),
            website: None,
        };
        let json = serde_json::to_value(&org).unwrap();
        assert_eq!(json["displayName"], "Test Org");
        let round: Organization = serde_json::from_value(json).unwrap();
        assert_eq!(round, org);
    }
}
