//! Base HTTP client for the Trello API.

use crate::config::TrelloConfig;
use crate::error::TrelloError;
use crate::middleware::Middleware;
use crate::serializer::serialize_params;
use reqwest::Method;
use serde::de::DeserializeOwned;

const DEFAULT_BASE_URL: &str = "https://api.trello.com/1";

/// Low-level async HTTP client for the Trello API.
///
/// Handles authentication injection, parameter serialization, error mapping,
/// and optional middleware hooks.
pub struct BaseClient {
    http: reqwest::Client,
    config: TrelloConfig,
    base_url: String,
    middleware: Option<Middleware>,
}

// Compile-time assertion that BaseClient is Send + Sync.
const _: fn() = || {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<BaseClient>();
};

impl BaseClient {
    /// Create a new client with the given config.
    ///
    /// If the config contains middleware hooks, they are extracted and stored
    /// on the client. The config's middleware field is consumed in the process.
    pub fn new(config: TrelloConfig) -> Self {
        let middleware = config.middleware;
        Self {
            http: reqwest::Client::new(),
            config: TrelloConfig {
                key: config.key,
                token: config.token,
                middleware: None,
            },
            base_url: DEFAULT_BASE_URL.to_string(),
            middleware,
        }
    }

    /// Send a request to the Trello API.
    pub async fn send_request<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        params: Option<&serde_json::Value>,
        body: Option<&serde_json::Value>,
    ) -> Result<T, TrelloError> {
        let url = self.build_url(path, params);

        let mut request = self.http.request(method, &url);

        if let Some(body) = body {
            request = request.json(body);
        }

        let response = request.send().await?;
        let status = response.status();

        if !status.is_success() {
            let status_code = status.as_u16();
            let body_text = response.text().await.unwrap_or_default();

            let error = if status_code == 404 {
                TrelloError::NotFound(body_text)
            } else {
                TrelloError::Api {
                    status: status_code,
                    message: body_text,
                }
            };

            if let Some(ref mw) = self.middleware {
                if let Some(ref on_error) = mw.on_error {
                    on_error(&error);
                }
            }

            return Err(error);
        }

        let raw_value: serde_json::Value = response.json().await?;

        if let Some(ref mw) = self.middleware {
            if let Some(ref on_response) = mw.on_response {
                on_response(&raw_value);
            }
        }

        let result: T = deserialize_value(raw_value)?;
        Ok(result)
    }

    /// Send a multipart form request (for file uploads).
    pub async fn send_multipart_request<T: DeserializeOwned>(
        &self,
        path: &str,
        params: Option<&serde_json::Value>,
        form: reqwest::multipart::Form,
    ) -> Result<T, TrelloError> {
        let url = self.build_url(path, params);

        let response = self.http.post(&url).multipart(form).send().await?;
        let status = response.status();

        if !status.is_success() {
            let status_code = status.as_u16();
            let body_text = response.text().await.unwrap_or_default();

            let error = if status_code == 404 {
                TrelloError::NotFound(body_text)
            } else {
                TrelloError::Api {
                    status: status_code,
                    message: body_text,
                }
            };

            if let Some(ref mw) = self.middleware {
                if let Some(ref on_error) = mw.on_error {
                    on_error(&error);
                }
            }

            return Err(error);
        }

        let raw_value: serde_json::Value = response.json().await?;

        if let Some(ref mw) = self.middleware {
            if let Some(ref on_response) = mw.on_response {
                on_response(&raw_value);
            }
        }

        let result: T = deserialize_value(raw_value)?;
        Ok(result)
    }

    /// Build the full URL with auth params and custom serialization.
    fn build_url(&self, path: &str, params: Option<&serde_json::Value>) -> String {
        let mut url = format!("{}{}", self.base_url, path);

        let mut query_parts = Vec::new();

        if let Some(params) = params {
            let serialized = serialize_params(params);
            if !serialized.is_empty() {
                query_parts.push(serialized);
            }
        }

        // Always append auth
        query_parts.push(format!(
            "key={}&token={}",
            self.config.key, self.config.token
        ));

        url.push('?');
        url.push_str(&query_parts.join("&"));

        url
    }
}

