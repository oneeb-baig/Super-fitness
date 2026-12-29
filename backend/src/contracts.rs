use std::collections::BTreeMap;

use laravel::broadcast::__serde_json::Value;
use laravel::model::__serde::Serialize;
use laravel::time::Timestamp;

#[derive(Serialize)]
#[serde(crate = "::laravel::model::__serde", rename_all = "camelCase")]
pub struct BrandResponse {
    pub id: String,
    pub name: String,
    pub slug: String,
}

#[derive(Serialize)]
#[serde(crate = "::laravel::model::__serde", rename_all = "camelCase")]
pub struct CategoryResponse {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub image: String,
    pub listing_count: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
}

#[derive(Serialize)]
#[serde(crate = "::laravel::model::__serde", rename_all = "camelCase")]
pub struct ConditionResponse {
    pub id: String,
    pub name: String,
    pub slug: String,
}

#[derive(Serialize)]
#[serde(crate = "::laravel::model::__serde", rename_all = "camelCase")]
pub struct ProductImageResponse {
    pub id: String,
    pub url: String,
    pub alt_text: String,
    pub position: i64,
    pub is_primary: bool,
}

#[derive(Serialize)]
#[serde(crate = "::laravel::model::__serde", rename_all = "camelCase")]
pub struct SeoResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub canonical_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub og_title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub og_description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub og_image: Option<String>,
}

#[derive(Serialize)]
#[serde(crate = "::laravel::model::__serde", rename_all = "camelCase")]
pub struct ProductResponse {
    pub id: String,
    pub sku: String,
    pub slug: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub brand: BrandResponse,
    pub category: CategoryResponse,
    pub condition: String,
    pub price: Option<f64>,
    pub price_minor: Option<i64>,
    pub price_type: String,
    pub currency: String,
    pub stock_quantity: i64,
    pub stock_status: String,
    pub availability: String,
    pub featured: bool,
    pub image: String,
    pub image_alt: String,
    pub images: Vec<ProductImageResponse>,
    pub specifications: BTreeMap<String, String>,
    pub seo: SeoResponse,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published_at: Option<Timestamp>,
}

#[derive(Serialize)]
#[serde(crate = "::laravel::model::__serde", rename_all = "camelCase")]
pub struct OrderRequestResponse {
    pub order_number: String,
    pub status: String,
    pub product_name: String,
    pub quantity: i64,
    pub total_minor: i64,
    pub currency: String,
}

#[derive(Serialize)]
#[serde(crate = "::laravel::model::__serde", rename_all = "camelCase")]
pub struct PaginationMeta {
    pub page: u64,
    pub per_page: u64,
    pub total: u64,
    pub last_page: u64,
    pub has_more_pages: bool,
}

#[derive(Serialize)]
#[serde(crate = "::laravel::model::__serde", rename_all = "camelCase")]
pub struct FilterOption {
    pub value: String,
    pub label: String,
    pub count: u64,
    pub selected: bool,
}

#[derive(Serialize)]
#[serde(crate = "::laravel::model::__serde", rename_all = "camelCase")]
pub struct FacetResponse {
    pub categories: Vec<FilterOption>,
    pub brands: Vec<FilterOption>,
    pub conditions: Vec<FilterOption>,
    pub prices: Vec<FilterOption>,
    pub availability: Vec<FilterOption>,
}

#[derive(Serialize)]
#[serde(crate = "::laravel::model::__serde", rename_all = "camelCase")]
pub struct CatalogListResponse {
    pub data: Vec<ProductResponse>,
    pub meta: PaginationMeta,
    pub filters: FacetResponse,
}

#[derive(Serialize)]
#[serde(crate = "::laravel::model::__serde", rename_all = "camelCase")]
pub struct BlogResponse {
    pub id: String,
    pub title: String,
    pub slug: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eyebrow: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub excerpt: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    pub image: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_alt: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Serialize)]
#[serde(crate = "::laravel::model::__serde", rename_all = "camelCase")]
pub struct PageSectionResponse {
    pub id: String,
    pub key: String,
    pub section_type: String,
    pub position: i64,
    pub enabled: bool,
    pub content: Value,
}

#[derive(Serialize)]
#[serde(crate = "::laravel::model::__serde", rename_all = "camelCase")]
pub struct PageResponse {
    pub id: String,
    pub title: String,
    pub slug: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    pub template_id: String,
    pub template_slug: String,
    pub schema_version: i64,
    pub sections: Vec<PageSectionResponse>,
    pub seo: SeoResponse,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Serialize)]
#[serde(crate = "::laravel::model::__serde", rename_all = "camelCase")]
pub struct GlobalContentResponse {
    pub key: String,
    pub document: Value,
    pub schema_version: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published_at: Option<Timestamp>,
    pub updated_at: Timestamp,
}
