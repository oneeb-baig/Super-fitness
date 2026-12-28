use laravel::db::{self, col};
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::view::View;

use crate::models::{Category, MediaAsset, Product};

#[laravel::input]
#[validate(authenticated)]
pub struct CategoryInput {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(max_length(255), alpha_dash, ascii)]
    slug: Option<String>,
    #[validate(max_length(2000))]
    subtitle: Option<String>,
    #[validate(exists(MediaAsset::id))]
    image_media_id: Option<i64>,
}

pub async fn index() -> laravel::Result<View> {
    let categories = Category::query()
        .order_by(Category::name.asc())
        .order_by(Category::id.asc())
        .get()
        .await?;

    Ok(view(
        "admin.categories.index",
        data! { page => "categories", categories },
    ))
}

pub async fn create() -> laravel::Result<View> {
    category_form(None).await
}

pub async fn store(Valid(form): Valid<CategoryInput>) -> laravel::Result<Redirect> {
    let slug = resolve_slug(form.slug.as_deref(), &form.name);
    ensure_unique_slug(&slug, None).await?;

    db::table("categories")
        .insert(db::values! {
            name: form.name,
            slug: slug,
            subtitle: form.subtitle,
            image_media_id: form.image_media_id,
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
        .await?;

    Ok(Redirect::to("/admin/categories").with("status", "Category created."))
}

pub async fn edit(Params(id): Params<i64>) -> laravel::Result<View> {
    let category = Category::find_or_fail(id).await?;
    category_form(Some(category)).await
}

pub async fn update(
    Params(id): Params<i64>,
    Valid(form): Valid<CategoryInput>,
) -> laravel::Result<Redirect> {
    Category::find_or_fail(id).await?;
    let slug = resolve_slug(form.slug.as_deref(), &form.name);
    ensure_unique_slug(&slug, Some(id)).await?;

    db::table("categories")
        .filter(col("id").eq(id))
        .update(db::values! {
            name: form.name,
            slug: slug,
            subtitle: form.subtitle,
            image_media_id: form.image_media_id,
            updated_at: laravel::now(),
        })
        .await?;

    Ok(Redirect::to("/admin/categories").with("status", "Category updated."))
}

pub async fn destroy(Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let category = Category::find_or_fail(id).await?;
    let products = Product::query()
        .filter(Product::category_id.eq(id))
        .count()
        .await?;

    if products > 0 {
        return Ok(Redirect::to("/admin/categories").with(
            "error",
            format!(
                "Cannot delete '{}': {} product(s) still reference this category.",
                category.name, products
            ),
        ));
    }

    category.delete().await?;
    Ok(Redirect::to("/admin/categories").with("status", "Category deleted."))
}

async fn category_form(category: Option<Category>) -> laravel::Result<View> {
    let media_assets = MediaAsset::query()
        .order_by(MediaAsset::id.desc())
        .get()
        .await?;

    Ok(view(
        "admin.categories.form",
        data! { page => "categories", category, media_assets },
    ))
}

async fn ensure_unique_slug(slug: &str, ignore: Option<i64>) -> laravel::Result<()> {
    if slug.is_empty() {
        invalid!(slug => "Enter a valid slug using letters, numbers, dashes, or underscores.");
    }

    let matches = Category::query()
        .filter(Category::slug.eq(slug))
        .get()
        .await?;

    if matches.iter().any(|category| Some(category.id) != ignore) {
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
