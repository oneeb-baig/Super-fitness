use laravel::db::{self, col};
use laravel::time::Timestamp;

use crate::contracts::{GlobalContentResponse, PageResponse, PageSectionResponse, SeoResponse};

use super::registry;

#[derive(db::FromRow)]
struct PageRow {
    id: i64,
    title: String,
    slug: String,
    body: Option<String>,
    seo_title: Option<String>,
    seo_description: Option<String>,
    template_id: String,
    schema_version: i64,
    published_at: Option<Timestamp>,
    created_at: Timestamp,
    updated_at: Timestamp,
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
struct GlobalRow {
    content_key: String,
    document: String,
    schema_version: i64,
    published_at: Option<Timestamp>,
    updated_at: Timestamp,
}

pub async fn get_page(slug: &str) -> laravel::Result<Option<PageResponse>> {
    let row: Option<PageRow> = db::table("pages")
        .filter(col("slug").eq(slug))
        .filter(col("status").eq("published"))
        .first()
        .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    page_response(row).await.map(Some)
}

pub async fn list_pages() -> laravel::Result<Vec<PageResponse>> {
    let rows: Vec<PageRow> = db::table("pages")
        .filter(col("status").eq("published"))
        .order_by("id")
        .get()
        .await?;
    let mut pages = Vec::new();
    for row in rows {
        pages.push(page_response(row).await?);
    }
    Ok(pages)
}

async fn page_response(row: PageRow) -> laravel::Result<PageResponse> {
    let sections: Vec<SectionRow> = db::table("page_sections")
        .filter(col("page_id").eq(row.id))
        .filter(col("enabled").eq(true))
        .order_by("position")
        .order_by("id")
        .get()
        .await?;
    let mut response_sections = Vec::new();
    for section in sections {
        response_sections.push(PageSectionResponse {
            id: section.id.to_string(),
            key: section.section_key,
            section_type: section.section_type,
            position: section.position,
            enabled: section.enabled,
            content: super::parse_json(&section.content)?,
        });
    }
    let template_slug = registry::template(&row.template_id)
        .map(|template| template.slug)
        .unwrap_or_else(|| row.slug.clone());
    Ok(PageResponse {
        id: row.id.to_string(),
        title: row.title,
        slug: row.slug,
        body: row.body,
        template_id: row.template_id,
        template_slug,
        schema_version: row.schema_version,
        sections: response_sections,
        seo: SeoResponse {
            title: row.seo_title,
            description: row.seo_description,
            canonical_url: None,
            og_title: None,
            og_description: None,
            og_image: None,
        },
        published_at: row.published_at,
        created_at: row.created_at,
        updated_at: row.updated_at,
    })
}

pub async fn get_global(key: &str) -> laravel::Result<Option<GlobalContentResponse>> {
    if !["header", "footer"].contains(&key) {
        return Ok(None);
    }
    let row: Option<GlobalRow> = db::table("global_content")
        .filter(col("content_key").eq(key))
        .filter(col("status").eq("published"))
        .first()
        .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    Ok(Some(GlobalContentResponse {
        key: row.content_key,
        document: super::parse_json(&row.document)?,
        schema_version: row.schema_version,
        published_at: row.published_at,
        updated_at: row.updated_at,
    }))
}
