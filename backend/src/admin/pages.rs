use std::collections::BTreeMap;

use std::collections::BTreeSet;

use laravel::auth::Auth;
use laravel::broadcast::__serde_json::Value;
use laravel::db::{self, col};
use laravel::model::__serde::Serialize;
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::view::View;

use crate::cms::documents;
use crate::cms::registry;
use crate::cms::{self, object, string};
use crate::models::{Page, User};
use crate::rbac;

#[laravel::input]
#[validate(authenticated)]
pub struct PageInput {
    #[validate(required, max_length(255))]
    title: String,
    #[validate(max_length(255))]
    slug: Option<String>,
    #[validate(max_length(100000))]
    body: Option<String>,
    #[validate(max_length(100))]
    template_id: Option<String>,
    #[validate(required, one_of(["draft", "published", "unpublished"]))]
    status: String,
    #[validate(max_length(255))]
    seo_title: Option<String>,
    #[validate(max_length(1000))]
    seo_description: Option<String>,
    #[serde(default)]
    sections: Vec<SectionInput>,
    #[serde(default)]
    move_section: Option<String>,
    #[serde(default)]
    publication_action: Option<String>,
}

#[laravel::input]
pub struct SectionInput {
    #[serde(default)]
    id: Option<i64>,
    section_key: String,
    section_type: String,
    #[serde(default)]
    position: i64,
    #[serde(default)]
    enabled: bool,
    #[serde(default)]
    content: BTreeMap<String, Option<String>>,
    #[serde(default)]
    items: Vec<BTreeMap<String, Option<String>>>,
}

#[derive(db::FromRow, Serialize)]
#[serde(crate = "::laravel::model::__serde")]
struct PageRow {
    id: i64,
    title: String,
    slug: String,
    body: Option<String>,
    status: String,
    seo_title: Option<String>,
    seo_description: Option<String>,
    template_id: String,
    schema_version: i64,
    published_at: Option<laravel::time::Timestamp>,
    created_at: laravel::time::Timestamp,
    updated_at: laravel::time::Timestamp,
}

#[derive(db::FromRow)]
struct SectionRow {
    id: i64,
    section_key: String,
    section_type: String,
    position: i64,
    enabled: bool,
    content: String,
}

#[derive(db::FromRow)]
struct SectionIdRow {
    id: i64,
}

pub async fn index() -> laravel::Result<View> {
    let pages: Vec<PageRow> = db::table("pages")
        .order_by("title")
        .order_by("id")
        .get()
        .await?;
    Ok(view("admin.pages.index", data! { page => "pages", pages }))
}

pub async fn create(auth: Auth<User>, request: Request) -> laravel::Result<View> {
    let actor = auth.user().await?.or_abort(401)?;
    page_form(None, &request, &actor).await
}

pub async fn store(auth: Auth<User>, Valid(form): Valid<PageInput>) -> laravel::Result<Redirect> {
    let actor = auth.user().await?.or_abort(401)?;
    let template_id = resolve_template(&form).await?;
    let slug = resolve_slug(form.slug.as_deref(), &form.title, template_id.as_deref());
    ensure_unique_slug(&slug, None).await?;
    let status = publication_status(&form);
    ensure_page_publication(&actor, None, &status).await?;
    ensure_page_seo_access(&actor, None, &form).await?;
    ensure_page_sections_access(&actor, None, &form, template_id.is_some()).await?;
    let structured = template_id.is_some();
    let sections = if structured {
        build_submitted_sections(template_id.as_deref().unwrap_or_default(), &form.sections).await?
    } else {
        Vec::new()
    };
    let template = template_id.as_deref().and_then(registry::template);
    let schema_version = template
        .as_ref()
        .map_or(1, |template| template.schema_version);
    let template_id = template_id.unwrap_or_else(|| "default".to_owned());
    let published_at = (status == "published").then(laravel::now);
    let body = if structured { None } else { form.body.clone() };
    let can_edit_seo = rbac::has_permission(&actor, "seo.edit").await?;
    let seo_title = if can_edit_seo {
        form.seo_title.clone()
    } else {
        None
    };
    let seo_description = if can_edit_seo {
        form.seo_description.clone()
    } else {
        None
    };

    db::transaction(async |_tx| {
        let page_id = db::table("pages")
            .insert_get_id(
                db::values! {
                    title: form.title.clone(),
                    slug: slug.clone(),
                    body: body.clone(),
                    status: status.clone(),
                    seo_title: seo_title.clone(),
                    seo_description: seo_description.clone(),
                    template_id: template_id.clone(),
                    schema_version: schema_version,
                    published_at: published_at,
                    created_at: laravel::now(),
                    updated_at: laravel::now(),
                },
                "id",
            )
            .await?;
        insert_sections(page_id, &sections).await?;
        record_version(page_id, &form, &sections, status.as_str()).await?;
        Ok(())
    })
    .await?;

    Ok(Redirect::to("/admin/pages").with("status", "Page created."))
}

