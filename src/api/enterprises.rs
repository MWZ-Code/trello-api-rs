//! API methods for Trello Enterprises endpoints.

use crate::client::BaseClient;
use crate::error::TrelloError;
use crate::models;
use crate::parameters;
use reqwest::Method;
use serde_json::json;

/// Enterprises API group.
pub struct Enterprises<'a> {
    client: &'a BaseClient,
}

impl<'a> Enterprises<'a> {
    pub fn new(client: &'a BaseClient) -> Self {
        Self { client }
    }

    /// Get an enterprise by its ID.
    pub async fn get_enterprise(
        &self,
        params: &parameters::GetEnterprise,
    ) -> Result<models::Enterprise, TrelloError> {
        let query = json!({
            "fields": params.fields,
            "members": params.members,
            "member_fields": params.member_fields,
            "member_filter": params.member_filter,
            "member_sort": params.member_sort,
            "member_sortBy": params.member_sort_by,
            "member_sortOrder": params.member_sort_order,
            "member_startIndex": params.member_start_index,
            "member_count": params.member_count,
            "organizations": params.organizations,
            "organization_fields": params.organization_fields,
            "organization_paid_accounts": params.organization_paid_accounts,
            "organization_memberships": params.organization_memberships,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/enterprises/{}", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Get an enterprise by its ID, with callback.
    pub async fn get_enterprise_with_callback<F>(
        &self,
        params: &parameters::GetEnterprise,
        callback: F,
    ) -> Result<models::Enterprise, TrelloError>
    where
        F: FnOnce(&models::Enterprise),
    {
        let result = self.get_enterprise(params).await?;
        callback(&result);
        Ok(result)
    }

    /// Get the audit log for an enterprise.
    pub async fn get_enterprise_audit_log(
        &self,
        params: &parameters::GetEnterpriseAuditLog,
    ) -> Result<Vec<models::EnterpriseAuditLog>, TrelloError> {
        self.client
            .send_request(
                Method::GET,
                &format!("/enterprises/{}/auditlog", params.id),
                None,
                None,
            )
            .await
    }

    /// Get the audit log for an enterprise, with callback.
    pub async fn get_enterprise_audit_log_with_callback<F>(
        &self,
        params: &parameters::GetEnterpriseAuditLog,
        callback: F,
    ) -> Result<Vec<models::EnterpriseAuditLog>, TrelloError>
    where
        F: FnOnce(&Vec<models::EnterpriseAuditLog>),
    {
        let result = self.get_enterprise_audit_log(params).await?;
        callback(&result);
        Ok(result)
    }

    /// Get an enterprise's admin members.
    pub async fn get_enterprise_admins(
        &self,
        params: &parameters::GetEnterpriseAdmins,
    ) -> Result<models::EnterpriseAdmin, TrelloError> {
        let query = json!({
            "fields": params.fields,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/enterprises/{}/admins", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Get an enterprise's admin members, with callback.
    pub async fn get_enterprise_admins_with_callback<F>(
        &self,
        params: &parameters::GetEnterpriseAdmins,
        callback: F,
    ) -> Result<models::EnterpriseAdmin, TrelloError>
    where
        F: FnOnce(&models::EnterpriseAdmin),
    {
        let result = self.get_enterprise_admins(params).await?;
        callback(&result);
        Ok(result)
    }

    /// Get the signup URL for an enterprise.
    pub async fn get_enterprise_signup_url(
        &self,
        params: &parameters::GetEnterpriseSignupUrl,
    ) -> Result<models::EnterpriseSignupUrl, TrelloError> {
        let query = json!({
            "authenticate": params.authenticate,
            "confirmationAccepted": params.confirmation_accepted,
            "returnUrl": params.return_url,
            "tosAccepted": params.tos_accepted,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/enterprises/{}/signupUrl", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Get the signup URL for an enterprise, with callback.
    pub async fn get_enterprise_signup_url_with_callback<F>(
        &self,
        params: &parameters::GetEnterpriseSignupUrl,
        callback: F,
    ) -> Result<models::EnterpriseSignupUrl, TrelloError>
    where
        F: FnOnce(&models::EnterpriseSignupUrl),
    {
        let result = self.get_enterprise_signup_url(params).await?;
        callback(&result);
        Ok(result)
    }

    /// Get the members of an enterprise.
    pub async fn get_enterprise_members(
        &self,
        params: &parameters::GetEnterpriseMembers,
    ) -> Result<Vec<models::Member>, TrelloError> {
        let query = json!({
            "fields": params.fields,
            "filter": params.filter,
            "sort": params.sort,
            "sortBy": params.sort_by,
            "sortOrder": params.sort_order,
            "startIndex": params.start_index,
            "count": params.count,
            "organization_fields": params.organization_fields,
            "board_fields": params.board_fields,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/enterprises/{}/members", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Get the members of an enterprise, with callback.
    pub async fn get_enterprise_members_with_callback<F>(
        &self,
        params: &parameters::GetEnterpriseMembers,
        callback: F,
    ) -> Result<Vec<models::Member>, TrelloError>
    where
        F: FnOnce(&Vec<models::Member>),
    {
        let result = self.get_enterprise_members(params).await?;
        callback(&result);
        Ok(result)
    }

    /// Get a specific member of an enterprise by ID.
    pub async fn get_enterprise_member(
        &self,
        params: &parameters::GetEnterpriseMember,
    ) -> Result<models::Member, TrelloError> {
        let query = json!({
            "fields": params.fields,
            "organization_fields": params.organization_fields,
            "board_fields": params.board_fields,
        });
        self.client
            .send_request(
                Method::GET,
                &format!(
                    "/enterprises/{}/members/{}",
                    params.id, params.id_member
                ),
                Some(&query),
                None,
            )
            .await
    }

    /// Get a specific member of an enterprise by ID, with callback.
    pub async fn get_enterprise_member_with_callback<F>(
        &self,
        params: &parameters::GetEnterpriseMember,
        callback: F,
    ) -> Result<models::Member, TrelloError>
    where
        F: FnOnce(&models::Member),
    {
        let result = self.get_enterprise_member(params).await?;
        callback(&result);
        Ok(result)
    }

    /// Get whether an organization can be transferred to an enterprise.
    pub async fn get_enterprise_transferrable_organization(
        &self,
        params: &parameters::GetEnterpriseTransferrableOrganization,
    ) -> Result<models::TransferrableOrganization, TrelloError> {
        self.client
            .send_request(
                Method::GET,
                &format!(
                    "/enterprises/{}/transferrable/organization/{}",
                    params.id, params.id_organization
                ),
                None,
                None,
            )
            .await
    }

    /// Get whether an organization can be transferred to an enterprise, with callback.
    pub async fn get_enterprise_transferrable_organization_with_callback<F>(
        &self,
        params: &parameters::GetEnterpriseTransferrableOrganization,
        callback: F,
    ) -> Result<models::TransferrableOrganization, TrelloError>
    where
        F: FnOnce(&models::TransferrableOrganization),
    {
        let result = self
            .get_enterprise_transferrable_organization(params)
            .await?;
        callback(&result);
        Ok(result)
    }

    /// Get the Workspaces that are claimable by the enterprise by ID.
    pub async fn get_enterprises_id_claimable_organizations(
        &self,
        params: &parameters::GetEnterprisesIdClaimableOrganizations,
    ) -> Result<models::ClaimableOrganizations, TrelloError> {
        self.client
            .send_request(
                Method::GET,
                &format!("/enterprises/{}/claimableOrganizations", params.id),
                None,
                None,
            )
            .await
    }

    /// Get the Workspaces that are claimable by the enterprise by ID, with callback.
    pub async fn get_enterprises_id_claimable_organizations_with_callback<F>(
        &self,
        params: &parameters::GetEnterprisesIdClaimableOrganizations,
        callback: F,
    ) -> Result<models::ClaimableOrganizations, TrelloError>
    where
        F: FnOnce(&models::ClaimableOrganizations),
    {
        let result = self
            .get_enterprises_id_claimable_organizations(params)
            .await?;
        callback(&result);
        Ok(result)
    }

    /// Get the Workspaces that are pending for the enterprise by ID.
    pub async fn get_enterprises_id_pending_organizations(
        &self,
        params: &parameters::GetEnterprisesIdPendingOrganizations,
    ) -> Result<Vec<models::PendingOrganizations>, TrelloError> {
        self.client
            .send_request(
                Method::GET,
                &format!("/enterprises/{}/pendingOrganizations", params.id),
                None,
                None,
            )
            .await
    }

    /// Get the Workspaces that are pending for the enterprise by ID, with callback.
    pub async fn get_enterprises_id_pending_organizations_with_callback<F>(
        &self,
        params: &parameters::GetEnterprisesIdPendingOrganizations,
        callback: F,
    ) -> Result<Vec<models::PendingOrganizations>, TrelloError>
    where
        F: FnOnce(&Vec<models::PendingOrganizations>),
    {
        let result = self
            .get_enterprises_id_pending_organizations(params)
            .await?;
        callback(&result);
        Ok(result)
    }

    /// Create an auth Token for an Enterprise.
    pub async fn create_enterprise_token(
        &self,
        params: &parameters::CreateEnterpriseToken,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "expiration": params.expiration,
        });
        self.client
            .send_request(
                Method::POST,
                &format!("/enterprises/{}/tokens", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Create an auth Token for an Enterprise, with callback.
    pub async fn create_enterprise_token_with_callback<F>(
        &self,
        params: &parameters::CreateEnterpriseToken,
        callback: F,
    ) -> Result<serde_json::Value, TrelloError>
    where
        F: FnOnce(&serde_json::Value),
    {
        let result = self.create_enterprise_token(params).await?;
        callback(&result);
        Ok(result)
    }

    /// Transfer an organization to an enterprise.
    pub async fn transfer_organization_to_enterprise(
        &self,
        params: &parameters::TransferOrganizationToEnterprise,
    ) -> Result<Vec<models::Organization>, TrelloError> {
        let query = json!({
            "idOrganization": params.id_organization,
        });
        self.client
            .send_request(
                Method::PUT,
                &format!("/enterprises/{}/organizations", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Transfer an organization to an enterprise, with callback.
    pub async fn transfer_organization_to_enterprise_with_callback<F>(
        &self,
        params: &parameters::TransferOrganizationToEnterprise,
        callback: F,
    ) -> Result<Vec<models::Organization>, TrelloError>
    where
        F: FnOnce(&Vec<models::Organization>),
    {
        let result = self
            .transfer_organization_to_enterprise(params)
            .await?;
        callback(&result);
        Ok(result)
    }

    /// Update whether the provided Member should use one of the Enterprise's available licenses.
    pub async fn update_enterprise_member_license(
        &self,
        params: &parameters::UpdateEnterpriseMemberLicense,
    ) -> Result<models::Member, TrelloError> {
        let query = json!({
            "value": params.value,
        });
        self.client
            .send_request(
                Method::PUT,
                &format!(
                    "/enterprises/{}/members/{}/licensed",
                    params.id, params.id_member
                ),
                Some(&query),
                None,
            )
            .await
    }

    /// Update whether the provided Member should use one of the Enterprise's available licenses, with callback.
    pub async fn update_enterprise_member_license_with_callback<F>(
        &self,
        params: &parameters::UpdateEnterpriseMemberLicense,
        callback: F,
    ) -> Result<models::Member, TrelloError>
    where
        F: FnOnce(&models::Member),
    {
        let result = self.update_enterprise_member_license(params).await?;
        callback(&result);
        Ok(result)
    }

    /// Deactivate a Member of an Enterprise.
    pub async fn deactivate_enterprise_member(
        &self,
        params: &parameters::DeactivateEnterpriseMember,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "value": params.value,
            "fields": params.fields,
            "organization_fields": params.organization_fields,
            "board_fields": params.board_fields,
        });
        self.client
            .send_request(
                Method::PUT,
                &format!(
                    "/enterprises/{}/members/{}/deactivated",
                    params.id, params.id_member
                ),
                Some(&query),
                None,
            )
            .await
    }

    /// Deactivate a Member of an Enterprise, with callback.
    pub async fn deactivate_enterprise_member_with_callback<F>(
        &self,
        params: &parameters::DeactivateEnterpriseMember,
        callback: F,
    ) -> Result<serde_json::Value, TrelloError>
    where
        F: FnOnce(&serde_json::Value),
    {
        let result = self.deactivate_enterprise_member(params).await?;
        callback(&result);
        Ok(result)
    }

    /// Make Member an admin of Enterprise.
    pub async fn make_enterprise_member_admin(
        &self,
        params: &parameters::MakeEnterpriseMemberAdmin,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::PUT,
                &format!(
                    "/enterprises/{}/admins/{}",
                    params.id, params.id_member
                ),
                None,
                None,
            )
            .await
    }

    /// Make Member an admin of Enterprise, with callback.
    pub async fn make_enterprise_member_admin_with_callback<F>(
        &self,
        params: &parameters::MakeEnterpriseMemberAdmin,
        callback: F,
    ) -> Result<serde_json::Value, TrelloError>
    where
        F: FnOnce(&serde_json::Value),
    {
        let result = self.make_enterprise_member_admin(params).await?;
        callback(&result);
        Ok(result)
    }

    /// Remove a member as admin from an enterprise.
    pub async fn delete_enterprise_member_admin(
        &self,
        params: &parameters::DeleteEnterpriseMemberAdmin,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::DELETE,
                &format!(
                    "/enterprises/{}/admins/{}",
                    params.id, params.id_member
                ),
                None,
                None,
            )
            .await
    }

    /// Remove a member as admin from an enterprise, with callback.
    pub async fn delete_enterprise_member_admin_with_callback<F>(
        &self,
        params: &parameters::DeleteEnterpriseMemberAdmin,
        callback: F,
    ) -> Result<serde_json::Value, TrelloError>
    where
        F: FnOnce(&serde_json::Value),
    {
        let result = self.delete_enterprise_member_admin(params).await?;
        callback(&result);
        Ok(result)
    }

    /// Remove an organization from an enterprise.
    pub async fn delete_enterprise_organization(
        &self,
        params: &parameters::DeleteEnterpriseOrganization,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::DELETE,
                &format!(
                    "/enterprises/{}/organizations/{}",
                    params.id, params.id_org
                ),
                None,
                None,
            )
            .await
    }

    /// Remove an organization from an enterprise, with callback.
    pub async fn delete_enterprise_organization_with_callback<F>(
        &self,
        params: &parameters::DeleteEnterpriseOrganization,
        callback: F,
    ) -> Result<serde_json::Value, TrelloError>
    where
        F: FnOnce(&serde_json::Value),
    {
        let result = self.delete_enterprise_organization(params).await?;
        callback(&result);
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::TrelloConfig;

    #[test]
    fn enterprises_new_creates_instance() {
        let config = TrelloConfig::new("key", "token");
        let client = BaseClient::new(config);
        let enterprises = Enterprises::new(&client);
        // Verify the struct was created (it holds a reference to the client).
        let _ = &enterprises.client;
    }

    #[test]
    fn get_enterprise_builds_correct_query() {
        let params = parameters::GetEnterprise {
            id: "ent123".into(),
            fields: Some("name,displayName".into()),
            members: Some("all".into()),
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
        let query = json!({
            "fields": params.fields,
            "members": params.members,
            "member_fields": params.member_fields,
            "member_filter": params.member_filter,
            "member_sort": params.member_sort,
            "member_sortBy": params.member_sort_by,
            "member_sortOrder": params.member_sort_order,
            "member_startIndex": params.member_start_index,
            "member_count": params.member_count,
            "organizations": params.organizations,
            "organization_fields": params.organization_fields,
            "organization_paid_accounts": params.organization_paid_accounts,
            "organization_memberships": params.organization_memberships,
        });
        let obj = query.as_object().unwrap();
        assert_eq!(obj["fields"], "name,displayName");
        assert_eq!(obj["members"], "all");
        // Null fields should still be present in the JSON object but as null.
        assert!(obj["member_fields"].is_null());
    }
}
