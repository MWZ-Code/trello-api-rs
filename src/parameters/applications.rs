//! Parameters for Applications API endpoints.

use serde::{Deserialize, Serialize};

/// Get application key compliance info.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplicationsKeyCompliance {
    /// The API key.
    pub key: String,
}