pub async fn edit(
    Params(id): Params<i64>,
    auth: Auth<User>,
    request: Request,
) -> laravel::Result<View> {
    let actor = auth.user().await?.or_abort(401)?;
    let page: Option<PageRow> = db::table("pages").filter(col("id").eq(id)).first().await?;
    let page = page.or_abort(404)?;
    page_form(Some(page), &request, &actor).await
}

pub async fn update(
    Params(id): Params<i64>,
    auth: Auth<User>,
    Valid(form): Valid<PageInput>,
) -> laravel::Result<Redirect> {
    let actor = auth.user().await?.or_abort(401)?;
    let existing: Option<PageRow> = db::table("pages").filter(col("id").eq(id)).first().await?;
    let existing = existing.or_abort(404)?;
    let template_id = resolve_template(&form).await?;
    let slug = resolve_slug(form.slug.as_deref(), &form.title, template_id.as_deref());
    ensure_unique_slug(&slug, Some(id)).await?;
    let status = publication_status(&form);
    ensure_page_publication(&actor, Some(&existing), &status).await?;
    ensure_page_seo_access(&actor, Some(&existing), &form).await?;
    let changing_template = template_id.as_deref() != Some(existing.template_id.as_str());
    let preserve_sections = template_id.is_some()
        && !changing_template
        && form.sections.is_empty()
        && form.move_section.is_none();
    ensure_page_sections_access(
        &actor,
        Some(id),
        &form,
        template_id.is_some() && !preserve_sections,
    )
    .await?;
    let structured = template_id.is_some();
    let mut sections = if structured && !preserve_sections {
        build_submitted_sections(template_id.as_deref().unwrap_or_default(), &form.sections).await?
    } else {
        Vec::new()
    };

    if let Some(move_section) = form.move_section.as_deref() {
        move_section_in_form(&mut sections, &form.sections, move_section)?;
    }

    let template = template_id.as_deref().and_then(registry::template);
    let schema_version = template
        .as_ref()
        .map_or(existing.schema_version, |template| template.schema_version);
    let can_edit_seo = rbac::has_permission(&actor, "seo.edit").await?;
    let seo_title = if can_edit_seo {
        form.seo_title.clone()
    } else {
        existing.seo_title.clone()
    };
    let seo_description = if can_edit_seo {
        form.seo_description.clone()
    } else {
        existing.seo_description.clone()
    };
    let template_id = template_id.unwrap_or(existing.template_id);
    let published_at = (status == "published").then(laravel::now);
    let body = if structured { None } else { form.body.clone() };

    db::transaction(async |_tx| {
        db::table("pages")
            .filter(col("id").eq(id))
            .update(db::values! {
                title: form.title.clone(),
                slug: slug.clone(),
                body: body.clone(),
                status: status.clone(),
                seo_title: seo_title.clone(),
                seo_description: seo_description.clone(),
                template_id: template_id.clone(),
                schema_version: schema_version,
                published_at: published_at,
                updated_at: laravel::now(),
            })
            .await?;
        if structured && !preserve_sections {
            db::table("page_sections")
                .filter(col("page_id").eq(id))
                .delete()
                .await?;
            insert_sections(id, &sections).await?;
        }
        record_version(id, &form, &sections, status.as_str()).await?;
        Ok(())
    })
    .await?;

    Ok(Redirect::to(format!("/admin/pages/{id}/edit")).with("status", "Page updated."))
}

