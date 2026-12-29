use laravel::db::{self, col};
use laravel::time::Timestamp;

use crate::contracts::BlogResponse;

#[derive(db::FromRow)]
struct BlogRow {
    id: i64,
    title: String,
    slug: String,
    eyebrow: Option<String>,
    excerpt: Option<String>,
    body: Option<String>,
    image_alt: Option<String>,
    published_at: Option<Timestamp>,
    created_at: Timestamp,
    updated_at: Timestamp,
    media_id: Option<i64>,
    image_url: Option<String>,
}

fn published_query() -> db::Builder {
    db::table("blogs as b")
        .left_join(
            "media_assets as m",
            col("m.id").eq(col("b.image_media_id")) & col("m.visibility").eq("public"),
        )
        .select([
            "b.id",
            "b.title",
            "b.slug",
            "b.eyebrow",
            "b.excerpt",
            "b.body",
            "b.image_alt",
            "b.published_at",
            "b.created_at",
            "b.updated_at",
            "m.id as media_id",
            "m.public_url as image_url",
        ])
        .filter(col("b.status").eq("published"))
}

fn response(row: BlogRow) -> BlogResponse {
    let BlogRow {
        id,
        title,
        slug,
        eyebrow,
        excerpt,
        body,
        image_alt,
        published_at,
        created_at,
        updated_at,
        media_id,
        image_url,
    } = row;
    let image = media_id
        .map(|id| image_url.unwrap_or_else(|| format!("/media/{id}")))
        .unwrap_or_default();

    BlogResponse {
        id: id.to_string(),
        title,
        slug,
        eyebrow,
        excerpt,
        body,
        image,
        image_alt,
        published_at,
        created_at,
        updated_at,
    }
}

/// Public blog entries are limited to published rows and public media.
pub async fn list_published() -> laravel::Result<Vec<BlogResponse>> {
    let rows: Vec<BlogRow> = published_query()
        .order_by(col("b.published_at").desc())
        .order_by(col("b.id").desc())
        .get()
        .await?;
    Ok(rows.into_iter().map(response).collect())
}

pub async fn get_published(slug: &str) -> laravel::Result<Option<BlogResponse>> {
    let row: Option<BlogRow> = published_query()
        .filter(col("b.slug").eq(slug))
        .first()
        .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    if row
        .body
        .as_deref()
        .is_none_or(|body| body.trim().is_empty())
    {
        return Ok(None);
    }
    Ok(Some(response(row)))
}
