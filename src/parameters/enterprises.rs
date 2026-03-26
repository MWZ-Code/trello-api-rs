//! Parameters for Enterprises API endpoints.

use serde::{Deserialize, Serialize};

/// Get an enterprise by ID.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetEnterprise {
    /// Path parameter: ID of the enterprise to retrieve.
    pub id: String,
    /// Comma-separated list of: `id`, `name`, `displayName`, `prefs`,
    /// `ssoActivationFailed`, `idAdmins`, `idMembers`, `idOrganizations`,
    /// `products`, `userTypes`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
    /// One of: `none`, `normal`, `admins`, `owners`, `all`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub members: Option<String>,
    /// One of: `avatarHash`, `fullName`, `initials`, `username`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_fields: Option<String>,
    /// Pass a SCIM-style query to filter members.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_filter: Option<String>,
    /// A SCIM-style sorting value prefixed by `-` to sort descending.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_sort: Option<String>,
    /// Deprecated: Please use `member_sort`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_sort_by: Option<String>,
    /// Deprecated: Please use `member_sort`. One of: `ascending`, `descending`, `asc`, `desc`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_sort_order: Option<String>,
    /// Any integer between 0 and 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_start_index: Option<i64>,
    /// 0 to 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_count: Option<i64>,
    /// One of: `none`, `members`, `public`, `all`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organizations: Option<String>,
    /// Any valid value that the nested organization field resource accepts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_fields: Option<String>,
    /// Whether to include paid account information for organizations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_paid_accounts: Option<bool>,
    /// Comma-separated list of: `me`, `normal`, `admin`, `active`, `deactivated`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_memberships: Option<String>,
}

/// Get the audit log for an enterprise.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetEnterpriseAuditLog {
    /// Path parameter: ID of the enterprise.
    pub id: String,
}

/// Get the admins of an enterprise.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetEnterpriseAdmins {
    /// Path parameter: ID of the enterprise to retrieve.
    pub id: String,
    /// Any valid value that the nested member field resource accepts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
}

/// Get the members of an enterprise.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetEnterpriseMembers {
    /// Path parameter: ID of the Enterprise to retrieve.
    pub id: String,
    /// A comma-separated list of valid member fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
    /// Pass a SCIM-style query to filter members.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
    /// A SCIM-style sorting value prefixed by `-` to sort descending.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<String>,
    /// Deprecated: Please use `sort` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_by: Option<String>,
    /// Deprecated: Please use `sort` instead. One of: `ascending`, `descending`, `asc`, `desc`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<String>,
    /// Any integer between 0 and 9999.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_index: Option<i64>,
    /// SCIM-style filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<String>,
    /// Any valid value that the nested organization field resource accepts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_fields: Option<String>,
    /// Any valid value that the nested board resource accepts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub board_fields: Option<String>,
}

/// Get a specific member of an enterprise.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetEnterpriseMember {
    /// Path parameter: ID of the enterprise to retrieve.
    pub id: String,
    /// Path parameter: An ID of a member resource.
    pub id_member: String,
    /// A comma-separated list of any valid values that the nested member field resource accepts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
    /// Any valid value that the nested organization field resource accepts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_fields: Option<String>,
    /// Any valid value that the nested board resource accepts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub board_fields: Option<String>,
}

/// Get the signup URL for an enterprise.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetEnterpriseSignupUrl {
    /// Path parameter: ID of the enterprise to retrieve.
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authenticate: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirmation_accepted: Option<bool>,
    /// Any valid URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_url: Option<String>,
    /// Designates whether the user has seen/consented to the Trello ToS prior to being
    /// redirected to the enterprise signup page/their IdP.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tos_accepted: Option<bool>,
}

/// Check whether an organization can be transferred to an enterprise.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetEnterpriseTransferrableOrganization {
    /// Path parameter: ID of the Enterprise to retrieve.
    pub id: String,
    /// Path parameter: An ID of an Organization resource.
    pub id_organization: String,
}