pub async fn destroy(Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let page = Page::find_or_fail(id).await?;
    page.delete().await?;
    Ok(Redirect::to("/admin/pages").with("status", "Page deleted."))
}

async fn ensure_page_publication(
    actor: &User,
    existing: Option<&PageRow>,
    new_status: &str,
) -> laravel::Result<()> {
    let old_status = existing.map(|page| page.status.as_str());
    if old_status == Some(new_status) {
        return Ok(());
    }
    if new_status == "published" && old_status != Some("published") {
        rbac::authorize(actor, "pages.publish").await?;
    }
    if (old_status == Some("published") && new_status != "published")
        || (new_status == "unpublished" && old_status != Some("unpublished"))
    {
        rbac::authorize(actor, "pages.unpublish").await?;
    }
    Ok(())
}

async fn ensure_page_seo_access(
    actor: &User,
    existing: Option<&PageRow>,
    form: &PageInput,
) -> laravel::Result<()> {
    let can_edit = rbac::has_permission(actor, "seo.edit").await?;
    let changed = match existing {
        Some(page) => {
            let title_changed = form.seo_title.as_deref() != page.seo_title.as_deref();
            let description_changed =
                form.seo_description.as_deref() != page.seo_description.as_deref();
            if can_edit {
                title_changed || description_changed
            } else {
                (form.seo_title.is_some() && title_changed)
                    || (form.seo_description.is_some() && description_changed)
            }
        }
        None => {
            form.seo_title
                .as_deref()
                .is_some_and(|value| !value.trim().is_empty())
                || form
                    .seo_description
                    .as_deref()
                    .is_some_and(|value| !value.trim().is_empty())
        }
    };
    if changed {
        rbac::authorize(actor, "seo.edit").await?;
    }
    Ok(())
}

async fn ensure_page_sections_access(
    actor: &User,
    page_id: Option<i64>,
    form: &PageInput,
    structured: bool,
) -> laravel::Result<()> {
    if !structured {
        return Ok(());
    }
    let Some(page_id) = page_id else {
        return rbac::authorize(actor, "page_sections.create").await;
    };

    let existing: Vec<SectionIdRow> = db::table("page_sections")
        .filter(col("page_id").eq(page_id))
        .select(["id"])
        .get()
        .await?;
    let existing_ids = existing
        .into_iter()
        .map(|row| row.id)
        .collect::<BTreeSet<_>>();
    let submitted_ids = form
        .sections
        .iter()
        .filter_map(|section| section.id)
        .collect::<BTreeSet<_>>();
    if existing_ids.difference(&submitted_ids).next().is_some() {
        rbac::authorize(actor, "page_sections.delete").await?;
    }
    if form.sections.iter().any(|section| section.id.is_none()) {
        rbac::authorize(actor, "page_sections.create").await?;
    }
    if form.move_section.is_some() {
        rbac::authorize(actor, "page_sections.reorder").await?;
    }
    if !form.sections.is_empty() {
        rbac::authorize(actor, "page_sections.edit").await?;
    }
    Ok(())
}

async fn page_form(
    page: Option<PageRow>,
    request: &Request,
    actor: &User,
) -> laravel::Result<View> {
    let templates = registry::templates()
        .iter()
        .map(|template| {
            object(vec![
                ("templateId", string(&template.template_id)),
                ("name", string(&template.name)),
                ("slug", string(&template.slug)),
                (
                    "schemaVersion",
                    laravel::broadcast::__serde_json::Value::from(template.schema_version),
                ),
            ])
        })
        .collect::<Vec<_>>();
    let old_template_id = request.old::<String>("template_id");
    let template_id = old_template_id
        .as_deref()
        .or(page.as_ref().map(|page| page.template_id.as_str()))
        .unwrap_or("home");
    let can_view_sections = rbac::has_permission(actor, "page_sections.view").await?;
    let sections = if !can_view_sections {
        Vec::new()
    } else if let Some(old_sections) = request.old::<Value>("sections") {
        let input = documents::list_from_value(&old_sections)
            .iter()
            .filter_map(old_section)
            .collect::<Vec<_>>();
        editor_sections_from_input(&input, template_id)
    } else {
        match page.as_ref() {
            Some(page) => editor_sections(page).await?,
            None => Vec::new(),
        }
    };
    Ok(view(
        "admin.pages.form",
        data! {
            page => "pages",
            cms_page => page,
            templates => templates,
            editor_sections => sections,
            can_view_sections,
            can_edit_sections => rbac::has_permission(actor, "page_sections.edit").await?,
            can_reorder_sections => rbac::has_permission(actor, "page_sections.reorder").await?,
            can_publish => rbac::has_permission(actor, "pages.publish").await?,
            can_unpublish => rbac::has_permission(actor, "pages.unpublish").await?,
            can_view_seo => rbac::has_permission(actor, "seo.view").await?,
            can_edit_seo => rbac::has_permission(actor, "seo.edit").await?,
            can_media_view => rbac::has_permission(actor, "media.view").await?,
            can_media_upload => rbac::has_permission(actor, "media.upload").await?,
            can_media_edit => rbac::has_permission(actor, "media.edit").await?,
        },
    ))
}

