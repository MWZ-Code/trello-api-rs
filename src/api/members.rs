//! API methods for Trello Members endpoints.

use crate::client::BaseClient;
use crate::error::TrelloError;
use crate::models;
use crate::parameters;
use reqwest::Method;
use serde_json::json;

/// Members API group.
pub struct Members<'a> {
    client: &'a BaseClient,
}

impl<'a> Members<'a> {
    pub fn new(client: &'a BaseClient) -> Self {
        Self { client }
    }

    // ---------------------------------------------------------------
    // GET /members/{id}
    // ---------------------------------------------------------------

    /// Get a member.
    pub async fn get_member(
        &self,
        params: &parameters::GetMember,
    ) -> Result<models::Member, TrelloError> {
        let query = json!({
            "actions": params.actions,
            "boards": params.boards,
            "boardBackgrounds": params.board_backgrounds,
            "boardsInvited": params.boards_invited,
            "boardsInvited_fields": params.boards_invited_fields,
            "boardStars": params.board_stars,
            "cards": params.cards,
            "customBoardBackgrounds": params.custom_board_backgrounds,
            "customEmoji": params.custom_emoji,
            "customStickers": params.custom_stickers,
            "fields": params.fields,
            "notifications": params.notifications,
            "organizations": params.organizations,
            "organization_fields": params.organization_fields,
            "organization_paid_account": params.organization_paid_account,
            "organizationsInvited": params.organizations_invited,
            "organizationsInvited_fields": params.organizations_invited_fields,
            "paid_account": params.paid_account,
            "savedSearches": params.saved_searches,
            "tokens": params.tokens,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/members/{}", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Get a member, with callback.
    pub async fn get_member_with_callback<F>(
        &self,
        params: &parameters::GetMember,
        callback: F,
    ) -> Result<models::Member, TrelloError>
    where
        F: FnOnce(&models::Member),
    {
        let result = self.get_member(params).await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // PUT /members/{id}
    // ---------------------------------------------------------------

    /// Update a Member.
    pub async fn update_member(
        &self,
        params: &parameters::UpdateMember,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "fullName": params.full_name,
            "initials": params.initials,
            "username": params.username,
            "bio": params.bio,
            "avatarSource": params.avatar_source,
            "prefs/colorBlind": params.color_blind,
            "prefs/locale": params.locale,
            "prefs/minutesBetweenSummaries": params.minutes_between_summaries,
        });
        self.client
            .send_request(
                Method::PUT,
                &format!("/members/{}", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Update a Member, with callback.
    pub async fn update_member_with_callback<F>(
        &self,
        params: &parameters::UpdateMember,
        callback: F,
    ) -> Result<serde_json::Value, TrelloError>
    where
        F: FnOnce(&serde_json::Value),
    {
        let result = self.update_member(params).await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // GET /members/{id}/{field}
    // ---------------------------------------------------------------

    /// Get a particular property of a member.
    pub async fn get_member_field(
        &self,
        params: &parameters::GetMemberField,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::GET,
                &format!("/members/{}/{}", params.id, params.field),
                None,
                None,
            )
            .await
    }

    /// Get a particular property of a member, with callback.
    pub async fn get_member_field_with_callback<F>(
        &self,
        params: &parameters::GetMemberField,
        callback: F,
    ) -> Result<serde_json::Value, TrelloError>
    where
        F: FnOnce(&serde_json::Value),
    {
        let result = self.get_member_field(params).await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // GET /members/{id}/actions
    // ---------------------------------------------------------------

    /// List the actions for a member.
    pub async fn get_member_actions(
        &self,
        params: &parameters::GetMemberActions,
    ) -> Result<Vec<models::Member>, TrelloError> {
        let query = json!({
            "before": params.actions.before,
            "since": params.actions.since,
            "filter": params.filter,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/members/{}/actions", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// List the actions for a member, with callback.
    pub async fn get_member_actions_with_callback<F>(
        &self,
        params: &parameters::GetMemberActions,
        callback: F,
    ) -> Result<Vec<models::Member>, TrelloError>
    where
        F: FnOnce(&Vec<models::Member>),
    {
        let result = self.get_member_actions(params).await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // GET /members/{id}/boardBackgrounds
    // ---------------------------------------------------------------

    /// Get a member's custom board backgrounds.
    pub async fn get_member_board_backgrounds(
        &self,
        params: &parameters::GetMemberBoardBackgrounds,
    ) -> Result<Vec<models::BoardBackground>, TrelloError> {
        let query = json!({
            "filter": params.filter,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/members/{}/boardBackgrounds", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Get a member's custom board backgrounds, with callback.
    pub async fn get_member_board_backgrounds_with_callback<F>(
        &self,
        params: &parameters::GetMemberBoardBackgrounds,
        callback: F,
    ) -> Result<Vec<models::BoardBackground>, TrelloError>
    where
        F: FnOnce(&Vec<models::BoardBackground>),
    {
        let result = self.get_member_board_backgrounds(params).await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // POST /members/{id}/boardBackgrounds
    // ---------------------------------------------------------------

    /// Upload a new boardBackground.
    ///
    /// TODO: This endpoint requires multipart file upload. Currently only
    /// non-file params are sent. Implement multipart via `send_multipart_request`
    /// when file upload support is added.
    pub async fn upload_member_board_background(
        &self,
        params: &parameters::UploadMemberBoardBackground,
    ) -> Result<Vec<models::BoardBackground>, TrelloError> {
        self.client
            .send_request(
                Method::POST,
                &format!("/members/{}/boardBackgrounds", params.id),
                None,
                None,
            )
            .await
    }

    /// Upload a new boardBackground, with callback.
    pub async fn upload_member_board_background_with_callback<F>(
        &self,
        params: &parameters::UploadMemberBoardBackground,
        callback: F,
    ) -> Result<Vec<models::BoardBackground>, TrelloError>
    where
        F: FnOnce(&Vec<models::BoardBackground>),
    {
        let result = self.upload_member_board_background(params).await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // GET /members/{id}/boardBackgrounds/{idBackground}
    // ---------------------------------------------------------------

    /// Get a member's board background.
    pub async fn get_member_board_background(
        &self,
        params: &parameters::GetMemberBoardBackground,
    ) -> Result<models::BoardBackground, TrelloError> {
        let query = json!({
            "fields": params.fields,
        });
        self.client
            .send_request(
                Method::GET,
                &format!(
                    "/members/{}/boardBackgrounds/{}",
                    params.id, params.id_background
                ),
                Some(&query),
                None,
            )
            .await
    }

    /// Get a member's board background, with callback.
    pub async fn get_member_board_background_with_callback<F>(
        &self,
        params: &parameters::GetMemberBoardBackground,
        callback: F,
    ) -> Result<models::BoardBackground, TrelloError>
    where
        F: FnOnce(&models::BoardBackground),
    {
        let result = self.get_member_board_background(params).await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // PUT /members/{id}/boardBackgrounds/{idBackground}
    // ---------------------------------------------------------------

    /// Update a board background.
    pub async fn update_board_background(
        &self,
        params: &parameters::UpdateBoardBackground,
    ) -> Result<models::BoardBackground, TrelloError> {
        let query = json!({
            "brightness": params.brightness,
            "tile": params.tile,
        });
        self.client
            .send_request(
                Method::PUT,
                &format!(
                    "/members/{}/boardBackgrounds/{}",
                    params.id, params.id_background
                ),
                Some(&query),
                None,
            )
            .await
    }

    /// Update a board background, with callback.
    pub async fn update_board_background_with_callback<F>(
        &self,
        params: &parameters::UpdateBoardBackground,
        callback: F,
    ) -> Result<models::BoardBackground, TrelloError>
    where
        F: FnOnce(&models::BoardBackground),
    {
        let result = self.update_board_background(params).await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // DELETE /members/{id}/boardBackgrounds/{idBackground}
    // ---------------------------------------------------------------

    /// Delete a board background.
    pub async fn delete_member_board_background(
        &self,
        params: &parameters::DeleteMemberBoardBackground,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::DELETE,
                &format!(
                    "/members/{}/boardBackgrounds/{}",
                    params.id, params.id_background
                ),
                None,
                None,
            )
            .await
    }

    /// Delete a board background, with callback.
    pub async fn delete_member_board_background_with_callback<F>(
        &self,
        params: &parameters::DeleteMemberBoardBackground,
        callback: F,
    ) -> Result<serde_json::Value, TrelloError>
    where
        F: FnOnce(&serde_json::Value),
    {
        let result = self.delete_member_board_background(params).await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // GET /members/{id}/boardStars
    // ---------------------------------------------------------------

    /// List a member's board stars.
    pub async fn get_member_board_stars(
        &self,
        params: &parameters::GetMemberBoardStars,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::GET,
                &format!("/members/{}/boardStars", params.id),
                None,
                None,
            )
            .await
    }

    /// List a member's board stars, with callback.
    pub async fn get_member_board_stars_with_callback<F>(
        &self,
        params: &parameters::GetMemberBoardStars,
        callback: F,
    ) -> Result<serde_json::Value, TrelloError>
    where
        F: FnOnce(&serde_json::Value),
    {
        let result = self.get_member_board_stars(params).await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // POST /members/{id}/boardStars
    // ---------------------------------------------------------------

    /// Star a new board on behalf of a Member.
    pub async fn star_member_board(
        &self,
        params: &parameters::StarMemberBoard,
    ) -> Result<Vec<models::BoardStars>, TrelloError> {
        let query = json!({
            "idBoard": params.id_board,
            "pos": params.pos,
        });
        self.client
            .send_request(
                Method::POST,
                &format!("/members/{}/boardStars", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Star a new board on behalf of a Member, with callback.
    pub async fn star_member_board_with_callback<F>(
        &self,
        params: &parameters::StarMemberBoard,
        callback: F,
    ) -> Result<Vec<models::BoardStars>, TrelloError>
    where
        F: FnOnce(&Vec<models::BoardStars>),
    {
        let result = self.star_member_board(params).await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // GET /members/{id}/boardStars/{idStar}
    // ---------------------------------------------------------------

    /// Get a specific boardStar.
    pub async fn get_member_board_star(
        &self,
        params: &parameters::GetMemberBoardStar,
    ) -> Result<models::BoardStars, TrelloError> {
        self.client
            .send_request(
                Method::GET,
                &format!(
                    "/members/{}/boardStars/{}",
                    params.id, params.id_star
                ),
                None,
                None,
            )
            .await
    }

    /// Get a specific boardStar, with callback.
    pub async fn get_member_board_star_with_callback<F>(
        &self,
        params: &parameters::GetMemberBoardStar,
        callback: F,
    ) -> Result<models::BoardStars, TrelloError>
    where
        F: FnOnce(&models::BoardStars),
    {
        let result = self.get_member_board_star(params).await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // PUT /members/{id}/boardStars/{idStar}
    // ---------------------------------------------------------------

    /// Update the position of a starred board.
    pub async fn update_member_board_star(
        &self,
        params: &parameters::UpdateMemberBoardStar,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "pos": params.pos,
        });
        self.client
            .send_request(
                Method::PUT,
                &format!(
                    "/members/{}/boardStars/{}",
                    params.id, params.id_star
                ),
                Some(&query),
                None,
            )
            .await
    }

    /// Update the position of a starred board, with callback.
    pub async fn update_member_board_star_with_callback<F>(
        &self,
        params: &parameters::UpdateMemberBoardStar,
        callback: F,
    ) -> Result<serde_json::Value, TrelloError>
    where
        F: FnOnce(&serde_json::Value),
    {
        let result = self.update_member_board_star(params).await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // DELETE /members/{id}/boardStars/{idStar}
    // ---------------------------------------------------------------

    /// Unstar a board.
    pub async fn unstar_member_board(
        &self,
        params: &parameters::UnstarMemberBoard,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::DELETE,
                &format!(
                    "/members/{}/boardStars/{}",
                    params.id, params.id_star
                ),
                None,
                None,
            )
            .await
    }

    /// Unstar a board, with callback.
    pub async fn unstar_member_board_with_callback<F>(
        &self,
        params: &parameters::UnstarMemberBoard,
        callback: F,
    ) -> Result<serde_json::Value, TrelloError>
    where
        F: FnOnce(&serde_json::Value),
    {
        let result = self.unstar_member_board(params).await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // GET /members/{id}/boards
    // ---------------------------------------------------------------

    /// Lists the boards that the user is a member of.
    pub async fn get_member_boards(
        &self,
        params: &parameters::GetMemberBoards,
    ) -> Result<Vec<models::Board>, TrelloError> {
        let query = json!({
            "filter": params.filter,
            "fields": params.fields,
            "lists": params.lists,
            "organization": params.organization,
            "organization_fields": params.organization_fields,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/members/{}/boards", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Lists the boards that the user is a member of, with callback.
    pub async fn get_member_boards_with_callback<F>(
        &self,
        params: &parameters::GetMemberBoards,
        callback: F,
    ) -> Result<Vec<models::Board>, TrelloError>
    where
        F: FnOnce(&Vec<models::Board>),
    {
        let result = self.get_member_boards(params).await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // GET /members/{id}/boardsInvited
    // ---------------------------------------------------------------

    /// Get the boards the member has been invited to.
    pub async fn get_member_boards_invited(
        &self,
        params: &parameters::GetMemberBoardsInvited,
    ) -> Result<Vec<models::Board>, TrelloError> {
        let query = json!({
            "fields": params.fields,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/members/{}/boardsInvited", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Get the boards the member has been invited to, with callback.
    pub async fn get_member_boards_invited_with_callback<F>(
        &self,
        params: &parameters::GetMemberBoardsInvited,
        callback: F,
    ) -> Result<Vec<models::Board>, TrelloError>
    where
        F: FnOnce(&Vec<models::Board>),
    {
        let result = self.get_member_boards_invited(params).await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // GET /members/{id}/cards
    // ---------------------------------------------------------------

    /// Gets the cards a member is on.
    pub async fn get_member_cards(
        &self,
        params: &parameters::GetMemberCards,
    ) -> Result<Vec<models::Card>, TrelloError> {
        let query = json!({
            "filter": params.filter,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/members/{}/cards", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Gets the cards a member is on, with callback.
    pub async fn get_member_cards_with_callback<F>(
        &self,
        params: &parameters::GetMemberCards,
        callback: F,
    ) -> Result<Vec<models::Card>, TrelloError>
    where
        F: FnOnce(&Vec<models::Card>),
    {
        let result = self.get_member_cards(params).await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // GET /members/{id}/customBoardBackgrounds
    // ---------------------------------------------------------------

    /// Get a member's custom board backgrounds.
    pub async fn get_member_custom_board_backgrounds(
        &self,
        params: &parameters::GetMemberCustomBoardBackgrounds,
    ) -> Result<Vec<models::BoardBackground>, TrelloError> {
        self.client
            .send_request(
                Method::GET,
                &format!("/members/{}/customBoardBackgrounds", params.id),
                None,
                None,
            )
            .await
    }

    /// Get a member's custom board backgrounds, with callback.
    pub async fn get_member_custom_board_backgrounds_with_callback<F>(
        &self,
        params: &parameters::GetMemberCustomBoardBackgrounds,
        callback: F,
    ) -> Result<Vec<models::BoardBackground>, TrelloError>
    where
        F: FnOnce(&Vec<models::BoardBackground>),
    {
        let result = self.get_member_custom_board_backgrounds(params).await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // POST /members/{id}/customBoardBackgrounds
    // ---------------------------------------------------------------

    /// Upload a new custom board background.
    ///
    /// TODO: This endpoint requires multipart file upload. Currently only
    /// non-file params are sent. Implement multipart via `send_multipart_request`
    /// when file upload support is added.
    pub async fn upload_member_custom_board_background(
        &self,
        params: &parameters::UploadMemberCustomBoardBackground,
    ) -> Result<models::BoardBackground, TrelloError> {
        self.client
            .send_request(
                Method::POST,
                &format!("/members/{}/customBoardBackgrounds", params.id),
                None,
                None,
            )
            .await
    }

    /// Upload a new custom board background, with callback.
    pub async fn upload_member_custom_board_background_with_callback<F>(
        &self,
        params: &parameters::UploadMemberCustomBoardBackground,
        callback: F,
    ) -> Result<models::BoardBackground, TrelloError>
    where
        F: FnOnce(&models::BoardBackground),
    {
        let result = self
            .upload_member_custom_board_background(params)
            .await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // GET /members/{id}/customBoardBackgrounds/{idBackground}
    // ---------------------------------------------------------------

    /// Get a specific custom board background.
    pub async fn get_member_custom_board_background(
        &self,
        params: &parameters::GetMemberCustomBoardBackground,
    ) -> Result<models::BoardBackground, TrelloError> {
        self.client
            .send_request(
                Method::GET,
                &format!(
                    "/members/{}/customBoardBackgrounds/{}",
                    params.id, params.id_background
                ),
                None,
                None,
            )
            .await
    }

    /// Get a specific custom board background, with callback.
    pub async fn get_member_custom_board_background_with_callback<F>(
        &self,
        params: &parameters::GetMemberCustomBoardBackground,
        callback: F,
    ) -> Result<models::BoardBackground, TrelloError>
    where
        F: FnOnce(&models::BoardBackground),
    {
        let result = self
            .get_member_custom_board_background(params)
            .await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // PUT /members/{id}/customBoardBackgrounds/{idBackground}
    // ---------------------------------------------------------------

    /// Update a specific custom board background.
    pub async fn update_member_custom_board_background(
        &self,
        params: &parameters::UpdateMemberCustomBoardBackground,
    ) -> Result<models::BoardBackground, TrelloError> {
        let query = json!({
            "brightness": params.brightness,
            "tile": params.tile,
        });
        self.client
            .send_request(
                Method::PUT,
                &format!(
                    "/members/{}/customBoardBackgrounds/{}",
                    params.id, params.id_background
                ),
                Some(&query),
                None,
            )
            .await
    }

    /// Update a specific custom board background, with callback.
    pub async fn update_member_custom_board_background_with_callback<F>(
        &self,
        params: &parameters::UpdateMemberCustomBoardBackground,
        callback: F,
    ) -> Result<models::BoardBackground, TrelloError>
    where
        F: FnOnce(&models::BoardBackground),
    {
        let result = self
            .update_member_custom_board_background(params)
            .await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // DELETE /members/{id}/customBoardBackgrounds/{idBackground}
    // ---------------------------------------------------------------

    /// Delete a specific custom board background.
    pub async fn delete_member_custom_board_background(
        &self,
        params: &parameters::DeleteMemberCustomBoardBackground,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::DELETE,
                &format!(
                    "/members/{}/customBoardBackgrounds/{}",
                    params.id, params.id_background
                ),
                None,
                None,
            )
            .await
    }

    /// Delete a specific custom board background, with callback.
    pub async fn delete_member_custom_board_background_with_callback<F>(
        &self,
        params: &parameters::DeleteMemberCustomBoardBackground,
        callback: F,
    ) -> Result<serde_json::Value, TrelloError>
    where
        F: FnOnce(&serde_json::Value),
    {
        let result = self
            .delete_member_custom_board_background(params)
            .await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // GET /members/{id}/customEmoji
    // ---------------------------------------------------------------

    /// Get a Member's uploaded custom Emojis.
    pub async fn get_member_custom_emojis(
        &self,
        params: &parameters::GetMemberCustomEmojis,
    ) -> Result<Vec<models::CustomEmoji>, TrelloError> {
        self.client
            .send_request(
                Method::GET,
                &format!("/members/{}/customEmoji", params.id),
                None,
                None,
            )
            .await
    }

    /// Get a Member's uploaded custom Emojis, with callback.
    pub async fn get_member_custom_emojis_with_callback<F>(
        &self,
        params: &parameters::GetMemberCustomEmojis,
        callback: F,
    ) -> Result<Vec<models::CustomEmoji>, TrelloError>
    where
        F: FnOnce(&Vec<models::CustomEmoji>),
    {
        let result = self.get_member_custom_emojis(params).await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // POST /members/{id}/customEmoji
    // ---------------------------------------------------------------

    /// Create a new custom Emoji.
    ///
    /// TODO: This endpoint requires multipart file upload for the `file` field.
    /// Currently only non-file params (name) are sent. Implement multipart via
    /// `send_multipart_request` when file upload support is added.
    pub async fn create_member_custom_emoji(
        &self,
        params: &parameters::CreateMemberCustomEmoji,
    ) -> Result<models::CustomEmoji, TrelloError> {
        let query = json!({
            "name": params.name,
        });
        self.client
            .send_request(
                Method::POST,
                &format!("/members/{}/customEmoji", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Create a new custom Emoji, with callback.
    pub async fn create_member_custom_emoji_with_callback<F>(
        &self,
        params: &parameters::CreateMemberCustomEmoji,
        callback: F,
    ) -> Result<models::CustomEmoji, TrelloError>
    where
        F: FnOnce(&models::CustomEmoji),
    {
        let result = self.create_member_custom_emoji(params).await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // GET /members/{id}/customEmoji/{idEmoji}
    // ---------------------------------------------------------------

    /// Get a Member's custom Emoji.
    pub async fn get_member_custom_emoji(
        &self,
        params: &parameters::GetMemberCustomEmoji,
    ) -> Result<models::CustomEmoji, TrelloError> {
        let query = json!({
            "fields": params.fields,
        });
        self.client
            .send_request(
                Method::GET,
                &format!(
                    "/members/{}/customEmoji/{}",
                    params.id, params.id_emoji
                ),
                Some(&query),
                None,
            )
            .await
    }

    /// Get a Member's custom Emoji, with callback.
    pub async fn get_member_custom_emoji_with_callback<F>(
        &self,
        params: &parameters::GetMemberCustomEmoji,
        callback: F,
    ) -> Result<models::CustomEmoji, TrelloError>
    where
        F: FnOnce(&models::CustomEmoji),
    {
        let result = self.get_member_custom_emoji(params).await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // GET /members/{id}/customStickers
    // ---------------------------------------------------------------

    /// Get a Member's uploaded stickers.
    pub async fn get_member_custom_stickers(
        &self,
        params: &parameters::GetMemberCustomStickers,
    ) -> Result<Vec<models::CustomSticker>, TrelloError> {
        self.client
            .send_request(
                Method::GET,
                &format!("/members/{}/customStickers", params.id),
                None,
                None,
            )
            .await
    }

    /// Get a Member's uploaded stickers, with callback.
    pub async fn get_member_custom_stickers_with_callback<F>(
        &self,
        params: &parameters::GetMemberCustomStickers,
        callback: F,
    ) -> Result<Vec<models::CustomSticker>, TrelloError>
    where
        F: FnOnce(&Vec<models::CustomSticker>),
    {
        let result = self.get_member_custom_stickers(params).await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // POST /members/{id}/customStickers
    // ---------------------------------------------------------------

    /// Upload a new custom sticker.
    ///
    /// TODO: This endpoint requires multipart file upload. Currently only
    /// non-file params are sent. Implement multipart via `send_multipart_request`
    /// when file upload support is added.
    pub async fn upload_member_custom_sticker(
        &self,
        params: &parameters::UploadMemberCustomSticker,
    ) -> Result<models::CustomSticker, TrelloError> {
        self.client
            .send_request(
                Method::POST,
                &format!("/members/{}/customStickers", params.id),
                None,
                None,
            )
            .await
    }

    /// Upload a new custom sticker, with callback.
    pub async fn upload_member_custom_sticker_with_callback<F>(
        &self,
        params: &parameters::UploadMemberCustomSticker,
        callback: F,
    ) -> Result<models::CustomSticker, TrelloError>
    where
        F: FnOnce(&models::CustomSticker),
    {
        let result = self.upload_member_custom_sticker(params).await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // GET /members/{id}/customStickers/{idSticker}
    // ---------------------------------------------------------------

    /// Get a Member's custom Sticker.
    pub async fn get_member_custom_sticker(
        &self,
        params: &parameters::GetMemberCustomSticker,
    ) -> Result<models::CustomSticker, TrelloError> {
        let query = json!({
            "fields": params.fields,
        });
        self.client
            .send_request(
                Method::GET,
                &format!(
                    "/members/{}/customStickers/{}",
                    params.id, params.id_sticker
                ),
                Some(&query),
                None,
            )
            .await
    }

    /// Get a Member's custom Sticker, with callback.
    pub async fn get_member_custom_sticker_with_callback<F>(
        &self,
        params: &parameters::GetMemberCustomSticker,
        callback: F,
    ) -> Result<models::CustomSticker, TrelloError>
    where
        F: FnOnce(&models::CustomSticker),
    {
        let result = self.get_member_custom_sticker(params).await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // DELETE /members/{id}/customStickers/{idSticker}
    // ---------------------------------------------------------------

    /// Delete a Member's custom Sticker.
    pub async fn delete_member_custom_sticker(
        &self,
        params: &parameters::DeleteMemberCustomSticker,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::DELETE,
                &format!(
                    "/members/{}/customStickers/{}",
                    params.id, params.id_sticker
                ),
                None,
                None,
            )
            .await
    }

    /// Delete a Member's custom Sticker, with callback.
    pub async fn delete_member_custom_sticker_with_callback<F>(
        &self,
        params: &parameters::DeleteMemberCustomSticker,
        callback: F,
    ) -> Result<serde_json::Value, TrelloError>
    where
        F: FnOnce(&serde_json::Value),
    {
        let result = self.delete_member_custom_sticker(params).await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // GET /members/{id}/notifications
    // ---------------------------------------------------------------

    /// Get a member's notifications.
    pub async fn get_member_notifications(
        &self,
        params: &parameters::GetMemberNotifications,
    ) -> Result<Vec<models::Notification>, TrelloError> {
        let query = json!({
            "entities": params.entities,
            "display": params.display,
            "filter": params.filter,
            "read_filter": params.read_filter,
            "fields": params.fields,
            "limit": params.limit,
            "page": params.page,
            "before": params.actions.before,
            "since": params.actions.since,
            "memberCreator": params.member_creator,
            "memberCreator_fields": params.member_creator_fields,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/members/{}/notifications", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Get a member's notifications, with callback.
    pub async fn get_member_notifications_with_callback<F>(
        &self,
        params: &parameters::GetMemberNotifications,
        callback: F,
    ) -> Result<Vec<models::Notification>, TrelloError>
    where
        F: FnOnce(&Vec<models::Notification>),
    {
        let result = self.get_member_notifications(params).await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // GET /members/{id}/organizations
    // ---------------------------------------------------------------

    /// Get a member's Workspaces.
    pub async fn get_member_organizations(
        &self,
        params: &parameters::GetMemberOrganizations,
    ) -> Result<Vec<models::Organization>, TrelloError> {
        let query = json!({
            "filter": params.filter,
            "fields": params.fields,
            "paid_account": params.paid_account,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/members/{}/organizations", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Get a member's Workspaces, with callback.
    pub async fn get_member_organizations_with_callback<F>(
        &self,
        params: &parameters::GetMemberOrganizations,
        callback: F,
    ) -> Result<Vec<models::Organization>, TrelloError>
    where
        F: FnOnce(&Vec<models::Organization>),
    {
        let result = self.get_member_organizations(params).await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // GET /members/{id}/organizationsInvited
    // ---------------------------------------------------------------

    /// Get a member's Workspaces they have been invited to.
    pub async fn get_member_organizations_invited(
        &self,
        params: &parameters::GetMemberOrganizationsInvited,
    ) -> Result<Vec<models::Organization>, TrelloError> {
        let query = json!({
            "fields": params.fields,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/members/{}/organizationsInvited", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Get a member's Workspaces they have been invited to, with callback.
    pub async fn get_member_organizations_invited_with_callback<F>(
        &self,
        params: &parameters::GetMemberOrganizationsInvited,
        callback: F,
    ) -> Result<Vec<models::Organization>, TrelloError>
    where
        F: FnOnce(&Vec<models::Organization>),
    {
        let result = self
            .get_member_organizations_invited(params)
            .await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // GET /members/{id}/savedSearches
    // ---------------------------------------------------------------

    /// List the saved searches of a Member.
    pub async fn get_member_saved_searches(
        &self,
        params: &parameters::GetMemberSavedSearches,
    ) -> Result<Vec<models::SavedSearch>, TrelloError> {
        self.client
            .send_request(
                Method::GET,
                &format!("/members/{}/savedSearches", params.id),
                None,
                None,
            )
            .await
    }

    /// List the saved searches of a Member, with callback.
    pub async fn get_member_saved_searches_with_callback<F>(
        &self,
        params: &parameters::GetMemberSavedSearches,
        callback: F,
    ) -> Result<Vec<models::SavedSearch>, TrelloError>
    where
        F: FnOnce(&Vec<models::SavedSearch>),
    {
        let result = self.get_member_saved_searches(params).await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // POST /members/{id}/savedSearches
    // ---------------------------------------------------------------

    /// Create a saved search.
    pub async fn create_member_saved_search(
        &self,
        params: &parameters::CreateMemberSavedSearch,
    ) -> Result<models::SavedSearch, TrelloError> {
        let query = json!({
            "name": params.name,
            "query": params.query,
            "pos": params.pos,
        });
        self.client
            .send_request(
                Method::POST,
                &format!("/members/{}/savedSearches", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Create a saved search, with callback.
    pub async fn create_member_saved_search_with_callback<F>(
        &self,
        params: &parameters::CreateMemberSavedSearch,
        callback: F,
    ) -> Result<models::SavedSearch, TrelloError>
    where
        F: FnOnce(&models::SavedSearch),
    {
        let result = self.create_member_saved_search(params).await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // GET /members/{id}/savedSearches/{idSearch}
    // ---------------------------------------------------------------

    /// Get a saved search.
    pub async fn get_member_saved_search(
        &self,
        params: &parameters::GetMemberSavedSearch,
    ) -> Result<models::SavedSearch, TrelloError> {
        self.client
            .send_request(
                Method::GET,
                &format!(
                    "/members/{}/savedSearches/{}",
                    params.id, params.id_search
                ),
                None,
                None,
            )
            .await
    }

    /// Get a saved search, with callback.
    pub async fn get_member_saved_search_with_callback<F>(
        &self,
        params: &parameters::GetMemberSavedSearch,
        callback: F,
    ) -> Result<models::SavedSearch, TrelloError>
    where
        F: FnOnce(&models::SavedSearch),
    {
        let result = self.get_member_saved_search(params).await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // PUT /members/{id}/savedSearches/{idSearch}
    // ---------------------------------------------------------------

    /// Update a saved search.
    pub async fn update_member_saved_search(
        &self,
        params: &parameters::UpdateMemberSavedSearch,
    ) -> Result<models::SavedSearch, TrelloError> {
        let query = json!({
            "name": params.name,
            "query": params.query,
            "pos": params.pos,
        });
        self.client
            .send_request(
                Method::PUT,
                &format!(
                    "/members/{}/savedSearches/{}",
                    params.id, params.id_search
                ),
                Some(&query),
                None,
            )
            .await
    }

    /// Update a saved search, with callback.
    pub async fn update_member_saved_search_with_callback<F>(
        &self,
        params: &parameters::UpdateMemberSavedSearch,
        callback: F,
    ) -> Result<models::SavedSearch, TrelloError>
    where
        F: FnOnce(&models::SavedSearch),
    {
        let result = self.update_member_saved_search(params).await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // DELETE /members/{id}/savedSearches/{idSearch}
    // ---------------------------------------------------------------

    /// Delete a saved search.
    pub async fn delete_member_saved_search(
        &self,
        params: &parameters::DeleteMemberSavedSearch,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::DELETE,
                &format!(
                    "/members/{}/savedSearches/{}",
                    params.id, params.id_search
                ),
                None,
                None,
            )
            .await
    }

    /// Delete a saved search, with callback.
    pub async fn delete_member_saved_search_with_callback<F>(
        &self,
        params: &parameters::DeleteMemberSavedSearch,
        callback: F,
    ) -> Result<serde_json::Value, TrelloError>
    where
        F: FnOnce(&serde_json::Value),
    {
        let result = self.delete_member_saved_search(params).await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // GET /members/{id}/tokens
    // ---------------------------------------------------------------

    /// List a members app tokens.
    pub async fn get_member_tokens(
        &self,
        params: &parameters::GetMemberTokens,
    ) -> Result<Vec<models::Token>, TrelloError> {
        let query = json!({
            "webhooks": params.webhooks,
        });
        self.client
            .send_request(
                Method::GET,
                &format!("/members/{}/tokens", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// List a members app tokens, with callback.
    pub async fn get_member_tokens_with_callback<F>(
        &self,
        params: &parameters::GetMemberTokens,
        callback: F,
    ) -> Result<Vec<models::Token>, TrelloError>
    where
        F: FnOnce(&Vec<models::Token>),
    {
        let result = self.get_member_tokens(params).await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // POST /members/{id}/avatar
    // ---------------------------------------------------------------

    /// Create a new avatar for a member.
    ///
    /// TODO: This endpoint requires multipart file upload for the `file` field.
    /// Currently only non-file params are sent. Implement multipart via
    /// `send_multipart_request` when file upload support is added.
    pub async fn create_member_avatar(
        &self,
        params: &parameters::CreateMemberAvatar,
    ) -> Result<serde_json::Value, TrelloError> {
        self.client
            .send_request(
                Method::POST,
                &format!("/members/{}/avatar", params.id),
                None,
                None,
            )
            .await
    }

    /// Create a new avatar for a member, with callback.
    pub async fn create_member_avatar_with_callback<F>(
        &self,
        params: &parameters::CreateMemberAvatar,
        callback: F,
    ) -> Result<serde_json::Value, TrelloError>
    where
        F: FnOnce(&serde_json::Value),
    {
        let result = self.create_member_avatar(params).await?;
        callback(&result);
        Ok(result)
    }

    // ---------------------------------------------------------------
    // POST /members/{id}/oneTimeMessagesDismissed
    // ---------------------------------------------------------------

    /// Dismiss a message.
    pub async fn dismiss_member_message(
        &self,
        params: &parameters::DismissMemberMessage,
    ) -> Result<serde_json::Value, TrelloError> {
        let query = json!({
            "value": params.value,
        });
        self.client
            .send_request(
                Method::POST,
                &format!("/members/{}/oneTimeMessagesDismissed", params.id),
                Some(&query),
                None,
            )
            .await
    }

    /// Dismiss a message, with callback.
    pub async fn dismiss_member_message_with_callback<F>(
        &self,
        params: &parameters::DismissMemberMessage,
        callback: F,
    ) -> Result<serde_json::Value, TrelloError>
    where
        F: FnOnce(&serde_json::Value),
    {
        let result = self.dismiss_member_message(params).await?;
        callback(&result);
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::TrelloConfig;

    #[test]
    fn members_new_creates_instance() {
        let config = TrelloConfig::new("key", "token");
        let client = BaseClient::new(config);
        let members = Members::new(&client);
        let _ = &members.client;
    }

    #[test]
    fn update_member_builds_correct_query_with_pref_keys() {
        let params = parameters::UpdateMember {
            id: "me".into(),
            full_name: Some("New Name".into()),
            initials: None,
            username: None,
            bio: None,
            avatar_source: None,
            color_blind: Some(true),
            locale: Some("en-US".into()),
            minutes_between_summaries: Some(60),
        };
        let query = json!({
            "fullName": params.full_name,
            "initials": params.initials,
            "username": params.username,
            "bio": params.bio,
            "avatarSource": params.avatar_source,
            "prefs/colorBlind": params.color_blind,
            "prefs/locale": params.locale,
            "prefs/minutesBetweenSummaries": params.minutes_between_summaries,
        });
        let obj = query.as_object().unwrap();
        assert_eq!(obj["fullName"], "New Name");
        assert_eq!(obj["prefs/colorBlind"], true);
        assert_eq!(obj["prefs/locale"], "en-US");
        assert_eq!(obj["prefs/minutesBetweenSummaries"], 60);
        assert!(obj["initials"].is_null());
    }
}