#[cfg(not(feature = "debug-serde"))]
pub(crate) fn deserialize_value<T: DeserializeOwned>(value: serde_json::Value) -> Result<T, TrelloError> {
    Ok(serde_json::from_value(value)?)
}

#[cfg(feature = "debug-serde")]
pub(crate) fn deserialize_value<T: DeserializeOwned>(value: serde_json::Value) -> Result<T, TrelloError> {
    let deserializer = serde_path_to_error::deserialize(value);
    match deserializer {
        Ok(v) => Ok(v),
        Err(e) => Err(TrelloError::SerdePathError {
            path: e.path().to_string(),
            source: e.into_inner(),
        }),
    }
}

impl std::fmt::Debug for BaseClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BaseClient")
            .field("base_url", &self.base_url)
            .field("middleware", &self.middleware.as_ref().map(|_| "..."))
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_creates_with_default_base_url() {
        let config = TrelloConfig::new("k", "t");
        let client = BaseClient::new(config);
        assert_eq!(client.base_url, "https://api.trello.com/1");
    }

    #[test]
    fn build_url_appends_auth() {
        let config = TrelloConfig::new("mykey", "mytoken");
        let client = BaseClient::new(config);
        let url = client.build_url("/boards/123", None);
        assert_eq!(
            url,
            "https://api.trello.com/1/boards/123?key=mykey&token=mytoken"
        );
    }

    #[test]
    fn build_url_with_params() {
        let config = TrelloConfig::new("k", "t");
        let client = BaseClient::new(config);
        let params = serde_json::json!({"fields": "name,closed"});
        let url = client.build_url("/boards/123", Some(&params));
        assert!(url.contains("fields=name,closed"));
        assert!(url.contains("key=k&token=t"));
    }

    #[test]
    fn new_with_config_builder() {
        let config = TrelloConfig::builder()
            .key("bk")
            .token("bt")
            .build();
        let client = BaseClient::new(config);
        assert_eq!(client.base_url, DEFAULT_BASE_URL);
        assert_eq!(client.config.key, "bk");
        assert_eq!(client.config.token, "bt");
        assert!(client.middleware.is_none());
    }

    #[test]
    fn new_with_middleware() {
        let config = TrelloConfig::builder()
            .key("k")
            .token("t")
            .on_response(|_data| {})
            .on_error(|_err| {})
            .build();
        let client = BaseClient::new(config);
        assert!(client.middleware.is_some());
        let mw = client.middleware.as_ref().unwrap();
        assert!(mw.on_response.is_some());
        assert!(mw.on_error.is_some());
    }

    #[test]
    fn new_without_middleware() {
        let config = TrelloConfig::new("k", "t");
        let client = BaseClient::new(config);
        assert!(client.middleware.is_none());
    }

    #[test]
    fn client_is_send_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<BaseClient>();
    }

    #[test]
    fn debug_impl() {
        let client = BaseClient::new(TrelloConfig::new("k", "t"));
        let debug = format!("{:?}", client);
        assert!(debug.contains("BaseClient"));
        assert!(debug.contains("base_url"));
    }

    // -------------------------------------------------------------------
    // deserialize_value: standard serde error (no path info)
    // -------------------------------------------------------------------

    #[cfg(not(feature = "debug-serde"))]
    mod serde_standard {
        use super::*;
        use crate::models::{Card, Label, Member};

        #[test]
        fn card_wrong_type_produces_serde_error() {
            let json = serde_json::json!({
                "id": "card1",
                "closed": "not_a_bool",
                "desc": "test",
                "idBoard": "board1",
                "idChecklists": [],
                "idLabels": [],
                "idList": "list1",
                "idMembers": [],
                "idShort": 1,
                "name": "Test",
                "pos": 1.0,
                "shortLink": "abc",
                "dueReminder": null,
                "cardRole": null,
                "start": null
            });
            let result = deserialize_value::<Card>(json);
            assert!(matches!(result.unwrap_err(), TrelloError::Serde(_)));
        }

        #[test]
        fn vec_card_wrong_type_produces_serde_error() {
            let json = serde_json::json!([
                {
                    "id": "card1", "closed": false, "desc": "",
                    "idBoard": "b1", "idChecklists": [], "idLabels": [],
                    "idList": "l1", "idMembers": [], "idShort": 1,
                    "name": "OK", "pos": 1.0, "shortLink": "a",
                    "dueReminder": null, "cardRole": null, "start": null
                },
                {
                    "id": "card2", "closed": 42,
                    "desc": "", "idBoard": "b1", "idChecklists": [],
                    "idLabels": [], "idList": "l1", "idMembers": [],
                    "idShort": 2, "name": "Bad", "pos": 2.0,
                    "shortLink": "b", "dueReminder": null,
                    "cardRole": null, "start": null
                }
            ]);
            let result = deserialize_value::<Vec<Card>>(json);
            assert!(matches!(result.unwrap_err(), TrelloError::Serde(_)));
        }

        #[test]
        fn label_wrong_type_produces_serde_error() {
            // id expects a string (TrelloId), not a number
            let json = serde_json::json!({"id": 42});
            let result = deserialize_value::<Label>(json);
            assert!(matches!(result.unwrap_err(), TrelloError::Serde(_)));
        }

        #[test]
        fn member_wrong_type_produces_serde_error() {
            // activityBlocked expects bool, not string
            let json = serde_json::json!({"activityBlocked": "yes"});
            let result = deserialize_value::<Member>(json);
            assert!(matches!(result.unwrap_err(), TrelloError::Serde(_)));
        }
    }

    // -------------------------------------------------------------------
    // deserialize_value: serde_path_to_error (with path info)
    // -------------------------------------------------------------------

    #[cfg(feature = "debug-serde")]
    mod serde_path {
        use super::*;
        use crate::models::{Card, Label, Member};

        /// Helper: build a minimal valid Card JSON, then apply overrides.
        fn card_json(overrides: serde_json::Value) -> serde_json::Value {
            let mut base = serde_json::json!({
                "id": "card1",
                "closed": false,
                "desc": "",
                "idBoard": "board1",
                "idChecklists": [],
                "idLabels": [],
                "idList": "list1",
                "idMembers": [],
                "idShort": 1,
                "name": "Test",
                "pos": 1.0,
                "shortLink": "abc",
                "dueReminder": null,
                "cardRole": null,
                "start": null
            });
            if let (Some(base_obj), Some(over_obj)) =
                (base.as_object_mut(), overrides.as_object())
            {
                for (k, v) in over_obj {
                    base_obj.insert(k.clone(), v.clone());
                }
            }
            base
        }

        #[test]
        fn card_closed_wrong_type_reports_path() {
            let json = card_json(serde_json::json!({"closed": "not_a_bool"}));
            let err = deserialize_value::<Card>(json).unwrap_err();
            match err {
                TrelloError::SerdePathError { path, .. } => {
                    assert_eq!(path, "closed", "expected path to point at 'closed'");
                }
                other => panic!("expected SerdePathError, got: {other:?}"),
            }
        }

        #[test]
        fn card_id_short_wrong_type_reports_path() {
            let json = card_json(serde_json::json!({"idShort": "not_a_number"}));
            let err = deserialize_value::<Card>(json).unwrap_err();
            match err {
                TrelloError::SerdePathError { path, .. } => {
                    assert_eq!(path, "idShort");
                }
                other => panic!("expected SerdePathError, got: {other:?}"),
            }
        }

        #[test]
        fn card_pos_wrong_type_reports_path() {
            let json = card_json(serde_json::json!({"pos": "not_a_float"}));
            let err = deserialize_value::<Card>(json).unwrap_err();
            match err {
                TrelloError::SerdePathError { path, .. } => {
                    assert_eq!(path, "pos");
                }
                other => panic!("expected SerdePathError, got: {other:?}"),
            }
        }

        #[test]
        fn card_id_checklists_element_wrong_type_reports_path() {
            let json = card_json(serde_json::json!({"idChecklists": [42]}));
            let err = deserialize_value::<Card>(json).unwrap_err();
            match err {
                TrelloError::SerdePathError { path, .. } => {
                    assert_eq!(path, "idChecklists[0]");
                }
                other => panic!("expected SerdePathError, got: {other:?}"),
            }
        }

        #[test]
        fn card_nested_badges_wrong_type_reports_path() {
            let json = card_json(serde_json::json!({
                "badges": {"votes": "not_a_number"}
            }));
            let err = deserialize_value::<Card>(json).unwrap_err();
            match err {
                TrelloError::SerdePathError { path, .. } => {
                    assert_eq!(path, "badges.votes");
                }
                other => panic!("expected SerdePathError, got: {other:?}"),
            }
        }

        #[test]
        fn vec_card_error_in_second_element_reports_index() {
            let good = card_json(serde_json::json!({}));
            let bad = card_json(serde_json::json!({"closed": 42}));
            let json = serde_json::json!([good, bad]);
            let err = deserialize_value::<Vec<Card>>(json).unwrap_err();
            match err {
                TrelloError::SerdePathError { path, .. } => {
                    assert!(
                        path.starts_with("[1]"),
                        "expected path starting with [1], got: {path}"
                    );
                }
                other => panic!("expected SerdePathError, got: {other:?}"),
            }
        }

        #[test]
        fn label_wrong_type_reports_path() {
            let json = serde_json::json!({"id": 42});
            let err = deserialize_value::<Label>(json).unwrap_err();
            match err {
                TrelloError::SerdePathError { path, .. } => {
                    assert_eq!(path, "id");
                }
                other => panic!("expected SerdePathError, got: {other:?}"),
            }
        }

        #[test]
        fn vec_label_error_in_second_element_reports_index() {
            let json = serde_json::json!([
                {"id": "lab1"},
                {"id": 999}
            ]);
            let err = deserialize_value::<Vec<Label>>(json).unwrap_err();
            match err {
                TrelloError::SerdePathError { path, .. } => {
                    assert!(path.starts_with("[1]"), "expected [1], got: {path}");
                }
                other => panic!("expected SerdePathError, got: {other:?}"),
            }
        }

        #[test]
        fn member_wrong_type_reports_path() {
            let json = serde_json::json!({"activityBlocked": "yes"});
            let err = deserialize_value::<Member>(json).unwrap_err();
            match err {
                TrelloError::SerdePathError { path, .. } => {
                    assert_eq!(path, "activityBlocked");
                }
                other => panic!("expected SerdePathError, got: {other:?}"),
            }
        }

        #[test]
        fn member_nested_prefs_wrong_type_reports_path() {
            let json = serde_json::json!({
                "prefs": {"colorBlind": "yes"}
            });
            let err = deserialize_value::<Member>(json).unwrap_err();
            match err {
                TrelloError::SerdePathError { path, .. } => {
                    assert_eq!(path, "prefs.colorBlind");
                }
                other => panic!("expected SerdePathError, got: {other:?}"),
            }
        }

        #[test]
        fn vec_member_error_in_second_element_reports_index() {
            let json = serde_json::json!([
                {"id": "m1"},
                {"id": 999}
            ]);
            let err = deserialize_value::<Vec<Member>>(json).unwrap_err();
            match err {
                TrelloError::SerdePathError { path, .. } => {
                    assert!(path.starts_with("[1]"), "expected [1], got: {path}");
                }
                other => panic!("expected SerdePathError, got: {other:?}"),
            }
        }

        #[test]
        fn error_display_includes_path() {
            let json = card_json(serde_json::json!({"closed": "bad"}));
            let err = deserialize_value::<Card>(json).unwrap_err();
            let msg = err.to_string();
            assert!(
                msg.contains("closed"),
                "Display should include field path, got: {msg}"
            );
            assert!(
                msg.contains("Deserialization error at"),
                "Display should use SerdePathError format, got: {msg}"
            );
        }

        #[test]
        fn valid_card_succeeds() {
            let json = card_json(serde_json::json!({}));
            assert!(deserialize_value::<Card>(json).is_ok());
        }

        #[test]
        fn valid_vec_card_succeeds() {
            let json = serde_json::json!([card_json(serde_json::json!({}))]);
            assert!(deserialize_value::<Vec<Card>>(json).is_ok());
        }
    }
}
