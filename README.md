# trello-api

A comprehensive, async Rust client for the [Trello REST API](https://developer.atlassian.com/cloud/trello/rest/).

Pure Rust port of [trello.js](https://www.npmjs.com/package/trello.js) with 500+ typed API methods across 17 endpoint groups. Designed for Tauri applications and other Rust projects that need Trello integration without a Node.js dependency.

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
trello-api = { path = "../trello-sdk-rs" }
```

## Quick Start

```rust
use trello_api::{TrelloClient, TrelloConfig};

#[tokio::main]
async fn main() -> Result<(), trello_api::TrelloError> {
    let client = TrelloClient::new(TrelloConfig::new("your_api_key", "your_api_token"));

    // Access any of the 17 API groups
    let board = client.boards().get_board(&trello_api::parameters::GetBoard {
        id: "board_id".into(),
        ..Default::default()
    }).await?;

    Ok(())
}
```

## Architecture

```
+------------------------------------------------------+
|  Layer 3: trello-sync (future)                       |
|  SQLite persistence, sync engine, conflict resolution |
+------------------------------------------------------+
|  Layer 2: trello-sdk (future)                        |
|  Pagination, batch ops, rate limiting                 |
+------------------------------------------------------+
|  Layer 1: trello-api (this crate)                    |
|  HTTP client, typed models, parameter structs,        |
|  auth injection, middleware hooks                     |
+------------------------------------------------------+
```

### Key Components

- **`TrelloClient`** -- Main facade providing access to all API groups
- **`BaseClient`** -- Low-level HTTP client with auth injection and error mapping
- **`TrelloConfig`** -- Configuration with API key, token, and optional middleware
- **`models`** -- Typed response structs for all Trello resources
- **`parameters`** -- Typed request parameter structs for all endpoints

## API Groups

| Group | Methods | Description |
|-------|---------|-------------|
| Actions | Audit log entries |
| Applications | Power-Up management |
| Batch | Batch API requests |
| Boards | Board CRUD and settings |
| Cards | Card CRUD, attachments, comments |
| Checklists | Checklist and check item management |
| Custom Fields | Custom field definitions and values |
| Emoji | Emoji reactions |
| Enterprises | Enterprise administration |
| Labels | Label CRUD |
| Lists | List CRUD and ordering |
| Members | Member profiles and settings |
| Notifications | Notification management |
| Organizations | Workspace management |
| Plugins | Power-Up listings |
| Search | Full-text search |
| Tokens | Token management |
| Webhooks | Webhook CRUD |

## Middleware

Attach observer callbacks for logging or telemetry:

```rust
use trello_api::{TrelloClient, TrelloConfig};

let config = TrelloConfig::builder()
    .key("your_api_key")
    .token("your_api_token")
    .on_response(|data| println!("Response: {}", data))
    .on_error(|err| eprintln!("Error: {}", err))
    .build();

let client = TrelloClient::new(config);
```

## License

MIT
