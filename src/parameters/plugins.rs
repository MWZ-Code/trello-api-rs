//! Parameters for Plugins (Power-Ups) API endpoints.

use serde::{Deserialize, Serialize};

/// Get a specific plugin.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetPlugin {
    /// Path parameter: The ID or name of the organization.
    pub id: String,
}

/// Create a listing for a plugin.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatePluginListing {
    /// Path parameter: The ID of the Power-Up for which you are creating a new listing.
    pub id_plugin: String,
    /// The description to show for the given locale.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The locale that this listing should be displayed for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    /// The overview to show for the given locale.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overview: Option<String>,
    /// The name to use for the given locale.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Update a listing for a plugin.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePluginListing {
    /// Path parameter: The ID of the Power-Up whose listing is being updated.
    pub id_plugin: String,
    /// Path parameter: The ID of the existing listing for the Power-Up that is being updated.
    pub id_listing: String,
    /// The description to show for the given locale.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The locale that this listing should be displayed for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    /// The overview to show for the given locale.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overview: Option<String>,
    /// The name to use for the given locale.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Update a plugin.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePlugin {
    /// Path parameter: The ID or name of the organization.
    pub id: String,
}

/// Get plugin compliance member privacy data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetPluginComplianceMemberPrivacy {
    /// Path parameter: The ID of the Power-Up.
    pub id: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_plugin_listing_optional_fields_skipped() {
        let params = CreatePluginListing {
            id_plugin: "plugin1".into(),
            description: None,
            locale: None,
            overview: None,
            name: None,
        };
        let json = serde_json::to_value(&params).unwrap();
        let obj = json.as_object().unwrap();
        assert_eq!(obj.len(), 1);
        assert_eq!(json["idPlugin"], "plugin1");
    }

    #[test]
    fn update_plugin_listing_camel_case() {
        let params = UpdatePluginListing {
            id_plugin: "plugin1".into(),
            id_listing: "listing1".into(),
            description: Some("A great plugin".into()),
            locale: Some("en-US".into()),
            overview: None,
            name: None,
        };
        let json = serde_json::to_value(&params).unwrap();
        assert_eq!(json["idPlugin"], "plugin1");
        assert_eq!(json["idListing"], "listing1");
        assert_eq!(json["description"], "A great plugin");
        assert_eq!(json["locale"], "en-US");
        assert!(json.get("overview").is_none());
    }
}
