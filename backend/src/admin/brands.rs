use laravel::db::{self, col};
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::view::View;

use crate::models::{Brand, Product};

#[laravel::input]
#[validate(authenticated)]
pub struct BrandInput {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(max_length(255), alpha_dash, ascii)]
    slug: Option<String>,
}

pub async fn index() -> laravel::Result<View> {
    let brands = Brand::query()
        .order_by(Brand::name.asc())
        .order_by(Brand::id.asc())
        .get()
        .await?;

    Ok(view(
        "admin.brands.index",
        data! { page => "brands", brands },
    ))
}

pub async fn create() -> laravel::Result<View> {
    brand_form(None)
}

pub async fn store(Valid(form): Valid<BrandInput>) -> laravel::Result<Redirect> {
    let slug = resolve_slug(form.slug.as_deref(), &form.name);
    ensure_unique_slug(&slug, None).await?;

    db::table("brands")
        .insert(db::values! {
            name: form.name,
            slug: slug,
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
        .await?;

    Ok(Redirect::to("/admin/brands").with("status", "Brand created."))
}

pub async fn edit(Params(id): Params<i64>) -> laravel::Result<View> {
    let brand = Brand::find_or_fail(id).await?;
    brand_form(Some(brand))
}

pub async fn update(
    Params(id): Params<i64>,
    Valid(form): Valid<BrandInput>,
) -> laravel::Result<Redirect> {
    Brand::find_or_fail(id).await?;
    let slug = resolve_slug(form.slug.as_deref(), &form.name);
    ensure_unique_slug(&slug, Some(id)).await?;

    db::table("brands")
        .filter(col("id").eq(id))
        .update(db::values! {
            name: form.name,
            slug: slug,
            updated_at: laravel::now(),
        })
        .await?;

    Ok(Redirect::to("/admin/brands").with("status", "Brand updated."))
}

pub async fn destroy(Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let brand = Brand::find_or_fail(id).await?;
    let products = Product::query()
        .filter(Product::brand_id.eq(id))
        .count()
        .await?;

    if products > 0 {
        return Ok(Redirect::to("/admin/brands").with(
            "error",
            format!(
                "Cannot delete '{}': {} product(s) still reference this brand.",
                brand.name, products
            ),
        ));
    }

    brand.delete().await?;
    Ok(Redirect::to("/admin/brands").with("status", "Brand deleted."))
}

fn brand_form(brand: Option<Brand>) -> laravel::Result<View> {
    Ok(view("admin.brands.form", data! { page => "brands", brand }))
}

async fn ensure_unique_slug(slug: &str, ignore: Option<i64>) -> laravel::Result<()> {
    if slug.is_empty() {
        invalid!(slug => "Enter a valid slug using letters, numbers, dashes, or underscores.");
    }

    let matches = Brand::query().filter(Brand::slug.eq(slug)).get().await?;

    if matches.iter().any(|brand| Some(brand.id) != ignore) {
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
