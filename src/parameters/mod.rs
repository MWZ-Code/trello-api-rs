//! Typed request parameter structs for the Trello API.
//!
//! These structs correspond to the TypeScript interfaces in `trello.js/src/api/parameters/`.
//! Each struct represents the parameters for a single API endpoint.

mod actions;
mod applications;
mod batch;
mod boards;
mod cards;
mod checklists;
mod custom_fields;
mod emoji;
mod enterprises;
mod labels;
mod lists;
mod members;
mod notifications;
mod organizations;
mod plugins;
mod search;
mod tokens;
mod webhooks;

pub use actions::*;
pub use applications::*;
pub use batch::*;
pub use boards::*;
pub use cards::*;
pub use checklists::*;
pub use custom_fields::*;
pub use emoji::*;
pub use enterprises::*;
pub use labels::*;
pub use lists::*;
pub use members::*;
pub use notifications::*;
pub use organizations::*;
pub use plugins::*;
pub use search::*;
pub use tokens::*;
pub use webhooks::*;
