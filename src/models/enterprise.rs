//! Enterprise-related models.

use serde::{Deserialize, Serialize};
use super::TrelloId;

/// Enterprise signup preferences.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnterprisePrefsSignup {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub banner: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub banner_html: Option<String>,
}

/// Enterprise preferences.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnterprisePrefs {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sso_only: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signup: Option<EnterprisePrefsSignup>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mandatory_transfer_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branding_color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_join_organizations: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notifications: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_members: Option<i64>,
}

/// Enterprise organization preferences.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnterpriseOrgPrefs {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub board_visibility_restrict: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub board_delete_restrict: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachment_restrictions: Option<Vec<String>>,
}

/// Enterprise license related enterprise.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnterpriseLicenseRelated {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
}

/// Enterprise licenses.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnterpriseLicenses {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_members: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_members: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub related_enterprises: Option<Vec<EnterpriseLicenseRelated>>,
}

/// Enterprise IDP settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnterpriseIdp {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_signed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certificate: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub login_url: Option<String>,
}

/// A Trello enterprise.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Enterprise {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo_hash: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefs: Option<EnterprisePrefs>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_prefs: Option<EnterpriseOrgPrefs>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sso_activation_failed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_admins: Option<Vec<TrelloId>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enterprise_domains: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_real_enterprise: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plugin_whitelisting_enabled: Option<Vec<TrelloId>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_organizations: Option<Vec<TrelloId>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub products: Option<Vec<i64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub licenses: Option<EnterpriseLicenses>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domains: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_organization_prefs_last_updated: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idp: Option<EnterpriseIdp>,
}

/// An enterprise admin.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnterpriseAdmin {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
}

/// Audit log member creator.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditLogMember {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_name: Option<String>,
}

/// Enterprise join request in audit log organization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditLogEnterpriseJoinRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_enterprise: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_member: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
}

/// Audit log organization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditLogOrganization {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enterprise_join_request: Option<AuditLogEnterpriseJoinRequest>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// An enterprise audit log entry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnterpriseAuditLog {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_action: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_creator: Option<AuditLogMember>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization: Option<AuditLogOrganization>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<AuditLogMember>,
}

/// A claimable organization entry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClaimableOrganizationEntry {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_membership_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_active_admins: Option<Vec<TrelloId>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub products: Option<Vec<i64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo_url: Option<String>,
}

/// Claimable organizations response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClaimableOrganizations {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organizations: Option<Vec<ClaimableOrganizationEntry>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub claimable_count: Option<i64>,
}

/// A member summary in transfer/pending contexts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransferMember {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initials: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar_hash: Option<String>,
}

/// Transferability info.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Transferability {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transferrable: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_billable_members: Option<Vec<TransferMember>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restricted_members: Option<Vec<TransferMember>>,
}

/// Pending organization request info.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingOrganizationRequestor {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_name: Option<String>,
}

/// A pending organization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingOrganizations {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_member: Option<TrelloId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_requestor: Option<PendingOrganizationRequestor>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub membership_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transferability: Option<Transferability>,
}

/// A transferrable organization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransferrableOrganization {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transferrable: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_billable_members: Option<Vec<TransferMember>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restricted_members: Option<Vec<TransferMember>>,
}

/// Enterprise signup URL response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnterpriseSignupUrl {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signup_url: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enterprise_round_trip() {
        let e = Enterprise {
            id: Some(TrelloId::new("ent1")),
            name: Some("My Corp".into()),
            display_name: None, logo_hash: None, logo_url: None,
            prefs: Some(EnterprisePrefs {
                sso_only: Some(true),
                signup: None, mandatory_transfer_date: None,
                branding_color: None, auto_join_organizations: None,
                notifications: None, max_members: None,
            }),
            organization_prefs: None, sso_activation_failed: None,
            id_admins: None, enterprise_domains: None, is_real_enterprise: None,
            plugin_whitelisting_enabled: None, id_organizations: None,
            products: None, licenses: None, domains: None,
            date_organization_prefs_last_updated: None, idp: None,
        };
        let json = serde_json::to_value(&e).unwrap();
        assert_eq!(json["prefs"]["ssoOnly"], true);
        let round: Enterprise = serde_json::from_value(json).unwrap();
        assert_eq!(round, e);
    }

    #[test]
    fn claimable_organizations_round_trip() {
        let co = ClaimableOrganizations {
            organizations: Some(vec![ClaimableOrganizationEntry {
                name: Some("org1".into()),
                display_name: Some("Org One".into()),
                active_membership_count: Some(10),
                id_active_admins: None, products: None,
                id: Some(TrelloId::new("co1")), logo_url: None,
            }]),
            claimable_count: Some(1),
        };
        let json = serde_json::to_value(&co).unwrap();
        let round: ClaimableOrganizations = serde_json::from_value(json).unwrap();
        assert_eq!(round, co);
    }
}