fn old_string(value: Option<&Value>) -> Option<String> {
    match value {
        Some(Value::String(value)) => Some(value.clone()),
        Some(Value::Number(value)) => Some(value.to_string()),
        Some(Value::Bool(value)) => Some(value.to_string()),
        _ => None,
    }
}

fn old_section(input: &Value) -> Option<SectionInput> {
    let object = input.as_object()?;
    let enabled = old_string(object.get("enabled")).is_some_and(|value| {
        matches!(
            value.to_ascii_lowercase().as_str(),
            "1" | "true" | "on" | "yes"
        )
    });
    Some(SectionInput {
        id: old_string(object.get("id")).and_then(|value| value.parse().ok()),
        section_key: old_string(object.get("section_key")).unwrap_or_default(),
        section_type: old_string(object.get("section_type")).unwrap_or_default(),
        position: old_string(object.get("position"))
            .and_then(|value| value.parse().ok())
            .unwrap_or(0),
        enabled,
        content: documents::optional_form_map_from_value(
            object.get("content").unwrap_or(&Value::Null),
        ),
        items: documents::optional_form_items_from_value(
            object.get("items").unwrap_or(&Value::Null),
        ),
    })
}

fn editor_sections_from_input(
    input: &[SectionInput],
    template_id: &str,
) -> Vec<laravel::broadcast::__serde_json::Value> {
    let template = registry::template(template_id);
    input
        .iter()
        .map(|section| {
            let definition = template.as_ref().and_then(|template| {
                template
                    .sections
                    .iter()
                    .find(|definition| definition.section_type == section.section_type)
            });
            let fields = definition
                .map(|section| registry::fields_schema(&section.fields))
                .unwrap_or_else(|| laravel::broadcast::__serde_json::Value::Array(Vec::new()));
            let item_fields = definition
                .map(|section| registry::fields_schema(&section.item_fields))
                .unwrap_or_else(|| laravel::broadcast::__serde_json::Value::Array(Vec::new()));
            object(vec![
                (
                    "id",
                    section
                        .id
                        .map(laravel::broadcast::__serde_json::Value::from)
                        .unwrap_or(laravel::broadcast::__serde_json::Value::Null),
                ),
                ("key", string(&section.section_key)),
                ("type", string(&section.section_type)),
                (
                    "label",
                    string(
                        definition
                            .map(|definition| definition.label.as_str())
                            .unwrap_or(&section.section_type),
                    ),
                ),
                (
                    "position",
                    laravel::broadcast::__serde_json::Value::from(section.position),
                ),
                (
                    "enabled",
                    laravel::broadcast::__serde_json::Value::from(section.enabled),
                ),
                (
                    "content",
                    documents::form_map_value(&documents::optional_form_map(&section.content)),
                ),
                (
                    "items",
                    documents::form_items_value(&documents::optional_form_items(&section.items)),
                ),
                ("fields", fields),
                ("itemFields", item_fields),
            ])
        })
        .collect()
}

