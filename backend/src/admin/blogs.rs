use laravel::auth::Auth;
use laravel::db::{self, col};
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::view::View;

use crate::models::{Blog, MediaAsset, User};
use crate::rbac;

#[laravel::input]
#[validate(authenticated)]
pub struct BlogInput {
    #[validate(required, max_length(255))]
    title: String,
    #[validate(max_length(255), alpha_dash, ascii)]
    slug: Option<String>,
    #[validate(max_length(255))]
    eyebrow: Option<String>,
    #[validate(max_length(2000))]
    excerpt: Option<String>,
    #[validate(max_length(100000))]
    body: Option<String>,
    #[validate(exists(MediaAsset::id))]
    image_media_id: Option<i64>,
    #[validate(max_length(255))]
    image_alt: Option<String>,
    #[validate(required, one_of(["draft", "published", "unpublished"]))]
    status: String,
}

pub async fn index() -> laravel::Result<View> {
    let blogs = Blog::query()
        .order_by(Blog::updated_at.desc())
        .order_by(Blog::id.desc())
        .get()
        .await?;

    Ok(view("admin.blogs.index", data! { page => "blogs", blogs }))
}

pub async fn create(auth: Auth<User>) -> laravel::Result<View> {
    let actor = auth.user().await?.or_abort(401)?;
    blog_form(None, &actor).await
}

pub async fn store(auth: Auth<User>, Valid(form): Valid<BlogInput>) -> laravel::Result<Redirect> {
    let actor = auth.user().await?.or_abort(401)?;
    let status = form.status.clone();
    ensure_publication(&actor, None, &status).await?;
    let slug = resolve_slug(form.slug.as_deref(), &form.title);
    ensure_unique_slug(&slug, None).await?;
    let published_at = (status == "published").then(|| laravel::now().timestamp());

    db::table("blogs")
        .insert(db::values! {
            title: form.title.clone(),
            slug: slug,
            eyebrow: form.eyebrow.clone(),
            excerpt: form.excerpt.clone(),
            body: form.body.clone(),
            image_media_id: form.image_media_id,
            image_alt: form.image_alt.clone(),
            status: status,
            published_at: published_at,
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
        .await?;

    Ok(Redirect::to("/admin/blogs").with("status", "Blog created."))
}

pub async fn edit(Params(id): Params<i64>, auth: Auth<User>) -> laravel::Result<View> {
    let actor = auth.user().await?.or_abort(401)?;
    let blog = Blog::find_or_fail(id).await?;
    blog_form(Some(blog), &actor).await
}

pub async fn update(
    Params(id): Params<i64>,
    auth: Auth<User>,
    Valid(form): Valid<BlogInput>,
) -> laravel::Result<Redirect> {
    let actor = auth.user().await?.or_abort(401)?;
    let existing = Blog::find_or_fail(id).await?;
    let status = form.status.clone();
    ensure_publication(&actor, Some(&existing), &status).await?;
    let slug = resolve_slug(form.slug.as_deref(), &form.title);
    ensure_unique_slug(&slug, Some(id)).await?;
    let published_at = if status == "published" {
        if existing.status == "published" {
            existing.published_at
        } else {
            Some(laravel::now().timestamp())
        }
    } else {
        None
    };

    db::table("blogs")
        .filter(col("id").eq(id))
        .update(db::values! {
            title: form.title.clone(),
            slug: slug,
            eyebrow: form.eyebrow.clone(),
            excerpt: form.excerpt.clone(),
            body: form.body.clone(),
            image_media_id: form.image_media_id,
            image_alt: form.image_alt.clone(),
            status: status,
            published_at: published_at,
            updated_at: laravel::now(),
        })
        .await?;

    Ok(Redirect::to(format!("/admin/blogs/{id}/edit")).with("status", "Blog updated."))
}

pub async fn destroy(Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let blog = Blog::find_or_fail(id).await?;
    blog.delete().await?;
    Ok(Redirect::to("/admin/blogs").with("status", "Blog deleted."))
}

async fn blog_form(blog: Option<Blog>, actor: &User) -> laravel::Result<View> {
    let can_media_view = rbac::has_permission(actor, "media.view").await?;
    let can_media_edit = rbac::has_permission(actor, "media.edit").await?
        || rbac::has_permission(actor, "media.upload").await?;
    let can_manage_publication = rbac::has_permission(actor, "blogs.publish").await?
        || rbac::has_permission(actor, "blogs.unpublish").await?;
    let media_assets = if can_media_view {
        MediaAsset::query()
            .order_by(MediaAsset::id.desc())
            .get()
            .await?
    } else {
        Vec::new()
    };

    Ok(view(
        "admin.blogs.form",
        data! {
            page => "blogs",
            blog,
            media_assets,
            can_media_view,
            can_media_edit,
            can_manage_publication,
        },
    ))
}

async fn ensure_publication(
    actor: &User,
    existing: Option<&Blog>,
    new_status: &str,
) -> laravel::Result<()> {
    let old_status = existing.map(|blog| blog.status.as_str());
    if old_status == Some(new_status) {
        return Ok(());
    }
    if new_status == "published" && old_status != Some("published") {
        rbac::authorize(actor, "blogs.publish").await?;
    }
    if (old_status == Some("published") && new_status != "published")
        || (new_status == "unpublished" && old_status != Some("unpublished"))
    {
        rbac::authorize(actor, "blogs.unpublish").await?;
    }
    Ok(())
}

async fn ensure_unique_slug(slug: &str, ignore: Option<i64>) -> laravel::Result<()> {
    if slug.is_empty() {
        invalid!(slug => "Enter a valid slug using letters, numbers, dashes, or underscores.");
    }

    let matches = Blog::query().filter(Blog::slug.eq(slug)).get().await?;
    if matches.iter().any(|blog| Some(blog.id) != ignore) {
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
