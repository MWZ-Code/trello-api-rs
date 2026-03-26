//! Notification API endpoints.

use crate::client::BaseClient;
use crate::error::TrelloError;
use crate::parameters;
use reqwest::Method;
use serde_json::json;

/// API group for Trello notification endpoints.
pub struct Notifications<'a> {
    client: &'a BaseClient,
}

impl<'a> Notifications<'a> {
    pub fn new(client: &'a BaseClient) -> Self {
        Self { client }
    }

    /// Get a specific notification.
    pub async fn get_notification(
        &self,
        params: &parameters::GetNotification,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "board": params.board,
            "board_fields": params.board_fields,
            "card": params.card,
            "card_fields": params.card_fields,
            "display": params.display,
            "entities": params.entities,
            "fields": params.fields,
            "list": params.list,
            "member": params.member,
            "member_fields": params.member_fields,
            "memberCreator": params.member_creator,
            "memberCreator_fields": params.member_creator_fields,
            "organization": params.organization,
            "organization_fields": params.organization_fields,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/notifications/{}", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Get a specific notification (callback variant).
    pub async fn get_notification_with_callback<F>(
        &self,
        params: &parameters::GetNotification,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>),
    {
        let result = self.get_notification(params).await;
        callback(result);
        Ok(())
    }

    /// Update the read status of a notification.
    pub async fn update_notification(
        &self,
        params: &parameters::UpdateNotification,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "unread": params.unread,
        });
        self.client
            .send_request(
                Method::PUT,
                &format!("/notifications/{}", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Update the read status of a notification (callback variant).
    pub async fn update_notification_with_callback<F>(
        &self,
        params: &parameters::UpdateNotification,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>),
    {
        let result = self.update_notification(params).await;
        callback(result);
        Ok(())
    }

    /// Get a specific property of a notification.
    pub async fn get_notification_field(
        &self,
        params: &parameters::GetNotificationField,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::GET,
                &format!("/notifications/{}/{}", params.id, params.field),
                None,
                None,
            )
            .await
    }

    /// Get a specific property of a notification (callback variant).
    pub async fn get_notification_field_with_callback<F>(
        &self,
        params: &parameters::GetNotificationField,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>),
    {
        let result = self.get_notification_field(params).await;
        callback(result);
        Ok(())
    }

    /// Mark all notifications as read.
    pub async fn mark_all_notifications_as_read(
        &self,
        params: Option<&parameters::MarkAllNotificationsAsRead>,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = params.map(|p| {
            json!({
                "read": p.read,
                "ids": p.ids,
            })
        });
        self.client
            .send_request(
                Method::POST,
                "/notifications/all/read",
                query.as_ref(),
                None,
            )
            .await
    }

    /// Mark all notifications as read (callback variant).
    pub async fn mark_all_notifications_as_read_with_callback<F>(
        &self,
        params: Option<&parameters::MarkAllNotificationsAsRead>,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>),
    {
        let result = self.mark_all_notifications_as_read(params).await;
        callback(result);
        Ok(())
    }

    /// Update Notification's read status.
    pub async fn update_notification_read_status(
        &self,
        params: &parameters::UpdateNotificationReadStatus,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "value": params.value,
        });
        self.client
            .send_request(
                Method::PUT,
                &format!("/notifications/{}/unread", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Update Notification's read status (callback variant).
    pub async fn update_notification_read_status_with_callback<F>(
        &self,
        params: &parameters::UpdateNotificationReadStatus,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>),
    {
        let result = self.update_notification_read_status(params).await;
        callback(result);
        Ok(())
    }

    /// Get the board a notification is associated with.
    pub async fn get_notification_board(
        &self,
        params: &parameters::GetNotificationBoard,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "fields": params.fields,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/notifications/{}/board", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Get the board a notification is associated with (callback variant).
    pub async fn get_notification_board_with_callback<F>(
        &self,
        params: &parameters::GetNotificationBoard,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>),
    {
        let result = self.get_notification_board(params).await;
        callback(result);
        Ok(())
    }

    /// Get the card a notification is associated with.
    pub async fn get_notification_card(
        &self,
        params: &parameters::GetNotificationCard,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "fields": params.fields,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/notifications/{}/card", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Get the card a notification is associated with (callback variant).
    pub async fn get_notification_card_with_callback<F>(
        &self,
        params: &parameters::GetNotificationCard,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>),
    {
        let result = self.get_notification_card(params).await;
        callback(result);
        Ok(())
    }

    /// Get the list a notification is associated with.
    pub async fn get_notification_list(
        &self,
        params: &parameters::GetNotificationList,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "fields": params.fields,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/notifications/{}/list", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Get the list a notification is associated with (callback variant).
    pub async fn get_notification_list_with_callback<F>(
        &self,
        params: &parameters::GetNotificationList,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>),
    {
        let result = self.get_notification_list(params).await;
        callback(result);
        Ok(())
    }

    /// Get the member (not the creator) a notification is about.
    pub async fn get_notification_member(
        &self,
        params: &parameters::GetNotificationMember,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "fields": params.fields,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/notifications/{}/member", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Get the member (not the creator) a notification is about (callback variant).
    pub async fn get_notification_member_with_callback<F>(
        &self,
        params: &parameters::GetNotificationMember,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>),
    {
        let result = self.get_notification_member(params).await;
        callback(result);
        Ok(())
    }

    /// Get the member who created the notification.
    pub async fn get_notification_member_creator(
        &self,
        params: &parameters::GetNotificationMemberCreator,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "fields": params.fields,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/notifications/{}/memberCreator", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Get the member who created the notification (callback variant).
    pub async fn get_notification_member_creator_with_callback<F>(
        &self,
        params: &parameters::GetNotificationMemberCreator,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>),
    {
        let result = self.get_notification_member_creator(params).await;
        callback(result);
        Ok(())
    }

    /// Get the organization a notification is associated with.
    pub async fn get_notification_organization(
        &self,
        params: &parameters::GetNotificationOrganization,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "fields": params.fields,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/notifications/{}/organization", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Get the organization a notification is associated with (callback variant).
    pub async fn get_notification_organization_with_callback<F>(
        &self,
        params: &parameters::GetNotificationOrganization,
        callback: F,
    ) -> Result<(), TrelloError>
    where
        F: FnOnce(Result<serde_json::Value, TrelloError>),
    {
        let result = self.get_notification_organization(params).await;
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
    fn notifications_struct_is_constructible() {
        let client = make_client();
        let notifications = Notifications::new(&client);
        // Verify the struct is usable (borrow is valid)
        let _ = &notifications;
    }

    #[test]
    fn notifications_is_send_sync() {
        fn assert_send<T: Send>() {}
        fn assert_sync<T: Sync>() {}
        assert_send::<Notifications<'_>>();
        assert_sync::<Notifications<'_>>();
    }
}
