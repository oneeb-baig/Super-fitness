use std::collections::BTreeMap;

use laravel::broadcast::__serde_json::{Map, Value};

use super::registry::{FieldDefinition, GlobalDefinition, SectionDefinition, TemplateDefinition};
use super::{parse_json, string};

pub type FormMap = BTreeMap<String, String>;
pub type OptionalFormMap = BTreeMap<String, Option<String>>;

pub fn optional_form_map(map: &OptionalFormMap) -> FormMap {
    map.iter()
        .map(|(key, value)| (key.clone(), value.clone().unwrap_or_default()))
        .collect()
}

pub fn optional_form_items(items: &[OptionalFormMap]) -> Vec<FormMap> {
    items.iter().map(optional_form_map).collect()
}

/// Laravel's indexed HTML fields are represented as objects with numeric keys.
/// Accept both that shape and a JSON array when reading old input.
pub fn list_from_value(value: &Value) -> Vec<Value> {
    match value {
        Value::Array(items) => items.clone(),
        Value::Object(items) => {
            let mut items = items.iter().collect::<Vec<_>>();
            items.sort_by_key(|(key, _)| key.parse::<usize>().unwrap_or(usize::MAX));
            items.into_iter().map(|(_, value)| value.clone()).collect()
        }
        _ => Vec::new(),
    }
}

