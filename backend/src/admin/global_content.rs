use std::collections::BTreeMap;

use laravel::auth::Auth;
use laravel::broadcast::__serde_json::Value;
use laravel::db::{self, col};
use laravel::prelude::*;
use laravel::view::View;

use crate::cms::documents::{self, FormMap};
use crate::cms::registry;
use crate::cms::{self, object, string};
use crate::models::User;
use crate::rbac;

#[laravel::input]
#[validate(authenticated)]
pub struct GlobalContentInput {
    #[serde(default)]
    content: BTreeMap<String, Option<String>>,
    #[serde(default)]
    items: Vec<BTreeMap<String, Option<String>>>,
    #[validate(required, one_of(["draft", "published", "unpublished"]))]
    status: String,
    #[serde(default)]
    publication_action: Option<String>,
}

#[derive(db::FromRow)]
struct GlobalRow {
    document: String,
    status: String,
    schema_version: i64,
    updated_at: laravel::time::Timestamp,
}

pub async fn header(auth: Auth<User>, request: Request) -> laravel::Result<View> {
    let actor = auth.user().await?.or_abort(401)?;
    show("header", &request, &actor).await
}

pub async fn footer(auth: Auth<User>, request: Request) -> laravel::Result<View> {
    let actor = auth.user().await?.or_abort(401)?;
    show("footer", &request, &actor).await
}

pub async fn update_header(
    auth: Auth<User>,
    Valid(form): Valid<GlobalContentInput>,
) -> laravel::Result<Redirect> {
    let actor = auth.user().await?.or_abort(401)?;
    rbac::authorize(&actor, "header.edit").await?;
    update("header", form).await
}

pub async fn update_footer(
    auth: Auth<User>,
    Valid(form): Valid<GlobalContentInput>,
) -> laravel::Result<Redirect> {
    let actor = auth.user().await?.or_abort(401)?;
    rbac::authorize(&actor, "footer.edit").await?;
    update("footer", form).await
}

async fn show(key: &str, request: &Request, actor: &User) -> laravel::Result<View> {
    let definition = registry::global_definition(key).or_abort(404)?;
    let row: Option<GlobalRow> = db::table("global_content")
        .filter(col("content_key").eq(key))
        .first()
        .await?;
    let document = match row.as_ref() {
        Some(row) => cms::parse_json(&row.document)?,
        None => documents::empty_global_document(&definition),
    };
    let old_content = request.old::<Value>("content");
    let old_items = request.old::<Value>("items");
    let has_old_input = old_content.is_some() || old_items.is_some();
    let (scalar, mut items) = if has_old_input {
        let scalar =
            documents::optional_form_map_from_value(old_content.as_ref().unwrap_or(&Value::Null));
        let items =
            documents::optional_form_items_from_value(old_items.as_ref().unwrap_or(&Value::Null));
        (
            documents::optional_form_map(&scalar),
            documents::optional_form_items(&items),
        )
    } else {
        documents::global_form_maps_from_value(&definition, &document)
    };
    if key == "header"
        && !has_old_input
        && !items
            .iter()
            .any(|item| item.get("group").map(String::as_str) == Some("social_links"))
        && scalar
            .get("social_visible")
            .map(|value| {
                !matches!(
                    value.trim().to_ascii_lowercase().as_str(),
                    "" | "0" | "false" | "off" | "no"
                )
            })
            .unwrap_or(true)
    {
        items.extend(header_social_preview_items());
    }
    let mut item_offset = 0;
    let repeaters = definition
        .repeaters
        .iter()
        .map(|repeater| {
            let repeater_items = items
                .iter()
                .filter(|item| {
                    item.get("group").map(String::as_str) == Some(repeater.group.as_str())
                })
                .cloned()
                .collect::<Vec<FormMap>>();
            let start = item_offset;
            item_offset += repeater_items.len();
            object(vec![
                ("group", string(&repeater.group)),
                (
                    "start",
                    laravel::broadcast::__serde_json::Value::from(start),
                ),
                ("label", string(&repeater.label)),
                ("fields", registry::fields_schema(&repeater.fields)),
                ("items", documents::form_items_value(&repeater_items)),
            ])
        })
        .collect::<Vec<_>>();
    let status = row
        .as_ref()
        .map(|row| row.status.clone())
        .unwrap_or_else(|| "draft".to_owned());
    let schema_version = row.as_ref().map(|row| row.schema_version).unwrap_or(1);
    let updated_at = row.as_ref().map(|row| row.updated_at);
    Ok(view(
        "admin.global_content.form",
        data! {
            page => key,
            content_key => key,
            content_name => definition.name,
            fields => registry::fields_schema(&definition.fields),
            repeaters => repeaters,
            scalar => documents::form_map_value(&scalar),
            status => status,
            schema_version => schema_version,
            updated_at => updated_at,
            can_edit => rbac::has_permission(actor, &format!("{key}.edit")).await?,
        },
    ))
}

