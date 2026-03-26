//! High-level facade client for the Trello API.

use crate::api::*;
use crate::config::TrelloConfig;
use super::BaseClient;

/// The main entry point for the Trello API.
///
/// `TrelloClient` wraps a [`BaseClient`] and provides accessor methods for all
/// 17 API groups. Each accessor borrows `self` and returns a short-lived API
/// group handle that can be used to call individual endpoints.
///
/// # Example
///
/// ```rust
/// use trello_api::{TrelloClient, TrelloConfig};
///
/// let client = TrelloClient::new(TrelloConfig::new("api_key", "api_token"));
///
/// // Access any of the 17 API groups via accessor methods
/// let _boards = client.boards();
/// let _cards = client.cards();
/// let _members = client.members();
/// ```
pub struct TrelloClient {
    base: BaseClient,
}

// Compile-time assertion that TrelloClient is Send + Sync.
const _: fn() = || {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<TrelloClient>();
};

impl TrelloClient {
    /// Create a new `TrelloClient` with the given configuration.
    pub fn new(config: TrelloConfig) -> Self {
        Self {
            base: BaseClient::new(config),
        }
    }

    /// Access the Actions API group.
    pub fn actions(&self) -> Actions<'_> {
        Actions::new(&self.base)
    }

    /// Access the Applications API group.
    pub fn applications(&self) -> Applications<'_> {
        Applications::new(&self.base)
    }

    /// Access the Batch API group.
    pub fn batch(&self) -> Batch<'_> {
        Batch::new(&self.base)
    }

    /// Access the Boards API group.
    pub fn boards(&self) -> Boards<'_> {
        Boards::new(&self.base)
    }

    /// Access the Cards API group.
    pub fn cards(&self) -> Cards<'_> {
        Cards::new(&self.base)
    }

    /// Access the Checklists API group.
    pub fn checklists(&self) -> Checklists<'_> {
        Checklists::new(&self.base)
    }

    /// Access the Custom Fields API group.
    pub fn custom_fields(&self) -> CustomFields<'_> {
        CustomFields::new(&self.base)
    }

    /// Access the Emoji API group.
    pub fn emoji(&self) -> Emoji<'_> {
        Emoji::new(&self.base)
    }

    /// Access the Enterprises API group.
    pub fn enterprises(&self) -> Enterprises<'_> {
        Enterprises::new(&self.base)
    }

    /// Access the Labels API group.
    pub fn labels(&self) -> Labels<'_> {
        Labels::new(&self.base)
    }

    /// Access the Lists API group.
    pub fn lists(&self) -> Lists<'_> {
        Lists::new(&self.base)
    }

    /// Access the Members API group.
    pub fn members(&self) -> Members<'_> {
        Members::new(&self.base)
    }

    /// Access the Notifications API group.
    pub fn notifications(&self) -> Notifications<'_> {
        Notifications::new(&self.base)
    }

    /// Access the Organizations API group.
    pub fn organizations(&self) -> Organizations<'_> {
        Organizations::new(&self.base)
    }

    /// Access the Plugins API group.
    pub fn plugins(&self) -> Plugins<'_> {
        Plugins::new(&self.base)
    }

    /// Access the Search API group.
    pub fn search(&self) -> Search<'_> {
        Search::new(&self.base)
    }

    /// Access the Tokens API group.
    pub fn tokens(&self) -> Tokens<'_> {
        Tokens::new(&self.base)
    }

    /// Access the Webhooks API group.
    pub fn webhooks(&self) -> Webhooks<'_> {
        Webhooks::new(&self.base)
    }
}

impl std::fmt::Debug for TrelloClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TrelloClient")
            .field("base", &self.base)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_client() -> TrelloClient {
        TrelloClient::new(TrelloConfig::new("test_key", "test_token"))
    }

    #[test]
    fn new_creates_client() {
        let client = test_client();
        let debug = format!("{:?}", client);
        assert!(debug.contains("TrelloClient"));
    }

    #[test]
    fn client_is_send_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<TrelloClient>();
    }

    #[test]
    fn actions_accessor_returns_correct_type() {
        let client = test_client();
        let _: Actions<'_> = client.actions();
    }

    #[test]
    fn applications_accessor_returns_correct_type() {
        let client = test_client();
        let _: Applications<'_> = client.applications();
    }

    #[test]
    fn batch_accessor_returns_correct_type() {
        let client = test_client();
        let _: Batch<'_> = client.batch();
    }

    #[test]
    fn boards_accessor_returns_correct_type() {
        let client = test_client();
        let _: Boards<'_> = client.boards();
    }

    #[test]
    fn cards_accessor_returns_correct_type() {
        let client = test_client();
        let _: Cards<'_> = client.cards();
    }

    #[test]
    fn checklists_accessor_returns_correct_type() {
        let client = test_client();
        let _: Checklists<'_> = client.checklists();
    }

    #[test]
    fn custom_fields_accessor_returns_correct_type() {
        let client = test_client();
        let _: CustomFields<'_> = client.custom_fields();
    }

    #[test]
    fn emoji_accessor_returns_correct_type() {
        let client = test_client();
        let _: Emoji<'_> = client.emoji();
    }

    #[test]
    fn enterprises_accessor_returns_correct_type() {
        let client = test_client();
        let _: Enterprises<'_> = client.enterprises();
    }

    #[test]
    fn labels_accessor_returns_correct_type() {
        let client = test_client();
        let _: Labels<'_> = client.labels();
    }

    #[test]
    fn lists_accessor_returns_correct_type() {
        let client = test_client();
        let _: Lists<'_> = client.lists();
    }

    #[test]
    fn members_accessor_returns_correct_type() {
        let client = test_client();
        let _: Members<'_> = client.members();
    }

    #[test]
    fn notifications_accessor_returns_correct_type() {
        let client = test_client();
        let _: Notifications<'_> = client.notifications();
    }

    #[test]
    fn organizations_accessor_returns_correct_type() {
        let client = test_client();
        let _: Organizations<'_> = client.organizations();
    }

    #[test]
    fn plugins_accessor_returns_correct_type() {
        let client = test_client();
        let _: Plugins<'_> = client.plugins();
    }

    #[test]
    fn search_accessor_returns_correct_type() {
        let client = test_client();
        let _: Search<'_> = client.search();
    }

    #[test]
    fn tokens_accessor_returns_correct_type() {
        let client = test_client();
        let _: Tokens<'_> = client.tokens();
    }

    #[test]
    fn webhooks_accessor_returns_correct_type() {
        let client = test_client();
        let _: Webhooks<'_> = client.webhooks();
    }
}
