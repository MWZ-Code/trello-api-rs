//! Parameters for Organization API endpoints.

use serde::{Deserialize, Serialize};

/// Get an organization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetOrganization {
    /// Path parameter: The ID or name of the Organization.
    pub id: String,
}

/// Get the actions for an organization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetOrganizationActions {
    /// Path parameter: The ID or name of the organization.
    pub id: String,
}

/// Get the boards for an organization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetOrganizationBoards {
    /// Path parameter: The ID or name of the organization.
    pub id: String,
    /// `all` or a comma-separated list of: `open`, `closed`, `members`, `organization`, `public`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
    /// `all` or a comma-separated list of board fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
}

/// Get the exports for an organization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetOrganizationExports {
    /// Path parameter: The ID or name of the team.
    pub id: String,
}

/// Get a specific field of an organization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetOrganizationField {
    /// Path parameter: The ID or name of the organization.
    pub id: String,
    /// Path parameter: An organization field.
    pub field: String,
}

/// Get the members of an organization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetOrganizationMembers {
    /// Path parameter: The ID or name of the Organization.
    pub id: String,
}

/// Get a specific membership of an organization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetOrganizationMembership {
    /// Path parameter: The ID or name of the organization.
    pub id: String,
    /// Path parameter: The ID of the membership to load.
    pub id_membership: String,
    /// Whether to include the Member object in the response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<bool>,
}

/// Get the memberships of an organization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetOrganizationMemberships {
    /// Path parameter: The ID or name of the organization.
    pub id: String,
    /// `all` or a comma-separated list of: `active`, `admin`, `deactivated`, `me`, `normal`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
    /// Whether to include the Member objects with the Memberships.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<bool>,
}

/// Get the new billable guest board for an organization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetOrganizationNewBillableGuestBoard {
    /// Path parameter: The ID or name of the organization.
    pub id: String,
    /// Path parameter: The ID of the board to check for new billable guests.
    pub id_board: String,
}

/// Get the plugin data for an organization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetOrganizationPluginData {
    /// Path parameter: The ID or name of the organization.
    pub id: String,
}

/// Get the tags for an organization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetOrganizationTags {
    /// Path parameter: The ID or name of the Organization.
    pub id: String,
}

/// Create a new organization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateOrganization {
    /// The name to display for the Organization.
    pub display_name: String,
    /// The description for the organization.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub desc: Option<String>,
    /// A string with a length of at least 3. Only lowercase letters, underscores, and numbers are allowed. Must be unique.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// A URL starting with `http://` or `https://`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
}

/// Create a tag for an organization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateOrganizationTag {
    /// Path parameter: The ID or name of the Organization.
    pub id: String,
}

/// Update an organization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateOrganization {
    /// Path parameter: The ID or name of the Organization.
    pub id: String,
    /// A new name for the organization. At least 3 lowercase letters, underscores, and numbers. Must be unique.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// A new displayName for the organization. Must be at least 1 character long.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// A new description for the organization.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub desc: Option<String>,
    /// A URL starting with `http://`, `https://`, or `null`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
    /// The Google Apps domain to link this org to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub associated_domain: Option<String>,
    /// Whether non-team members can be added to boards inside the team.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_members_disabled: Option<bool>,
    /// `1` or `2`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub google_apps_version: Option<i64>,
    /// Who on the team can make team visible boards. One of `admin`, `none`, `org`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub org: Option<String>,
    /// Who can make private boards. One of: `admin`, `none`, `org`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub private: Option<String>,
    /// Who on the team can make public boards. One of: `admin`, `none`, `org`.
    #[serde(rename = "public")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_boards: Option<String>,
    /// An email address with optional wildcard characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub org_invite_restrict: Option<String>,
    /// Whether the team page is publicly visible. One of: `private`, `public`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permission_level: Option<String>,
}

/// Update a member of an organization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateOrganizationMember {
    /// Path parameter: The ID or name of the organization.
    pub id: String,
    /// An email address.
    pub email: String,
    /// Name for the member, at least 1 character not beginning or ending with a space.
    pub full_name: String,
    /// One of: `admin`, `normal`.
    #[serde(rename = "type")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_type: Option<String>,
}

/// Update the deactivate status of a member of an organization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateOrganizationDeactivateStatus {
    /// Path parameter: The ID or name of the organization.
    pub id: String,
    /// Path parameter: The ID or username of the member to update.
    pub id_member: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

/// Delete an organization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteOrganization {
    /// Path parameter: The ID or name of the Organization.
    pub id: String,
}

/// Delete an associated domain from an organization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteOrganizationAssociatedDomain {
    /// Path parameter: The ID or name of the organization.
    pub id: String,
}

/// Delete the organization invites.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteOrganizationInvites {
    /// Path parameter: The ID or name of the organization.
    pub id: String,
}

/// Delete the logo of an organization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteOrganizationLogo {
    /// Path parameter: The ID or name of the organization.
    pub id: String,
}

/// Remove a member from an organization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteOrganizationMember {
    /// Path parameter: The ID or name of the organization.
    pub id: String,
    /// Path parameter: The ID of the Member to remove from the team.
    pub id_member: String,
}

/// Remove a member from an organization and all organization boards.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteOrganizationMemberFromAll {
    /// Path parameter: The ID or name of the organization.
    pub id: String,
    /// Path parameter: The ID of the member to remove from the team.
    pub id_member: String,
}

/// Delete a tag from an organization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteOrganizationTag {
    /// Path parameter: The ID or name of the organization.
    pub id: String,
    /// Path parameter: The ID of the tag to delete.
    pub id_tag: String,
}

/// Add a member to an organization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddOrganizationMember {
    /// Path parameter: The ID or name of the organization.
    pub id: String,
    /// Path parameter: The ID or username of the member to update.
    pub id_member: String,
    /// One of: `admin`, `normal`.
    #[serde(rename = "type")]
    pub member_type: String,
}

/// Set the logo for an organization.
///
/// Note: The `file` field from the TS source is skipped (file upload).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetOrganizationLogo {
    /// Path parameter: The ID or name of the team.
    pub id: String,
}

/// Export an organization as CSV.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportOrganizationCsv {
    /// Path parameter: The ID or name of the team.
    pub id: String,
    /// Whether the CSV should include attachments or not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachments: Option<bool>,
}

/// Alias matching the TrelloJS export name.
pub type ExportOrganizationCSV = ExportOrganizationCsv;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn update_organization_optional_fields_skipped() {
        let params = UpdateOrganization {
            id: "org1".into(),
            name: None,
            display_name: None,
            desc: None,
            website: None,
            associated_domain: None,
            external_members_disabled: None,
            google_apps_version: None,
            org: None,
            private: None,
            public_boards: None,
            org_invite_restrict: None,
            permission_level: None,
        };
        let json = serde_json::to_value(&params).unwrap();
        let obj = json.as_object().unwrap();
        assert_eq!(obj.len(), 1);
        assert_eq!(json["id"], "org1");
    }

    #[test]
    fn update_organization_member_camel_case() {
        let params = UpdateOrganizationMember {
            id: "org1".into(),
            email: "user@example.com".into(),
            full_name: "Test User".into(),
            member_type: Some("admin".into()),
        };
        let json = serde_json::to_value(&params).unwrap();
        assert_eq!(json["id"], "org1");
        assert_eq!(json["fullName"], "Test User");
        assert_eq!(json["type"], "admin");
    }
}