fn header_social_preview_items() -> Vec<FormMap> {
    ["Facebook", "Instagram", "YouTube"]
        .into_iter()
        .map(|label| {
            FormMap::from([
                ("group".to_owned(), "social_links".to_owned()),
                ("label".to_owned(), label.to_owned()),
                ("url".to_owned(), String::new()),
            ])
        })
        .collect()
}

async fn update(key: &str, form: GlobalContentInput) -> laravel::Result<Redirect> {
    let definition = registry::global_definition(key).or_abort(404)?;
    let existing: Option<GlobalRow> = db::table("global_content")
        .filter(col("content_key").eq(key))
        .first()
        .await?;
    let current = match existing.as_ref() {
        Some(row) => cms::parse_json(&row.document)?,
        None => documents::empty_global_document(&definition),
    };
    let document = documents::build_global_from_form(
        &definition,
        &current,
        &documents::optional_form_map(&form.content),
        &documents::optional_form_items(&form.items),
    )
    .map_err(global_validation_error)?;
    let status = match form.publication_action.as_deref() {
        Some("draft") => "draft".to_owned(),
        Some("published") => "published".to_owned(),
        Some("unpublished") => "unpublished".to_owned(),
        _ => form.status.clone(),
    };
    let published_at = (status == "published").then(laravel::now);
    let encoded = cms::json_string(&document)?;

    db::transaction(async |_tx| {
        if existing.is_some() {
            db::table("global_content")
                .filter(col("content_key").eq(key))
                .update(db::values! {
                    document: encoded.clone(),
                    status: status.clone(),
                    schema_version: 1,
                    published_at: published_at,
                    updated_at: laravel::now(),
                })
                .await?;
        } else {
            db::table("global_content")
                .insert(db::values! {
                    content_key: key,
                    document: encoded.clone(),
                    status: status.clone(),
                    schema_version: 1,
                    published_at: published_at,
                    created_at: laravel::now(),
                    updated_at: laravel::now(),
                })
                .await?;
        }
        record_version(key, &document).await?;
        Ok(())
    })
    .await?;

    Ok(Redirect::to(format!("/admin/{key}")).with("status", "Global content updated."))
}

fn global_validation_error(error: laravel::Error) -> laravel::Error {
    let mut errors = laravel::validation::InvalidInput::new();
    errors.add("content", error.to_string());
    errors.into()
}

async fn record_version(
    key: &str,
    document: &laravel::broadcast::__serde_json::Value,
) -> laravel::Result<()> {
    let content_type = format!("global_{key}");
    let version = db::table("content_versions")
        .filter(col("content_type").eq(&content_type))
        .filter(col("content_id").eq(key))
        .count()
        .await?
        + 1;
    db::table("content_versions")
        .insert(db::values! {
            content_type: content_type,
            content_id: key,
            version: version as i64,
            payload: Some(cms::json_string(document)?),
            created_at: laravel::now(),
        })
        .await?;
    Ok(())
}