pub fn optional_form_map_from_value(value: &Value) -> OptionalFormMap {
    value
        .as_object()
        .map(|object| {
            object
                .iter()
                .map(|(key, value)| {
                    (
                        key.clone(),
                        if value.is_null() {
                            None
                        } else {
                            Some(value_to_form(value))
                        },
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn optional_form_items_from_value(value: &Value) -> Vec<OptionalFormMap> {
    list_from_value(value)
        .iter()
        .map(optional_form_map_from_value)
        .collect()
}

pub fn validate_section(
    template: &TemplateDefinition,
    section_type: &str,
    content: &Value,
    content_path: &str,
    items_path: &str,
) -> laravel::Result<()> {
    let definition = template
        .sections
        .iter()
        .find(|section| section.section_type == section_type)
        .ok_or_else(|| {
            laravel::abort_with(
                422,
                format!("The section type {section_type} is not registered for this template."),
            )
        })?;
    validate_fields(
        definition.fields.as_slice(),
        content,
        "section",
        content_path,
    )?;
    validate_items(&definition.item_fields, content, items_path)?;
    Ok(())
}

pub fn validate_global(definition: &GlobalDefinition, document: &Value) -> laravel::Result<()> {
    let object = document
        .as_object()
        .ok_or_else(|| invalid_at("content", "Global CMS content must be a JSON object."))?;
    let scalar = object
        .iter()
        .filter(|(key, _)| definition.fields.iter().any(|field| field.key == **key))
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect::<Map<String, Value>>();
    validate_fields(
        definition.fields.as_slice(),
        &Value::Object(scalar),
        "global content",
        "content",
    )?;

    for repeater in &definition.repeaters {
        if let Some(value) = object.get(&repeater.group) {
            let items_path = format!("content.{}", repeater.group);
            let items = value.as_array().ok_or_else(|| {
                invalid_at(
                    &items_path,
                    format!("The {} field must be a list.", repeater.group),
                )
            })?;
            for (index, item) in items.iter().enumerate() {
                validate_item(&repeater.fields, item, &format!("{items_path}.{index}"))?;
            }
        }
    }
    Ok(())
}

fn invalid_at(field: impl Into<String>, message: impl Into<String>) -> laravel::Error {
    laravel::validation::InvalidInput::new()
        .with(field, message)
        .into()
}

fn validate_fields(
    fields: &[FieldDefinition],
    value: &Value,
    label: &str,
    path: &str,
) -> laravel::Result<()> {
    let object = value
        .as_object()
        .ok_or_else(|| invalid_at(path, format!("The {label} content must be an object.")))?;
    for (key, value) in object {
        if key == "items" {
            continue;
        }
        let field = fields
            .iter()
            .find(|field| field.key == *key)
            .ok_or_else(|| invalid_at(path, format!("Unknown {label} field: {key}.")))?;
        validate_field_value(field, value, &format!("{path}.{key}"))?;
    }
    for field in fields {
        if field.required && !object.contains_key(&field.key) && !(field.kind == "boolean") {
            return Err(invalid_at(
                format!("{path}.{}", field.key),
                format!("The {} field is required.", field.label),
            ));
        }
    }
    Ok(())
}

fn validate_items(
    fields: &[FieldDefinition],
    content: &Value,
    items_path: &str,
) -> laravel::Result<()> {
    let Some(items) = content.get("items") else {
        return Ok(());
    };
    let items = items
        .as_array()
        .ok_or_else(|| invalid_at(items_path, "The section items field must be a list."))?;
    for (index, item) in items.iter().enumerate() {
        validate_item(fields, item, &format!("{items_path}.{index}"))?;
    }
    Ok(())
}

fn validate_item(fields: &[FieldDefinition], value: &Value, path: &str) -> laravel::Result<()> {
    let object = value
        .as_object()
        .ok_or_else(|| invalid_at(path, "Each repeated content item must be an object."))?;
    for (key, value) in object {
        let field = fields
            .iter()
            .find(|field| field.key == *key)
            .ok_or_else(|| invalid_at(path, format!("Unknown repeated content field: {key}.")))?;
        validate_field_value(field, value, &format!("{path}.{key}"))?;
    }
    for field in fields {
        if field.required && !object.contains_key(&field.key) {
            return Err(invalid_at(
                format!("{path}.{}", field.key),
                format!(
                    "The {} field is required for every repeated item.",
                    field.label
                ),
            ));
        }
    }
    Ok(())
}

fn validate_field_value(field: &FieldDefinition, value: &Value, path: &str) -> laravel::Result<()> {
    let valid = match field.kind.as_str() {
        "boolean" => value.is_boolean(),
        "number" => value.is_i64() || value.is_u64(),
        "text" | "textarea" | "url" | "image" | "select" => value.is_string(),
        _ => false,
    };
    if !valid {
        return Err(invalid_at(
            path,
            format!("The {} field has an invalid type.", field.label),
        ));
    }
    if field.required && value.as_str().is_some_and(|value| value.trim().is_empty()) {
        return Err(invalid_at(
            path,
            format!("The {} field is required.", field.label),
        ));
    }
    if field.kind == "url"
        && let Some(url) = value.as_str()
        && !url.is_empty()
        && !is_safe_url(url)
    {
        return Err(invalid_at(
            path,
            format!(
                "The {} field must contain a local path, tel:, mailto:, or HTTPS URL.",
                field.label
            ),
        ));
    }
    Ok(())
}

fn normalize_url(value: &str) -> String {
    let value = value.trim();
    if value.contains("://")
        || value.starts_with('/')
        || value.starts_with("tel:")
        || value.starts_with("mailto:")
    {
        return value.to_owned();
    }
    if is_bare_domain(value) {
        return format!("https://{value}");
    }
    value.to_owned()
}

fn is_bare_domain(value: &str) -> bool {
    if has_unsafe_url_characters(value) {
        return false;
    }
    let authority = value.split(['/', '?', '#']).next().unwrap_or_default();
    valid_authority(authority) && authority.contains('.')
}

fn is_safe_url(value: &str) -> bool {
    if has_unsafe_url_characters(value) {
        return false;
    }
    if value.starts_with('/') {
        return !value.starts_with("//");
    }
    if let Some(value) = value.strip_prefix("tel:") {
        return !value.is_empty();
    }
    if let Some(value) = value.strip_prefix("mailto:") {
        return !value.is_empty();
    }
    let Some(rest) = value.strip_prefix("https://") else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    valid_authority(authority)
}

fn has_unsafe_url_characters(value: &str) -> bool {
    value
        .chars()
        .any(|character| character.is_control() || character.is_whitespace() || character == '\\')
}

fn valid_authority(authority: &str) -> bool {
    if authority.is_empty() || authority.contains('@') {
        return false;
    }
    let (host, port) = match authority.rsplit_once(':') {
        Some((host, port)) => (host, Some(port)),
        None => (authority, None),
    };
    if let Some(port) = port
        && (port.is_empty() || !port.chars().all(|character| character.is_ascii_digit()))
    {
        return false;
    }
    !host.is_empty()
        && !host.starts_with('.')
        && !host.ends_with('.')
        && host.split('.').all(|label| {
            !label.is_empty()
                && label
                    .chars()
                    .all(|character| character.is_ascii_alphanumeric() || character == '-')
        })
}

pub fn build_section_from_form(
    definition: &SectionDefinition,
    content: &FormMap,
    items: &[FormMap],
) -> laravel::Result<Value> {
    let mut values = Map::new();
    for field in &definition.fields {
        if let Some(value) = content.get(&field.key) {
            values.insert(field.key.clone(), parse_form_value(field, value)?);
        } else if field.kind == "boolean" {
            values.insert(field.key.clone(), Value::from(false));
        }
    }
    if !definition.item_fields.is_empty() {
        let mut output = Vec::new();
        for item in items {
            let mut value = Map::new();
            for field in &definition.item_fields {
                if let Some(raw) = item.get(&field.key) {
                    value.insert(field.key.clone(), parse_form_value(field, raw)?);
                } else if field.kind == "boolean" {
                    value.insert(field.key.clone(), Value::from(false));
                }
            }
            output.push(Value::Object(value));
        }
        values.insert("items".to_owned(), Value::Array(output));
    }
    Ok(Value::Object(values))
}

pub fn build_global_from_form(
    definition: &GlobalDefinition,
    existing: &Value,
    content: &FormMap,
    items: &[FormMap],
) -> laravel::Result<Value> {
    let mut document = existing.as_object().cloned().unwrap_or_default();
    for field in &definition.fields {
        if let Some(value) = content.get(&field.key) {
            document.insert(field.key.clone(), parse_form_value(field, value)?);
        } else if field.kind == "boolean" {
            document.insert(field.key.clone(), Value::from(false));
        } else if field.required {
            return Err(laravel::abort_with(
                422,
                format!("The {} field is required.", field.label),
            ));
        }
    }
    for repeater in &definition.repeaters {
        let mut output = Vec::new();
        for item in items {
            if item.get("group").map(String::as_str) != Some(repeater.group.as_str()) {
                continue;
            }
            if definition.key == "header"
                && repeater.group == "social_links"
                && item
                    .get("url")
                    .map(|url| url.trim().is_empty())
                    .unwrap_or(true)
            {
                // Blank preview rows are editor placeholders, not fake destinations.
                continue;
            }
            let mut value = Map::new();
            for field in &repeater.fields {
                if let Some(raw) = item.get(&field.key) {
                    value.insert(field.key.clone(), parse_form_value(field, raw)?);
                } else if field.kind == "boolean" {
                    value.insert(field.key.clone(), Value::from(false));
                }
            }
            output.push(Value::Object(value));
        }
        document.insert(repeater.group.clone(), Value::Array(output));
    }
    let value = Value::Object(document);
    validate_global(definition, &value)?;
    Ok(value)
}

fn parse_form_value(field: &FieldDefinition, value: &str) -> laravel::Result<Value> {
    match field.kind.as_str() {
        "boolean" => match value.trim().to_ascii_lowercase().as_str() {
            "1" | "true" | "on" | "yes" => Ok(Value::from(true)),
            "0" | "false" | "off" | "no" | "" => Ok(Value::from(false)),
            _ => Err(laravel::abort_with(
                422,
                format!("The {} field must be true or false.", field.label),
            )),
        },
        "number" => value.trim().parse::<i64>().map(Value::from).map_err(|_| {
            laravel::abort_with(422, format!("The {} field must be a number.", field.label))
        }),
        "url" => Ok(string(&normalize_url(value))),
        _ => Ok(string(value)),
    }
}

pub fn form_map_value(map: &FormMap) -> Value {
    Value::Object(
        map.iter()
            .map(|(key, value)| (key.clone(), string(value)))
            .collect::<Map<String, Value>>(),
    )
}

pub fn form_items_value(items: &[FormMap]) -> Value {
    Value::Array(items.iter().map(form_map_value).collect())
}

pub fn form_maps_from_value(value: &Value) -> (FormMap, Vec<FormMap>) {
    let mut scalar = FormMap::new();
    let mut items = Vec::new();
    if let Some(object) = value.as_object() {
        for (key, value) in object {
            if key == "items" {
                if let Some(array) = value.as_array() {
                    for item in array {
                        if let Some(item) = item.as_object() {
                            items.push(
                                item.iter()
                                    .map(|(key, value)| (key.clone(), value_to_form(value)))
                                    .collect(),
                            );
                        }
                    }
                }
            } else {
                scalar.insert(key.clone(), value_to_form(value));
            }
        }
    }
    (scalar, items)
}

pub fn global_form_maps_from_value(
    definition: &GlobalDefinition,
    value: &Value,
) -> (FormMap, Vec<FormMap>) {
    let mut scalar = FormMap::new();
    let mut items = Vec::new();
    if let Some(object) = value.as_object() {
        for (key, value) in object {
            if definition
                .repeaters
                .iter()
                .any(|repeater| repeater.group == *key)
            {
                if let Some(array) = value.as_array() {
                    for item in array {
                        if let Some(item) = item.as_object() {
                            let mut row = FormMap::new();
                            row.insert(
                                "group".to_owned(),
                                definition_repeat_group(definition, key),
                            );
                            row.extend(
                                item.iter()
                                    .map(|(key, value)| (key.clone(), value_to_form(value))),
                            );
                            items.push(row);
                        }
                    }
                }
            } else {
                scalar.insert(key.clone(), value_to_form(value));
            }
        }
    }
    (scalar, items)
}

fn definition_repeat_group(definition: &GlobalDefinition, key: &str) -> String {
    definition
        .repeaters
        .iter()
        .find(|repeater| repeater.group == key)
        .map(|repeater| repeater.group.clone())
        .unwrap_or_else(|| key.to_owned())
}

fn value_to_form(value: &Value) -> String {
    match value {
        Value::String(value) => value.clone(),
        Value::Bool(value) => value.to_string(),
        Value::Number(value) => value.to_string(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

pub fn empty_global_document(definition: &GlobalDefinition) -> Value {
    let mut document = Map::new();
    for field in &definition.fields {
        document.insert(
            field.key.clone(),
            match field.kind.as_str() {
                "boolean" => Value::from(false),
                "number" => Value::from(0),
                _ => string(""),
            },
        );
    }
    for repeater in &definition.repeaters {
        document.insert(repeater.group.clone(), Value::Array(Vec::new()));
    }
    Value::Object(document)
}

pub fn parse_stored_document(value: &str) -> laravel::Result<Value> {
    parse_json(value)
}
