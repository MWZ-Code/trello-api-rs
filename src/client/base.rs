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
fn deserialize_value<T: DeserializeOwned>(value: serde_json::Value) -> Result<T, TrelloError> {
    Ok(serde_json::from_value(value)?)
}

#[cfg(feature = "debug-serde")]
fn deserialize_value<T: DeserializeOwned>(value: serde_json::Value) -> Result<T, TrelloError> {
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
}
