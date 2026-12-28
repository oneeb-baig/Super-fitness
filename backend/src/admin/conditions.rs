use laravel::db::{self, col};
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::view::View;

use crate::models::{Condition, Product};

#[laravel::input]
#[validate(authenticated)]
pub struct ConditionInput {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(max_length(255), alpha_dash, ascii)]
    slug: Option<String>,
    #[serde(default)]
    #[validate(min_value(0))]
    sort_order: i64,
}

pub async fn index() -> laravel::Result<View> {
    let conditions = Condition::query()
        .order_by(Condition::sort_order.asc())
        .order_by(Condition::name.asc())
        .order_by(Condition::id.asc())
        .get()
        .await?;

    Ok(view(
        "admin.categories.conditions.index",
        data! { page => "conditions", conditions },
    ))
}

pub async fn create() -> laravel::Result<View> {
    condition_form(None)
}

pub async fn store(Valid(form): Valid<ConditionInput>) -> laravel::Result<Redirect> {
    let slug = resolve_slug(form.slug.as_deref(), &form.name);
    ensure_unique_slug(&slug, None).await?;

    db::table("conditions")
        .insert(db::values! {
            name: form.name,
            slug: slug,
            sort_order: form.sort_order,
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
        .await?;

    Ok(Redirect::to("/admin/conditions").with("status", "Condition created."))
}

pub async fn edit(Params(id): Params<i64>) -> laravel::Result<View> {
    let condition = Condition::find_or_fail(id).await?;
    condition_form(Some(condition))
}

pub async fn update(
    Params(id): Params<i64>,
    Valid(form): Valid<ConditionInput>,
) -> laravel::Result<Redirect> {
    Condition::find_or_fail(id).await?;
    let slug = resolve_slug(form.slug.as_deref(), &form.name);
    ensure_unique_slug(&slug, Some(id)).await?;

    db::table("conditions")
        .filter(col("id").eq(id))
        .update(db::values! {
            name: form.name,
            slug: slug,
            sort_order: form.sort_order,
            updated_at: laravel::now(),
        })
        .await?;

    Ok(Redirect::to("/admin/conditions").with("status", "Condition updated."))
}

pub async fn destroy(Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let condition = Condition::find_or_fail(id).await?;
    let products = Product::query()
        .filter(Product::condition_id.eq(id))
        .count()
        .await?;

    if products > 0 {
        return Ok(Redirect::to("/admin/conditions").with(
            "error",
            format!(
                "Cannot delete '{}': {} product(s) still reference this condition.",
                condition.name, products
            ),
        ));
    }

    condition.delete().await?;
    Ok(Redirect::to("/admin/conditions").with("status", "Condition deleted."))
}

fn condition_form(condition: Option<Condition>) -> laravel::Result<View> {
    Ok(view(
        "admin.categories.conditions.form",
        data! { page => "conditions", condition },
    ))
}

async fn ensure_unique_slug(slug: &str, ignore: Option<i64>) -> laravel::Result<()> {
    if slug.is_empty() {
        invalid!(slug => "Enter a valid slug using letters, numbers, dashes, or underscores.");
    }

    let matches = Condition::query()
        .filter(Condition::slug.eq(slug))
        .get()
        .await?;

    if matches.iter().any(|condition| Some(condition.id) != ignore) {
        invalid!(slug => "This slug has already been taken.");
    }

    Ok(())
}

fn resolve_slug(slug: Option<&str>, name: &str) -> String {
    slug.filter(|value| !value.trim().is_empty())
        .map(|value| value.trim().to_owned())
        .unwrap_or_else(|| slugify(name))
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