async fn editor_sections(
    page: &PageRow,
) -> laravel::Result<Vec<laravel::broadcast::__serde_json::Value>> {
    let rows: Vec<SectionRow> = db::table("page_sections")
        .filter(col("page_id").eq(page.id))
        .order_by("position")
        .order_by("id")
        .get()
        .await?;
    let template = registry::template(&page.template_id);
    let mut output = Vec::new();
    for row in rows {
        let content = cms::parse_json(&row.content)?;
        let (scalar, items) = documents::form_maps_from_value(&content);
        let definition = template.as_ref().and_then(|template| {
            template
                .sections
                .iter()
                .find(|section| section.section_type == row.section_type)
        });
        let fields = definition
            .map(|section| registry::fields_schema(&section.fields))
            .unwrap_or_else(|| laravel::broadcast::__serde_json::Value::Array(Vec::new()));
        let item_fields = definition
            .map(|section| registry::fields_schema(&section.item_fields))
            .unwrap_or_else(|| laravel::broadcast::__serde_json::Value::Array(Vec::new()));
        output.push(object(vec![
            ("id", laravel::broadcast::__serde_json::Value::from(row.id)),
            ("key", string(&row.section_key)),
            ("type", string(&row.section_type)),
            (
                "label",
                string(
                    definition
                        .map(|section| section.label.as_str())
                        .unwrap_or(&row.section_type),
                ),
            ),
            (
                "position",
                laravel::broadcast::__serde_json::Value::from(row.position),
            ),
            (
                "enabled",
                laravel::broadcast::__serde_json::Value::from(row.enabled),
            ),
            ("content", documents::form_map_value(&scalar)),
            ("items", documents::form_items_value(&items)),
            ("fields", fields),
            ("itemFields", item_fields),
        ]));
    }
    Ok(output)
}

async fn resolve_template(form: &PageInput) -> laravel::Result<Option<String>> {
    let Some(template_id) = form
        .template_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return Ok(None);
    };
    if template_id == "default" {
        return Ok(None);
    }
    if registry::template(template_id).is_none() {
        invalid!(template_id => "Select a registered page template.");
    }
    Ok(Some(template_id.to_owned()))
}

fn section_validation_error(error: laravel::Error) -> laravel::Error {
    if let Some(invalid) = error.downcast_ref::<laravel::validation::InvalidInput>() {
        let mut errors = invalid.clone();
        errors.add("sections", "One or more content sections are invalid.");
        return errors.into();
    }
    let mut errors = laravel::validation::InvalidInput::new();
    errors.add("sections", error.to_string());
    errors.into()
}

async fn build_submitted_sections(
    template_id: &str,
    input: &[SectionInput],
) -> laravel::Result<
    Vec<(
        String,
        String,
        i64,
        bool,
        laravel::broadcast::__serde_json::Value,
    )>,
> {
    let template = registry::template(template_id)
        .ok_or_else(|| laravel::abort_with(422, "The selected page template is not registered."))?;
    let mut output = Vec::new();
    let mut keys = Vec::new();
    for (index, section) in input.iter().enumerate() {
        if section.section_key.trim().is_empty() || keys.contains(&section.section_key) {
            invalid!(sections => "Every section must have a unique key.");
        }
        let definition = template
            .sections
            .iter()
            .find(|definition| definition.section_type == section.section_type)
            .ok_or_else(|| {
                laravel::abort_with(422, "A section type is not supported by this template.")
            })?;
        let content = documents::build_section_from_form(
            definition,
            &documents::optional_form_map(&section.content),
            &documents::optional_form_items(&section.items),
        )
        .map_err(section_validation_error)?;
        documents::validate_section(
            &template,
            &section.section_type,
            &content,
            &format!("sections.{index}.content"),
            &format!("sections.{index}.items"),
        )
        .map_err(section_validation_error)?;
        keys.push(section.section_key.clone());
        output.push((
            section.section_key.clone(),
            section.section_type.clone(),
            index as i64,
            section.enabled,
            content,
        ));
    }
    if output.is_empty() {
        for (key, section_type, position, enabled, content) in
            registry::initial_sections(template_id)
        {
            output.push((key, section_type, position, enabled, content));
        }
    }
    Ok(output)
}

