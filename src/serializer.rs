//! Custom parameter serializer matching TrelloJS `paramSerializer` behavior.
//!
//! The Trello API expects query parameters to be serialized with specific
//! encoding rules that differ from standard `application/x-www-form-urlencoded`.

use serde_json::Value;

/// Serialize a JSON object into a URL query string, replicating exact TrelloJS
/// `paramSerializer` behavior.
///
/// Rules:
/// - Iterates key-value pairs of a JSON object.
/// - Skips `null` values.
/// - Arrays are joined with `,`.
/// - Nested objects are serialized as JSON strings.
/// - Booleans and numbers are converted to their string representations.
/// - Each key and value is URL-encoded, then specific sequences are un-encoded:
///   `%3A` -> `:`, `%24` -> `$`, `%2C` -> `,`, `%20` -> `+`,
///   `%5B` -> `[`, `%5D` -> `]`.
/// - Key=value pairs are joined with `&`.
///
/// Returns an empty string for non-object input or empty objects.
pub fn serialize_params(params: &Value) -> String {
    let obj = match params.as_object() {
        Some(o) => o,
        None => return String::new(),
    };

    let mut parts: Vec<String> = Vec::new();

    for (key, value) in obj {
        if value.is_null() {
            continue;
        }

        let string_value = value_to_string(value);
        parts.push(format!("{}={}", encode(key), encode(&string_value)));
    }

    parts.join("&")
}

/// Convert a JSON value to its string representation for serialization.
fn value_to_string(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Array(arr) => {
            let items: Vec<String> = arr
                .iter()
                .map(|v| match v {
                    Value::String(s) => s.clone(),
                    other => other.to_string(),
                })
                .collect();
            items.join(",")
        }
        Value::Object(_) => serde_json::to_string(value).unwrap_or_default(),
        Value::Null => String::new(),
    }
}

/// URL-encode a string, then un-encode specific characters to match TrelloJS
/// `encodeURIComponent` behavior with replacements.
fn encode(value: &str) -> String {
    // First, percent-encode using the JS encodeURIComponent equivalent.
    // encodeURIComponent encodes everything except: A-Z a-z 0-9 - _ . ! ~ * ' ( )
    let mut encoded = String::with_capacity(value.len() * 2);

    for byte in value.as_bytes() {
        match *byte {
            b'A'..=b'Z'
            | b'a'..=b'z'
            | b'0'..=b'9'
            | b'-'
            | b'_'
            | b'.'
            | b'!'
            | b'~'
            | b'*'
            | b'\''
            | b'('
            | b')' => {
                encoded.push(*byte as char);
            }
            _ => {
                // For multi-byte UTF-8, each byte gets percent-encoded
                encoded.push_str(&format!("%{:02X}", byte));
            }
        }
    }

    // Now apply the TrelloJS un-encoding replacements
    encoded
        .replace("%3A", ":")
        .replace("%3a", ":")
        .replace("%24", "$")
        .replace("%2C", ",")
        .replace("%2c", ",")
        .replace("%20", "+")
        .replace("%5B", "[")
        .replace("%5b", "[")
        .replace("%5D", "]")
        .replace("%5d", "]")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn simple_string() {
        let params = json!({"name": "test"});
        assert_eq!(serialize_params(&params), "name=test");
    }

    #[test]
    fn string_with_spaces() {
        let params = json!({"name": "hello world"});
        assert_eq!(serialize_params(&params), "name=hello+world");
    }

    #[test]
    fn array_values() {
        let params = json!({"ids": ["a", "b", "c"]});
        assert_eq!(serialize_params(&params), "ids=a,b,c");
    }

    #[test]
    fn null_value_skipped() {
        // JSON objects in serde_json use BTreeMap, so keys are sorted alphabetically.
        let params = json!({"desc": "x", "name": null});
        assert_eq!(serialize_params(&params), "desc=x");
    }

    #[test]
    fn nested_object() {
        let params = json!({"filter": {"status": "open"}});
        // JSON.stringify({"status":"open"}) = {"status":"open"}
        // Then encode: %7B%22status%22:%22open%22%7D (colon unescaped)
        let result = serialize_params(&params);
        assert_eq!(result, "filter=%7B%22status%22:%22open%22%7D");
    }

    #[test]
    fn boolean_value() {
        let params = json!({"closed": true});
        assert_eq!(serialize_params(&params), "closed=true");
    }

    #[test]
    fn boolean_false() {
        let params = json!({"closed": false});
        assert_eq!(serialize_params(&params), "closed=false");
    }

    #[test]
    fn number_value() {
        let params = json!({"pos": 42});
        assert_eq!(serialize_params(&params), "pos=42");
    }

    #[test]
    fn empty_object() {
        let params = json!({});
        assert_eq!(serialize_params(&params), "");
    }

    #[test]
    fn non_object_returns_empty() {
        assert_eq!(serialize_params(&json!("string")), "");
        assert_eq!(serialize_params(&json!(42)), "");
        assert_eq!(serialize_params(&json!(null)), "");
    }

    #[test]
    fn multiple_params_joined() {
        let params = json!({"a": "1", "b": "2"});
        // BTreeMap sorts keys
        assert_eq!(serialize_params(&params), "a=1&b=2");
    }

    #[test]
    fn special_chars_preserved() {
        // $, :, ,, [, ] should NOT be encoded
        let params = json!({"val": "$:,[]"});
        assert_eq!(serialize_params(&params), "val=$:,[]");
    }

    #[test]
    fn brackets_in_key() {
        let params = json!({"filter[status]": "open"});
        assert_eq!(serialize_params(&params), "filter[status]=open");
    }

    #[test]
    fn value_with_ampersand() {
        let params = json!({"name": "a&b"});
        assert_eq!(serialize_params(&params), "name=a%26b");
    }

    #[test]
    fn value_with_equals() {
        let params = json!({"name": "a=b"});
        assert_eq!(serialize_params(&params), "name=a%3Db");
    }

    #[test]
    fn float_number() {
        let params = json!({"pos": 1.5});
        assert_eq!(serialize_params(&params), "pos=1.5");
    }

    #[test]
    fn array_of_numbers() {
        let params = json!({"ids": [1, 2, 3]});
        assert_eq!(serialize_params(&params), "ids=1,2,3");
    }

    #[test]
    fn encode_function_preserves_unreserved() {
        assert_eq!(encode("abc123"), "abc123");
        assert_eq!(encode("-_.!~*'()"), "-_.!~*'()");
    }

    #[test]
    fn encode_function_replaces_special() {
        assert_eq!(encode("hello world"), "hello+world");
        assert_eq!(encode("a:b"), "a:b");
        assert_eq!(encode("a$b"), "a$b");
        assert_eq!(encode("a,b"), "a,b");
        assert_eq!(encode("a[0]"), "a[0]");
    }

    #[test]
    fn all_null_values() {
        let params = json!({"a": null, "b": null});
        assert_eq!(serialize_params(&params), "");
    }

    #[test]
    fn mixed_types() {
        let params = json!({
            "closed": true,
            "desc": "hello",
            "name": null,
            "pos": 42
        });
        // BTreeMap sorts: closed, desc, name (skipped), pos
        assert_eq!(serialize_params(&params), "closed=true&desc=hello&pos=42");
    }

    #[test]
    fn unicode_value() {
        let params = json!({"name": "caf\u{00e9}"});
        let result = serialize_params(&params);
        // "cafe\u{0301}" UTF-8 bytes for e-acute: 0xC3 0xA9
        assert_eq!(result, "name=caf%C3%A9");
    }
}
