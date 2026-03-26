//! Parameters for Batch API endpoint.

use serde::{Deserialize, Serialize};

/// Batch multiple GET requests.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetBatch {
    /// Comma-separated list of API routes (max 10). Routes should begin with "/".
    pub urls: String,
}
