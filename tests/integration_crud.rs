//! Integration tests for Trello CRUD operations against the live API.
//!
//! Requires `TRELLO_API_KEY` and `TRELLO_TOKEN` environment variables
//! (loaded from `.env` at the repo root).
//!
//! Run with: `cargo test --test integration_crud`

use trello_api::{TrelloClient, TrelloConfig};

fn setup_client() -> TrelloClient {
    dotenvy::dotenv().ok();
    let api_key =
        std::env::var("TRELLO_API_KEY").expect("TRELLO_API_KEY must be set in .env");
    let token =
        std::env::var("TRELLO_TOKEN").expect("TRELLO_TOKEN must be set in .env");
    TrelloClient::new(TrelloConfig::new(&api_key, &token))
}

#[tokio::test]
async fn crud_board_list_card_checklist_label() {
    let client = setup_client();

    // ── 1. Create a board ──────────────────────────────────────────────
    let board = client
        .boards()
        .create_board(&trello_api::parameters::CreateBoard {
            name: "Integration Test Board".into(),
            default_labels: Some(false),
            default_lists: Some(false),
            desc: Some("Created by integration test".into()),
            id_organization: None,
            id_board_source: None,
            keep_from_source: None,
            power_ups: None,
            prefs: None,
            prefs_permission_level: None,
            prefs_voting: None,
            prefs_comments: None,
            prefs_invitations: None,
            prefs_self_join: None,
            prefs_card_covers: None,
            prefs_background: None,
            prefs_card_aging: None,
        })
        .await
        .expect("create_board failed");

    let board_id = board.id.to_string();
    assert!(!board_id.is_empty(), "board id should not be empty");
    assert_eq!(board.name.as_deref(), Some("Integration Test Board"));

    // ── 2. Create a list in the board ──────────────────────────────────
    let list = client
        .lists()
        .create_list(&trello_api::parameters::CreateList {
            name: "Test List".into(),
            id_board: board_id.clone(),
            id_list_source: None,
            pos: None,
        })
        .await
        .expect("create_list failed");

    let list_id = list.id.to_string();
    assert!(!list_id.is_empty(), "list id should not be empty");
    assert_eq!(list.name, "Test List");

    // ── 3. Create a card in the list ───────────────────────────────────
    let card = client
        .cards()
        .create_card(&trello_api::parameters::CreateCard {
            id_list: list_id.clone(),
            name: Some("Test Card".into()),
            desc: Some("Card for integration testing".into()),
            pos: None,
            due: None,
            due_complete: None,
            id_members: None,
            id_labels: None,
            url_source: None,
            file_source: None,
            mime_type: None,
            id_card_source: None,
            keep_from_source: None,
            address: None,
            location_name: None,
            coordinates: None,
        })
        .await
        .expect("create_card failed");

    let card_id = card.id.to_string();
    assert!(!card_id.is_empty(), "card id should not be empty");
    assert_eq!(card.name, "Test Card");

    // ── 4. Add a checklist to the card ─────────────────────────────────
    let checklist_resp: serde_json::Value = client
        .checklists()
        .create_checklist(&trello_api::parameters::CreateChecklist {
            id_card: card_id.clone(),
            name: Some("Test Checklist".into()),
            pos: None,
            id_checklist_source: None,
        })
        .await
        .expect("create_checklist failed");

    let checklist_id = checklist_resp["id"]
        .as_str()
        .expect("checklist response should contain id")
        .to_string();
    assert!(!checklist_id.is_empty());
    assert_eq!(checklist_resp["name"].as_str(), Some("Test Checklist"));

    // ── 5. Add a due date to the card ──────────────────────────────────
    let updated_card = client
        .cards()
        .update_card(&trello_api::parameters::UpdateCard {
            id: card_id.clone(),
            name: None,
            desc: None,
            closed: None,
            id_members: None,
            id_attachment_cover: None,
            id_list: None,
            id_labels: None,
            id_board: None,
            pos: None,
            due: Some("2099-12-31T23:59:59.000Z".into()),
            due_complete: None,
            subscribed: None,
            address: None,
            location_name: None,
            coordinates: None,
            cover: None,
        })
        .await
        .expect("update_card (set due date) failed");

    assert!(
        updated_card.due.is_some(),
        "card should have a due date after update"
    );

    // ── 6. Create a label on the board and add it to the card ──────────
    let label_resp: serde_json::Value = client
        .labels()
        .create_label(&trello_api::parameters::CreateLabel {
            name: "Test Label".into(),
            color: "green".into(),
            id_board: board_id.clone(),
        })
        .await
        .expect("create_label failed");

    let label_id = label_resp["id"]
        .as_str()
        .expect("label response should contain id")
        .to_string();
    assert!(!label_id.is_empty());

    let _add_label_resp = client
        .cards()
        .add_card_label(&trello_api::parameters::AddCardLabel {
            id: card_id.clone(),
            value: Some(label_id.clone()),
        })
        .await
        .expect("add_card_label failed");

    // Verify the label is on the card
    let fetched_card = client
        .cards()
        .get_card(&trello_api::parameters::GetCard {
            id: card_id.clone(),
            fields: None,
            actions: None,
            attachments: None,
            attachment_fields: None,
            members: None,
            member_fields: None,
            members_voted: None,
            member_voted_fields: None,
            check_item_states: None,
            checklists: None,
            checklist_fields: None,
            board: None,
            board_fields: None,
            list: None,
            plugin_data: None,
            stickers: None,
            sticker_fields: None,
            custom_field_items: None,
        })
        .await
        .expect("get_card failed");

    assert!(
        fetched_card.id_labels.contains(&label_id),
        "card should contain the label we added"
    );

    // ── 7. Delete the card ─────────────────────────────────────────────
    let _deleted = client
        .cards()
        .delete_card(&trello_api::parameters::DeleteCard {
            id: card_id.clone(),
        })
        .await
        .expect("delete_card failed");

    // Verify the card is gone (get should fail)
    let get_deleted = client
        .cards()
        .get_card(&trello_api::parameters::GetCard {
            id: card_id,
            fields: None,
            actions: None,
            attachments: None,
            attachment_fields: None,
            members: None,
            member_fields: None,
            members_voted: None,
            member_voted_fields: None,
            check_item_states: None,
            checklists: None,
            checklist_fields: None,
            board: None,
            board_fields: None,
            list: None,
            plugin_data: None,
            stickers: None,
            sticker_fields: None,
            custom_field_items: None,
        })
        .await;
    assert!(
        get_deleted.is_err(),
        "get_card should fail after deletion"
    );

    // ── 8. Archive (close) the list ────────────────────────────────────
    let archive_resp = client
        .lists()
        .update_list(&trello_api::parameters::UpdateList {
            id: list_id.clone(),
            name: None,
            closed: Some(true),
            id_board: None,
            pos: None,
            subscribed: None,
        })
        .await
        .expect("update_list (archive) failed");

    assert_eq!(
        archive_resp["closed"].as_bool(),
        Some(true),
        "list should be archived"
    );

    // ── 9. Close the board ──────────────────────────────────────────────
    let _close_resp = client
        .boards()
        .update_board(&trello_api::parameters::UpdateBoard {
            id: board_id.clone(),
            name: None,
            desc: None,
            closed: Some(true),
            subscribed: None,
            id_organization: None,
            prefs: None,
            label_names: None,
            permission_level: None,
            self_join: None,
            card_covers: None,
            hide_votes: None,
            invitations: None,
            voting: None,
            comments: None,
            background: None,
            card_aging: None,
            calendar_feed_enabled: None,
            green: None,
            yellow: None,
            orange: None,
            red: None,
            purple: None,
            blue: None,
        })
        .await
        .expect("update_board (close) failed");

    // Verify the board is closed
    let closed_board = client
        .boards()
        .get_board(&trello_api::parameters::GetBoard {
            id: board_id,
            actions: None,
            board_stars: None,
            cards: None,
            card: None,
            card_plugin_data: None,
            checklists: None,
            custom_fields: None,
            fields: None,
            labels: None,
            lists: None,
            members: None,
            memberships: None,
            plugin_data: None,
            organization: None,
            organization_plugin_data: None,
            my_prefs: None,
            tags: None,
        })
        .await
        .expect("get_board after close failed");

    assert_eq!(
        closed_board.closed,
        Some(true),
        "board should be closed"
    );
}
