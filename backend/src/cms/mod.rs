pub mod api;
pub mod documents;
pub mod registry;

use laravel::broadcast::__serde_json::{Map, Value};

pub fn object(entries: Vec<(&str, Value)>) -> Value {
    Value::Object(
        entries
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect::<Map<String, Value>>(),
    )
}

pub fn string(value: &str) -> Value {
    Value::String(value.to_owned())
}

pub fn parse_json(value: &str) -> laravel::Result<Value> {
    laravel::broadcast::__serde_json::from_str(value)
        .map_err(|_| laravel::abort_with(500, "The stored CMS content is not valid JSON."))
}

pub fn json_string(value: &Value) -> laravel::Result<String> {
    laravel::broadcast::__serde_json::to_string(value)
        .map_err(|_| laravel::abort_with(500, "The CMS content could not be encoded as JSON."))
}

pub fn as_object(value: &Value) -> laravel::Result<Map<String, Value>> {
    value
        .as_object()
        .cloned()
        .ok_or_else(|| laravel::abort_with(422, "CMS content must be a JSON object."))
}
