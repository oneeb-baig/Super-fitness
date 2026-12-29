use std::collections::BTreeMap;

use laravel::auth::{Authenticatable, RememberToken};
use laravel::db;
use laravel::hash::PasswordHash;
use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;

#[model]
pub struct MediaAsset {
    pub id: i64,
    #[default]
    #[serde(skip)]
    pub disk: String,
    #[serde(skip)]
    pub path: String,
    #[default]
    pub visibility: String,
    pub mime_type: String,
    pub public_url: Option<String>,
    pub size_bytes: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub product_images: HasMany<ProductImage>,
}

#[model]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub subtitle: Option<String>,
    pub image_media_id: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub products: HasMany<Product>,
    #[belongs_to(foreign_key = "image_media_id")]
    pub image: BelongsTo<Option<MediaAsset>>,
}

#[model]
pub struct Blog {
    pub id: i64,
    pub title: String,
    pub slug: String,
    pub eyebrow: Option<String>,
    pub excerpt: Option<String>,
    pub body: Option<String>,
    pub image_media_id: Option<i64>,
    pub image_alt: Option<String>,
    #[default]
    pub status: String,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "image_media_id")]
    pub image: BelongsTo<Option<MediaAsset>>,
}

#[model]
pub struct Brand {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub products: HasMany<Product>,
}

#[model]
pub struct Condition {
    pub id: i64,
    pub name: String,
    pub slug: String,
    #[default]
    pub sort_order: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub products: HasMany<Product>,
}

#[model]
pub struct Product {
    pub id: i64,
    pub sku: String,
    pub slug: String,
    pub name: String,
    pub short_description: Option<String>,
    pub description: Option<String>,
    pub category_id: i64,
    pub brand_id: i64,
    pub condition_id: i64,
    pub price_minor: Option<i64>,
    #[default]
    pub currency: String,
    #[default]
    pub price_type: String,
    #[default]
    pub stock_quantity: i64,
    #[default]
    pub stock_status: String,
    #[default]
    pub availability: String,
    #[default]
    pub featured: bool,
    #[default]
    pub specifications: db::Json<BTreeMap<String, String>>,
    pub seo_title: Option<String>,
    pub seo_description: Option<String>,
    pub canonical_url: Option<String>,
    pub og_title: Option<String>,
    pub og_description: Option<String>,
    pub og_image_media_id: Option<i64>,
    #[default]
    pub status: String,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub category: BelongsTo<Category>,
    #[belongs_to]
    pub brand: BelongsTo<Brand>,
    #[belongs_to]
    pub condition: BelongsTo<Condition>,
    #[belongs_to(foreign_key = "og_image_media_id")]
    pub og_image: BelongsTo<Option<MediaAsset>>,
    #[has_many]
    pub images: HasMany<ProductImage>,
}

#[model]
pub struct ProductImage {
    pub id: i64,
    pub product_id: i64,
    pub media_asset_id: i64,
    #[default]
    pub position: i64,
    #[default]
    pub is_primary: bool,
    pub alt_text: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub product: BelongsTo<Product>,
    #[belongs_to]
    pub media_asset: BelongsTo<MediaAsset>,
}

#[model]
pub struct Page {
    pub id: i64,
    pub title: String,
    pub slug: String,
    pub body: Option<String>,
    #[default]
    pub status: String,
    pub seo_title: Option<String>,
    pub seo_description: Option<String>,
    #[default]
    pub template_id: String,
    #[default]
    pub schema_version: i64,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct WebsiteSetting {
    pub id: i64,
    pub setting_key: String,
    #[default]
    pub setting_value: db::Json<BTreeMap<String, String>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct ContentVersion {
    pub id: i64,
    pub content_type: String,
    pub content_id: String,
    #[default]
    pub version: i64,
    pub payload: Option<String>,
    pub created_at: Timestamp,
}

/// An administrator account. Password and remember-token fields are never serialized.
#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[default]
    pub is_admin: bool,
    #[default]
    pub role: String,
    #[default]
    pub account_status: String,
    pub last_login_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