fn move_section_in_form(
    sections: &mut [(
        String,
        String,
        i64,
        bool,
        laravel::broadcast::__serde_json::Value,
    )],
    input: &[SectionInput],
    move_section: &str,
) -> laravel::Result<()> {
    let Some((id, direction)) = move_section.split_once(':') else {
        return Ok(());
    };
    let Ok(id) = id.parse::<i64>() else {
        return Ok(());
    };
    let Some(index) = input.iter().position(|section| section.id == Some(id)) else {
        return Ok(());
    };
    let target = match direction {
        "up" if index > 0 => index - 1,
        "down" if index + 1 < input.len() => index + 1,
        _ => return Ok(()),
    };
    sections.swap(index, target);
    for (position, section) in sections.iter_mut().enumerate() {
        section.2 = position as i64;
    }
    Ok(())
}

async fn insert_sections(
    page_id: i64,
    sections: &[(
        String,
        String,
        i64,
        bool,
        laravel::broadcast::__serde_json::Value,
    )],
) -> laravel::Result<()> {
    for (key, section_type, position, enabled, content) in sections {
        db::table("page_sections")
            .insert(db::values! {
                page_id: page_id,
                section_key: key.clone(),
                section_type: section_type.clone(),
                position: *position,
                enabled: *enabled,
                content: cms::json_string(content)?,
                created_at: laravel::now(),
                updated_at: laravel::now(),
            })
            .await?;
    }
    Ok(())
}

async fn record_version(
    page_id: i64,
    form: &PageInput,
    sections: &[(
        String,
        String,
        i64,
        bool,
        laravel::broadcast::__serde_json::Value,
    )],
    status: &str,
) -> laravel::Result<()> {
    let version = db::table("content_versions")
        .filter(col("content_type").eq("page"))
        .filter(col("content_id").eq(page_id.to_string()))
        .count()
        .await?
        + 1;
    let payload = object(vec![
        ("title", string(&form.title)),
        ("slug", string(&form.slug.clone().unwrap_or_default())),
        ("status", string(status)),
        (
            "sections",
            laravel::broadcast::__serde_json::Value::Array(
                sections
                    .iter()
                    .map(|(key, section_type, position, enabled, content)| {
                        object(vec![
                            ("key", string(key)),
                            ("type", string(section_type)),
                            (
                                "position",
                                laravel::broadcast::__serde_json::Value::from(*position),
                            ),
                            (
                                "enabled",
                                laravel::broadcast::__serde_json::Value::from(*enabled),
                            ),
                            ("content", content.clone()),
                        ])
                    })
                    .collect(),
            ),
        ),
    ]);
    db::table("content_versions")
        .insert(db::values! {
            content_type: "page",
            content_id: page_id.to_string(),
            version: version as i64,
            payload: Some(cms::json_string(&payload)?),
            created_at: laravel::now(),
        })
        .await?;
    Ok(())
}

fn publication_status(form: &PageInput) -> String {
    match form.publication_action.as_deref() {
        Some("draft") => "draft".to_owned(),
        Some("published") => "published".to_owned(),
        Some("unpublished") => "unpublished".to_owned(),
        _ => form.status.clone(),
    }
}

async fn ensure_unique_slug(slug: &str, ignore: Option<i64>) -> laravel::Result<()> {
    if slug.is_empty()
        || !slug.chars().all(|character| {
            character.is_ascii_alphanumeric() || character == '-' || character == '_'
        })
    {
        invalid!(slug => "Enter a valid slug using letters, numbers, dashes, or underscores.");
    }
    let matches = Page::query().filter(Page::slug.eq(slug)).get().await?;
    if matches.iter().any(|page| Some(page.id) != ignore) {
        invalid!(slug => "This slug has already been taken.");
    }
    Ok(())
}

fn resolve_slug(slug: Option<&str>, title: &str, template_id: Option<&str>) -> String {
    slug.filter(|value| !value.trim().is_empty())
        .map(|value| value.trim().to_owned())
        .or_else(|| match template_id {
            Some("home") => Some("home".to_owned()),
            Some("inventory") => Some("inventory".to_owned()),
            Some("product_detail") => Some("product-details".to_owned()),
            _ => None,
        })
        .unwrap_or_else(|| slugify(title))
}

fn slugify(value: &str) -> String {
    let mut slug = String::new();
    let mut separator = false;
    for character in value.chars() {
        if character.is_ascii_alphanumeric() {
            if separator && !slug.is_empty() {
                slug.push('-');
            }
            separator = false;
            slug.push(character.to_ascii_lowercase());
        } else {
            separator = true;
        }
    }
    slug
}
