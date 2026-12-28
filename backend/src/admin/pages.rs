use laravel::db::{self, col};
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::view::View;

use crate::models::Page;

#[laravel::input]
#[validate(authenticated)]
pub struct PageInput {
    #[validate(required, max_length(255))]
    title: String,
    #[validate(max_length(255), alpha_dash, ascii)]
    slug: Option<String>,
    #[validate(max_length(100000))]
    body: Option<String>,
    #[validate(required, one_of(["draft", "published", "unpublished"]))]
    status: String,
    #[validate(max_length(255))]
    seo_title: Option<String>,
    #[validate(max_length(1000))]
    seo_description: Option<String>,
}

pub async fn index() -> laravel::Result<View> {
    let pages = Page::query()
        .order_by(Page::title.asc())
        .order_by(Page::id.asc())
        .get()
        .await?;

    Ok(view("admin.pages.index", data! { page => "pages", pages }))
}

pub async fn create() -> laravel::Result<View> {
    page_form(None)
}

pub async fn store(Valid(form): Valid<PageInput>) -> laravel::Result<Redirect> {
    let slug = resolve_slug(form.slug.as_deref(), &form.title);
    ensure_unique_slug(&slug, None).await?;

    db::table("pages")
        .insert(db::values! {
            title: form.title,
            slug: slug,
            body: form.body,
            status: form.status,
            seo_title: form.seo_title,
            seo_description: form.seo_description,
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
        .await?;

    Ok(Redirect::to("/admin/pages").with("status", "Page created."))
}

pub async fn edit(Params(id): Params<i64>) -> laravel::Result<View> {
    let page = Page::find_or_fail(id).await?;
    page_form(Some(page))
}

pub async fn update(
    Params(id): Params<i64>,
    Valid(form): Valid<PageInput>,
) -> laravel::Result<Redirect> {
    Page::find_or_fail(id).await?;
    let slug = resolve_slug(form.slug.as_deref(), &form.title);
    ensure_unique_slug(&slug, Some(id)).await?;

    db::table("pages")
        .filter(col("id").eq(id))
        .update(db::values! {
            title: form.title,
            slug: slug,
            body: form.body,
            status: form.status,
            seo_title: form.seo_title,
            seo_description: form.seo_description,
            updated_at: laravel::now(),
        })
        .await?;

    Ok(Redirect::to("/admin/pages").with("status", "Page updated."))
}

pub async fn destroy(Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let page = Page::find_or_fail(id).await?;
    page.delete().await?;

    Ok(Redirect::to("/admin/pages").with("status", "Page deleted."))
}

fn page_form(page: Option<Page>) -> laravel::Result<View> {
    Ok(view(
        "admin.pages.form",
        data! { page => "pages", cms_page => page },
    ))
}

async fn ensure_unique_slug(slug: &str, ignore: Option<i64>) -> laravel::Result<()> {
    if slug.is_empty() {
        invalid!(slug => "Enter a valid slug using letters, numbers, dashes, or underscores.");
    }

    let matches = Page::query().filter(Page::slug.eq(slug)).get().await?;

    if matches.iter().any(|page| Some(page.id) != ignore) {
        invalid!(slug => "This slug has already been taken.");
    }

    Ok(())
}

fn resolve_slug(slug: Option<&str>, title: &str) -> String {
    slug.filter(|value| !value.trim().is_empty())
        .map(|value| value.trim().to_owned())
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