/// Get the claimable organizations for an enterprise.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetEnterpriseClaimableOrganizations {
    /// Path parameter: ID of the enterprise to retrieve.
    pub id: String,
}

/// Alias matching the TrelloJS export name.
pub type GetEnterprisesIdClaimableOrganizations = GetEnterpriseClaimableOrganizations;

/// Get the pending organizations for an enterprise.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetEnterprisePendingOrganizations {
    /// Path parameter: ID of the enterprise to retrieve.
    pub id: String,
}

/// Alias matching the TrelloJS export name.
pub type GetEnterprisesIdPendingOrganizations = GetEnterprisePendingOrganizations;

/// Deactivate a member of an enterprise.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeactivateEnterpriseMember {
    /// Path parameter: ID of the enterprise to retrieve.
    pub id: String,
    /// Path parameter: ID of the Member to deactivate.
    pub id_member: String,
    /// Determines whether the user is deactivated or not.
    pub value: bool,
    /// A comma-separated list of any valid values that the nested member field resource accepts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<Vec<String>>,
    /// Any valid value that the nested organization resource accepts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_fields: Option<Vec<String>>,
    /// Any valid value that the nested board resource accepts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub board_fields: Option<Vec<String>>,
}

/// Delete an organization from an enterprise.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteEnterpriseOrganization {
    /// Path parameter: ID of the enterprise to retrieve.
    pub id: String,
    /// Path parameter: ID of the organization to be removed from the enterprise.
    pub id_org: String,
}

/// Create an auth token for an enterprise.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateEnterpriseToken {
    /// Path parameter: ID of the enterprise to retrieve.
    pub id: String,
    /// One of: `1hour`, `1day`, `30days`, `never`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiration: Option<String>,
}

/// Transfer an organization to an enterprise.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransferOrganizationToEnterprise {
    /// Path parameter: ID of the Enterprise to retrieve.
    pub id: String,
    /// ID of Organization to be transferred to Enterprise.
    pub id_organization: String,
}

/// Update an enterprise member's license.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateEnterpriseMemberLicense {
    /// Path parameter: ID of the Enterprise.
    pub id: String,
    /// Path parameter: The ID of the Member.
    pub id_member: String,
    /// Whether the user should be given an Enterprise license (true) or not (false).
    pub value: bool,
}

/// Make a member an admin of an enterprise.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MakeEnterpriseMemberAdmin {
    /// Path parameter: ID of the enterprise to retrieve.
    pub id: String,
    /// Path parameter: ID of member to be made an admin of enterprise.
    pub id_member: String,
}

/// Remove a member as admin from an enterprise.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteEnterpriseMemberAdmin {
    /// Path parameter: ID of the Enterprise to retrieve.
    pub id: String,
    /// Path parameter: ID of the member to be removed as an admin from enterprise.
    pub id_member: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_enterprise_optional_fields_skipped() {
        let params = GetEnterprise {
            id: "ent1".into(),
            fields: None,
            members: None,
            member_fields: None,
            member_filter: None,
            member_sort: None,
            member_sort_by: None,
            member_sort_order: None,
            member_start_index: None,
            member_count: None,
            organizations: None,
            organization_fields: None,
            organization_paid_accounts: None,
            organization_memberships: None,
        };
        let json = serde_json::to_value(&params).unwrap();
        let obj = json.as_object().unwrap();
        assert_eq!(obj.len(), 1);
        assert_eq!(json["id"], "ent1");
    }

    #[test]
    fn deactivate_enterprise_member_camel_case() {
        let params = DeactivateEnterpriseMember {
            id: "ent1".into(),
            id_member: "mem1".into(),
            value: true,
            fields: Some(vec!["fullName".into()]),
            organization_fields: None,
            board_fields: None,
        };
        let json = serde_json::to_value(&params).unwrap();
        assert_eq!(json["id"], "ent1");
        assert_eq!(json["idMember"], "mem1");
        assert_eq!(json["value"], true);
        assert_eq!(json["fields"], serde_json::json!(["fullName"]));
        assert!(json.get("organizationFields").is_none());
        assert!(json.get("boardFields").is_none());
    }
}
