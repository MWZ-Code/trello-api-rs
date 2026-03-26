//! Organization (Workspace) API endpoints.

use crate::client::BaseClient;
use crate::error::TrelloError;
use crate::models;
use crate::parameters;
use reqwest::Method;
use serde_json::json;

/// API group for Trello organization (workspace) endpoints.
pub struct Organizations<'a> {
    client: &'a BaseClient,
}

impl<'a> Organizations<'a> {
    pub fn new(client: &'a BaseClient) -> Self {
        Self { client }
    }

    /// Create a new Workspace.
    pub async fn create_organization(
        &self,
        params: &parameters::CreateOrganization,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "displayName": params.display_name,
            "desc": params.desc,
            "name": params.name,
            "website": params.website,
        });
        self.client
            .send_request(Method::POST, "/organizations", Some(&query), None)
            .await
    }

    /// Create a new Workspace (callback variant).
    pub async fn create_organization_with_callback<F>(
        &self,
        params: &parameters::CreateOrganization,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>),
    {
        let result = self.create_organization(params).await;
        callback(result);
        Ok(())
    }

    /// Get an organization.
    pub async fn get_organization(
        &self,
        params: &parameters::GetOrganization,
    ) -> Result<models::Organization, TrelloError> {
        self.client
            .send_request(
                Method::GET,
                &format!("/organizations/{}", params.id),
                None,
                None,
            )
            .await
    }

    /// Get an organization (callback variant).
    pub async fn get_organization_with_callback<F>(
        &self,
        params: &parameters::GetOrganization,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::Organization, TrelloError>),
    {
        let result = self.get_organization(params).await;
        callback(result);
        Ok(())
    }

    /// Update an organization.
    pub async fn update_organization(
        &self,
        params: &parameters::UpdateOrganization,
    ) -> Result<models::Organization, TrelloError> {
        let query = json!({
            "name": params.name,
            "displayName": params.display_name,
            "desc": params.desc,
            "website": params.website,
            "prefs/associatedDomain": params.associated_domain,
            "prefs/externalMembersDisabled": params.external_members_disabled,
            "prefs/googleAppsVersion": params.google_apps_version,
            "prefs/boardVisibilityRestrict/org": params.org,
            "prefs/boardVisibilityRestrict/private": params.private,
            "prefs/boardVisibilityRestrict/public": params.public_boards,
            "prefs/orgInviteRestrict": params.org_invite_restrict,
            "prefs/permissionLevel": params.permission_level,
        });
        self.client
            .send_request(
                Method::PUT,
                &format!("/organizations/{}", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Update an organization (callback variant).
    pub async fn update_organization_with_callback<F>(
        &self,
        params: &parameters::UpdateOrganization,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::Organization, TrelloError>),
    {
        let result = self.update_organization(params).await;
        callback(result);
        Ok(())
    }

    /// Delete an Organization.
    pub async fn delete_organization(
        &self,
        params: &parameters::DeleteOrganization,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::DELETE,
                &format!("/organizations/{}", params.id),
                None,
                None,
            )
            .await
    }

    /// Delete an Organization (callback variant).
    pub async fn delete_organization_with_callback<F>(
        &self,
        params: &parameters::DeleteOrganization,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>),
    {
        let result = self.delete_organization(params).await;
        callback(result);
        Ok(())
    }

    /// Get a specific field of an organization.
    pub async fn get_organization_field(
        &self,
        params: &parameters::GetOrganizationField,
    ) -> Result<models::Organization, TrelloError> {
        self.client
            .send_request(
                Method::GET,
                &format!("/organizations/{}/{}", params.id, params.field),
                None,
                None,
            )
            .await
    }

    /// Get a specific field of an organization (callback variant).
    pub async fn get_organization_field_with_callback<F>(
        &self,
        params: &parameters::GetOrganizationField,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::Organization, TrelloError>),
    {
        let result = self.get_organization_field(params).await;
        callback(result);
        Ok(())
    }

    /// List the actions on a Workspace.
    pub async fn get_organization_actions(
        &self,
        params: &parameters::GetOrganizationActions,
    ) -> Result<Vec<models::Action>, TrelloError> {
        self.client
            .send_request(
                Method::GET,
                &format!("/organizations/{}/actions", params.id),
                None,
                None,
            )
            .await
    }

    /// List the actions on a Workspace (callback variant).
    pub async fn get_organization_actions_with_callback<F>(
        &self,
        params: &parameters::GetOrganizationActions,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<Vec<models::Action>, TrelloError>),
    {
        let result = self.get_organization_actions(params).await;
        callback(result);
        Ok(())
    }

    /// List the boards in a Workspace.
    pub async fn get_organization_boards(
        &self,
        params: &parameters::GetOrganizationBoards,
    ) -> Result<Vec<models::Board>, TrelloError> {
        let query = json!({
            "filter": params.filter,
            "fields": params.fields,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/organizations/{}/boards", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// List the boards in a Workspace (callback variant).
    pub async fn get_organization_boards_with_callback<F>(
        &self,
        params: &parameters::GetOrganizationBoards,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<Vec<models::Board>, TrelloError>),
    {
        let result = self.get_organization_boards(params).await;
        callback(result);
        Ok(())
    }

    /// Retrieve the exports that exist for the given organization.
    pub async fn get_organization_exports(
        &self,
        params: &parameters::GetOrganizationExports,
    ) -> Result<Vec<models::Export>, TrelloError> {
        self.client
            .send_request(
                Method::GET,
                &format!("/organizations/{}/exports", params.id),
                None,
                None,
            )
            .await
    }

    /// Retrieve the exports that exist for the given organization (callback variant).
    pub async fn get_organization_exports_with_callback<F>(
        &self,
        params: &parameters::GetOrganizationExports,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<Vec<models::Export>, TrelloError>),
    {
        let result = self.get_organization_exports(params).await;
        callback(result);
        Ok(())
    }

    /// Kick off CSV export for an organization.
    pub async fn export_organization_csv(
        &self,
        params: &parameters::ExportOrganizationCSV,
    ) -> Result<models::Export, TrelloError> {
        let query = json!({
            "attachments": params.attachments,
        });
        self.client
            .send_request(
                Method::POST,
                &format!("/organizations/{}/exports", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Kick off CSV export for an organization (callback variant).
    pub async fn export_organization_csv_with_callback<F>(
        &self,
        params: &parameters::ExportOrganizationCSV,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<models::Export, TrelloError>),
    {
        let result = self.export_organization_csv(params).await;
        callback(result);
        Ok(())
    }

    /// List the members in a Workspace.
    pub async fn get_organization_members(
        &self,
        params: &parameters::GetOrganizationMembers,
    ) -> Result<Vec<models::Member>, TrelloError> {
        self.client
            .send_request(
                Method::GET,
                &format!("/organizations/{}/members", params.id),
                None,
                None,
            )
            .await
    }

    /// List the members in a Workspace (callback variant).
    pub async fn get_organization_members_with_callback<F>(
        &self,
        params: &parameters::GetOrganizationMembers,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<Vec<models::Member>, TrelloError>),
    {
        let result = self.get_organization_members(params).await;
        callback(result);
        Ok(())
    }

    /// Update a member of an organization.
    pub async fn update_organization_member(
        &self,
        params: &parameters::UpdateOrganizationMember,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "email": params.email,
            "fullName": params.full_name,
            "type": params.member_type,
        });
        self.client
            .send_request(
                Method::PUT,
                &format!("/organizations/{}/members", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Update a member of an organization (callback variant).
    pub async fn update_organization_member_with_callback<F>(
        &self,
        params: &parameters::UpdateOrganizationMember,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>),
    {
        let result = self.update_organization_member(params).await;
        callback(result);
        Ok(())
    }

    /// List the memberships of a Workspace.
    pub async fn get_organization_memberships(
        &self,
        params: &parameters::GetOrganizationMemberships,
    ) -> Result<Vec<models::Memberships>, TrelloError> {
        let query = json!({
            "filter": params.filter,
            "member": params.member,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/organizations/{}/memberships", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// List the memberships of a Workspace (callback variant).
    pub async fn get_organization_memberships_with_callback<F>(
        &self,
        params: &parameters::GetOrganizationMemberships,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<Vec<models::Memberships>, TrelloError>),
    {
        let result = self.get_organization_memberships(params).await;
        callback(result);
        Ok(())
    }

    /// Get a single Membership for an Organization.
    pub async fn get_organization_membership(
        &self,
        params: &parameters::GetOrganizationMembership,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "member": params.member,
        });
        self.client
            .send_request(
                Method::GET,
                &format!(
                    "/organizations/{}/memberships/{}",
                    params.id, params.id_membership
                ),
                Some(&query),
                None,
            )
            .await
    }

    /// Get a single Membership for an Organization (callback variant).
    pub async fn get_organization_membership_with_callback<F>(
        &self,
        params: &parameters::GetOrganizationMembership,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>),
    {
        let result = self.get_organization_membership(params).await;
        callback(result);
        Ok(())
    }

    /// Get organization scoped pluginData on this Workspace.
    pub async fn get_organization_plugin_data(
        &self,
        params: &parameters::GetOrganizationPluginData,
    ) -> Result<Vec<models::PluginData>, TrelloError> {
        self.client
            .send_request(
                Method::GET,
                &format!("/organizations/{}/pluginData", params.id),
                None,
                None,
            )
            .await
    }

    /// Get organization scoped pluginData on this Workspace (callback variant).
    pub async fn get_organization_plugin_data_with_callback<F>(
        &self,
        params: &parameters::GetOrganizationPluginData,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<Vec<models::PluginData>, TrelloError>),
    {
        let result = self.get_organization_plugin_data(params).await;
        callback(result);
        Ok(())
    }

    /// List the organization's collections.
    pub async fn get_organization_tags(
        &self,
        params: &parameters::GetOrganizationTags,
    ) -> Result<Vec<models::Tag>, TrelloError> {
        self.client
            .send_request(
                Method::GET,
                &format!("/organizations/{}/tags", params.id),
                None,
                None,
            )
            .await
    }

    /// List the organization's collections (callback variant).
    pub async fn get_organization_tags_with_callback<F>(
        &self,
        params: &parameters::GetOrganizationTags,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<Vec<models::Tag>, TrelloError>),
    {
        let result = self.get_organization_tags(params).await;
        callback(result);
        Ok(())
    }

    /// Create a Tag in an Organization.
    pub async fn create_organization_tag(
        &self,
        params: &parameters::CreateOrganizationTag,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::POST,
                &format!("/organizations/{}/tags", params.id),
                None,
                None,
            )
            .await
    }

    /// Create a Tag in an Organization (callback variant).
    pub async fn create_organization_tag_with_callback<F>(
        &self,
        params: &parameters::CreateOrganizationTag,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>),
    {
        let result = self.create_organization_tag(params).await;
        callback(result);
        Ok(())
    }

    /// Add a member to a Workspace or update their member type.
    pub async fn add_organization_member(
        &self,
        params: &parameters::AddOrganizationMember,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "type": params.member_type,
        });
        self.client
            .send_request(
                Method::PUT,
                &format!(
                    "/organizations/{}/members/{}",
                    params.id, params.id_member
                ),
                Some(&query),
                None,
            )
            .await
    }

    /// Add a member to a Workspace or update their member type (callback variant).
    pub async fn add_organization_member_with_callback<F>(
        &self,
        params: &parameters::AddOrganizationMember,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>),
    {
        let result = self.add_organization_member(params).await;
        callback(result);
        Ok(())
    }

    /// Remove a member from a Workspace.
    pub async fn delete_organization_member(
        &self,
        params: &parameters::DeleteOrganizationMember,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::DELETE,
                &format!(
                    "/organizations/{}/members/{}",
                    params.id, params.id_member
                ),
                None,
                None,
            )
            .await
    }

    /// Remove a member from a Workspace (callback variant).
    pub async fn delete_organization_member_with_callback<F>(
        &self,
        params: &parameters::DeleteOrganizationMember,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>),
    {
        let result = self.delete_organization_member(params).await;
        callback(result);
        Ok(())
    }

    /// Deactivate or reactivate a member of a Workspace.
    pub async fn update_organization_deactivate_status(
        &self,
        params: &parameters::UpdateOrganizationDeactivateStatus,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "value": params.value,
        });
        self.client
            .send_request(
                Method::PUT,
                &format!(
                    "/organizations/{}/members/{}/deactivated",
                    params.id, params.id_member
                ),
                Some(&query),
                None,
            )
            .await
    }

    /// Deactivate or reactivate a member of a Workspace (callback variant).
    pub async fn update_organization_deactivate_status_with_callback<F>(
        &self,
        params: &parameters::UpdateOrganizationDeactivateStatus,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>),
    {
        let result = self.update_organization_deactivate_status(params).await;
        callback(result);
        Ok(())
    }

    /// Set the logo image for a Workspace.
    ///
    /// Note: The `file` field is skipped; use `send_request` with other params.
    pub async fn set_organization_logo(
        &self,
        params: &parameters::SetOrganizationLogo,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::POST,
                &format!("/organizations/{}/logo", params.id),
                None,
                None,
            )
            .await
    }

    /// Set the logo image for a Workspace (callback variant).
    pub async fn set_organization_logo_with_callback<F>(
        &self,
        params: &parameters::SetOrganizationLogo,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>),
    {
        let result = self.set_organization_logo(params).await;
        callback(result);
        Ok(())
    }

    /// Delete a logo from a Workspace.
    pub async fn delete_organization_logo(
        &self,
        params: &parameters::DeleteOrganizationLogo,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::DELETE,
                &format!("/organizations/{}/logo", params.id),
                None,
                None,
            )
            .await
    }

    /// Delete a logo from a Workspace (callback variant).
    pub async fn delete_organization_logo_with_callback<F>(
        &self,
        params: &parameters::DeleteOrganizationLogo,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>),
    {
        let result = self.delete_organization_logo(params).await;
        callback(result);
        Ok(())
    }

    /// Remove a member from a Workspace and from all Workspace boards.
    pub async fn delete_organization_member_from_all(
        &self,
        params: &parameters::DeleteOrganizationMemberFromAll,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::DELETE,
                &format!(
                    "/organizations/{}/members/{}/all",
                    params.id, params.id_member
                ),
                None,
                None,
            )
            .await
    }

    /// Remove a member from a Workspace and from all Workspace boards (callback variant).
    pub async fn delete_organization_member_from_all_with_callback<F>(
        &self,
        params: &parameters::DeleteOrganizationMemberFromAll,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>),
    {
        let result = self.delete_organization_member_from_all(params).await;
        callback(result);
        Ok(())
    }

    /// Remove the associated Google Apps domain from a Workspace.
    pub async fn delete_organization_associated_domain(
        &self,
        params: &parameters::DeleteOrganizationAssociatedDomain,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::DELETE,
                &format!("/organizations/{}/prefs/associatedDomain", params.id),
                None,
                None,
            )
            .await
    }

    /// Remove the associated Google Apps domain from a Workspace (callback variant).
    pub async fn delete_organization_associated_domain_with_callback<F>(
        &self,
        params: &parameters::DeleteOrganizationAssociatedDomain,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>),
    {
        let result = self.delete_organization_associated_domain(params).await;
        callback(result);
        Ok(())
    }

    /// Remove the email domain restriction on who can be invited to the Workspace.
    pub async fn delete_organization_invites(
        &self,
        params: &parameters::DeleteOrganizationInvites,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::DELETE,
                &format!("/organizations/{}/prefs/orgInviteRestrict", params.id),
                None,
                None,
            )
            .await
    }

    /// Remove the email domain restriction on who can be invited to the Workspace (callback variant).
    pub async fn delete_organization_invites_with_callback<F>(
        &self,
        params: &parameters::DeleteOrganizationInvites,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>),
    {
        let result = self.delete_organization_invites(params).await;
        callback(result);
        Ok(())
    }

    /// Delete an organization's tag.
    pub async fn delete_organization_tag(
        &self,
        params: &parameters::DeleteOrganizationTag,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::DELETE,
                &format!("/organizations/{}/tags/{}", params.id, params.id_tag),
                None,
                None,
            )
            .await
    }

    /// Delete an organization's tag (callback variant).
    pub async fn delete_organization_tag_with_callback<F>(
        &self,
        params: &parameters::DeleteOrganizationTag,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>),
    {
        let result = self.delete_organization_tag(params).await;
        callback(result);
        Ok(())
    }

    /// Used to check whether the given board has new billable guests on it.
    pub async fn get_organization_new_billable_guest_board(
        &self,
        params: &parameters::GetOrganizationNewBillableGuestBoard,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::GET,
                &format!(
                    "/organizations/{}/newBillableGuests/{}",
                    params.id, params.id_board
                ),
                None,
                None,
            )
            .await
    }

    /// Used to check whether the given board has new billable guests on it (callback variant).
    pub async fn get_organization_new_billable_guest_board_with_callback<F>(
        &self,
        params: &parameters::GetOrganizationNewBillableGuestBoard,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>),
    {
        let result = self.get_organization_new_billable_guest_board(params).await;
        callback(result);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::TrelloConfig;

    fn make_client() -> BaseClient {
        BaseClient::new(TrelloConfig::new("test_key", "test_token"))
    }

    #[test]
    fn organizations_struct_is_constructible() {
        let client = make_client();
        let orgs = Organizations::new(&client);
        let _ = &orgs;
    }

    #[test]
    fn organizations_is_send_sync() {
        fn assert_send<T: Send>() {}
        fn assert_sync<T: Sync>() {}
        assert_send::<Organizations<'_>>();
        assert_sync::<Organizations<'_>>();
    }
}
