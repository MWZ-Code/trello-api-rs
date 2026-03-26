//! # trello-api
//!
//! A comprehensive, async Rust client for the [Trello REST API](https://developer.atlassian.com/cloud/trello/rest/).
//!
//! This crate provides typed request/response models and an async HTTP client
//! covering all Trello API endpoints (500+ methods across 17 API groups). It is
//! a pure Rust port of [trello.js](https://www.npmjs.com/package/trello.js),
//! designed for use in Tauri applications and other Rust projects that need
//! Trello integration without a Node.js dependency.
//!
//! ## Quick Start
//!
//! ```rust
//! use trello_api::{TrelloClient, TrelloConfig};
//!
//! let client = TrelloClient::new(TrelloConfig::new("your_api_key", "your_api_token"));
//!
//! // Access any API group via accessor methods
//! let boards = client.boards();
//! let cards = client.cards();
//! let members = client.members();
//! ```
//!
//! ## API Groups
//!
//! The [`TrelloClient`] facade provides access to all 17 API groups:
//!
//! | Group | Accessor | Description |
//! |-------|----------|-------------|
//! | Actions | [`TrelloClient::actions`] | Audit log entries |
//! | Applications | [`TrelloClient::applications`] | Power-Up management |
//! | Batch | [`TrelloClient::batch`] | Batch API requests |
//! | Boards | [`TrelloClient::boards`] | Board CRUD and settings |
//! | Cards | [`TrelloClient::cards`] | Card CRUD, attachments, comments |
//! | Checklists | [`TrelloClient::checklists`] | Checklist and check item management |
//! | Custom Fields | [`TrelloClient::custom_fields`] | Custom field definitions and values |
//! | Emoji | [`TrelloClient::emoji`] | Emoji reactions |
//! | Enterprises | [`TrelloClient::enterprises`] | Enterprise administration |
//! | Labels | [`TrelloClient::labels`] | Label CRUD |
//! | Lists | [`TrelloClient::lists`] | List CRUD and ordering |
//! | Members | [`TrelloClient::members`] | Member profiles and settings |
//! | Notifications | [`TrelloClient::notifications`] | Notification management |
//! | Organizations | [`TrelloClient::organizations`] | Workspace management |
//! | Plugins | [`TrelloClient::plugins`] | Power-Up listings |
//! | Search | [`TrelloClient::search`] | Full-text search |
//! | Tokens | [`TrelloClient::tokens`] | Token management |
//! | Webhooks | [`TrelloClient::webhooks`] | Webhook CRUD |
//!
//! ## Architecture
//!
//! - **Layer 1 (this crate):** Low-level API client, typed models, parameter structs,
//!   authentication, custom parameter serialization, optional middleware hooks.
//! - **Layer 2 (future `trello-sdk`):** High-level SDK with pagination, batch operations,
//!   error normalization, rate limiting. Depends on `trello-api`.
//! - **Layer 3 (future `trello-sync`):** SQLite persistence, sync engine, conflict resolution,
//!   event system. Depends on `trello-api`.
//!
//! ## Middleware
//!
//! You can attach response/error observer callbacks via the config builder:
//!
//! ```rust
//! use trello_api::{TrelloClient, TrelloConfig};
//!
//! let config = TrelloConfig::builder()
//!     .key("your_api_key")
//!     .token("your_api_token")
//!     .on_response(|data| {
//!         println!("Response: {}", data);
//!     })
//!     .on_error(|err| {
//!         eprintln!("Error: {}", err);
//!     })
//!     .build();
//!
//! let client = TrelloClient::new(config);
//! ```

pub mod api;
pub mod client;
pub mod config;
pub mod error;
pub mod middleware;
pub mod models;
pub mod parameters;
pub mod serializer;

pub use client::BaseClient;
pub use client::TrelloClient;
pub use config::{TrelloConfig, TrelloConfigBuilder};
pub use error::TrelloError;
pub use middleware::Middleware;
pub use models::TrelloId;
