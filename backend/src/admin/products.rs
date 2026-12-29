use std::collections::BTreeMap;

use laravel::db::{self, col};
use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::view::View;

use crate::admin::media;
use crate::models::{Brand, Category, Condition, MediaAsset, Product, ProductImage};

#[laravel::input]
#[validate(authenticated)]
pub struct ProductInput {
    #[validate(required, max_length(100))]
    sku: String,
    #[validate(max_length(255))]
    slug: Option<String>,
    #[validate(required, max_length(255))]
    name: String,
    #[validate(max_length(2000))]
    short_description: Option<String>,
    #[validate(max_length(20000))]
    description: Option<String>,
    #[validate(required, min_value(1), exists(Category::id))]
    category_id: i64,
    #[validate(required, min_value(1), exists(Brand::id))]
    brand_id: i64,
    #[validate(required, min_value(1), exists(Condition::id))]
    condition_id: i64,
    #[validate(required, one_of(["fixed", "call_for_price"]))]
    price_type: String,
    #[validate(max_length(32))]
    price: Option<String>,
    #[transform(uppercase)]
    #[validate(required, min_length(3), max_length(3), alpha, ascii)]
    currency: String,
    #[serde(default)]
    #[validate(min_value(0))]
    stock_quantity: i64,
    #[validate(required, one_of(["in_stock", "low_stock", "out_of_stock"]))]
    stock_status: String,
    #[validate(required, one_of(["available", "unavailable"]))]
    availability: String,
    #[serde(default)]
    featured: bool,
    #[validate(max_length(10000))]
    specifications: Option<String>,
    #[validate(max_length(255))]
    seo_title: Option<String>,
    #[validate(max_length(1000))]
    seo_description: Option<String>,
    #[validate(max_length(2000), url("http", "https"))]
    canonical_url: Option<String>,
    #[validate(max_length(255))]
    og_title: Option<String>,
    #[validate(max_length(1000))]
    og_description: Option<String>,
    #[validate(exists(MediaAsset::id))]
    og_image_media_id: Option<i64>,
    #[validate(required, one_of(["draft", "published", "unpublished"]))]
    status: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ProductImageInput {
    #[validate(required, min_value(1), exists(MediaAsset::id))]
    media_asset_id: i64,
    #[validate(min_value(0))]
    position: Option<i64>,
    #[serde(default)]
    is_primary: bool,
    #[validate(max_length(255))]
    alt_text: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UploadProductImageInput {
    #[validate(required, image, max_kilobytes(5120))]
    file: UploadedFile,
    #[validate(required, one_of(["public", "private"]))]
    visibility: String,
    #[validate(min_value(0))]
    position: Option<i64>,
    #[serde(default)]
    is_primary: bool,
    #[validate(max_length(255))]
    alt_text: Option<String>,
}

pub async fn index() -> laravel::Result<View> {
    let products = Product::query()
        .with((Product::category, Product::brand, Product::condition))
        .order_by(Product::created_at.desc())
        .order_by(Product::id.desc())
        .get()
        .await?;

    Ok(view(
        "admin.products.index",
        data! { page => "products", products },
    ))
}

pub async fn create() -> laravel::Result<View> {
    product_form(None).await
}

pub async fn store(Valid(form): Valid<ProductInput>) -> laravel::Result<Redirect> {
    let slug = resolve_slug(form.slug.as_deref(), &form.name);
    if slug.is_empty() {
        invalid!(slug => "Enter a name or slug that contains letters or numbers.");
    }
    ensure_unique(&form.sku, &slug, None).await?;
    let price_minor = match parse_price(form.price.as_deref(), &form.price_type) {
        Ok(value) => value,
        Err(message) => invalid!(price => message),
    };
    let specifications = match parse_specifications(form.specifications.as_deref()) {
        Ok(value) => value,
        Err(message) => invalid!(specifications => message),
    };
    let published_at = if form.status == "published" {
        Some(laravel::now().timestamp())
    } else {
        None
    };

    db::table("products")
        .insert_get_id(
            db::values! {
                sku: form.sku,
                slug: slug,
                name: form.name,
                short_description: form.short_description,
                description: form.description,
                category_id: form.category_id,
                brand_id: form.brand_id,
                condition_id: form.condition_id,
                price_minor: price_minor,
                currency: form.currency,
                price_type: form.price_type,
                stock_quantity: form.stock_quantity,
                stock_status: form.stock_status,
                availability: form.availability,
                featured: form.featured,
                specifications: db::Json(specifications),
                seo_title: form.seo_title,
                seo_description: form.seo_description,
                canonical_url: form.canonical_url,
                og_title: form.og_title,
                og_description: form.og_description,
                og_image_media_id: form.og_image_media_id,
                status: form.status,
                published_at: published_at,
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await?;

    Ok(Redirect::to("/admin/products").with("status", "Product created."))
}

pub async fn edit(Params(id): Params<i64>) -> laravel::Result<View> {
    let product = Product::find_or_fail(id).await?;
    product_form(Some(product)).await
}

pub async fn update(
    Params(id): Params<i64>,
    Valid(form): Valid<ProductInput>,
) -> laravel::Result<Redirect> {
    let existing = Product::find_or_fail(id).await?;
    let slug = resolve_slug(form.slug.as_deref(), &form.name);
    if slug.is_empty() {
        invalid!(slug => "Enter a name or slug that contains letters or numbers.");
    }
    ensure_unique(&form.sku, &slug, Some(id)).await?;
    let price_minor = match parse_price(form.price.as_deref(), &form.price_type) {
        Ok(value) => value,
        Err(message) => invalid!(price => message),
    };
    let specifications = match parse_specifications(form.specifications.as_deref()) {
        Ok(value) => value,
        Err(message) => invalid!(specifications => message),
    };
    let published_at = if form.status == "published" {
        Some(
            existing
                .published_at
                .unwrap_or_else(|| laravel::now().timestamp()),
        )
    } else {
        existing.published_at
    };

    db::table("products")
        .filter(col("id").eq(id))
        .update(db::values! {
            sku: form.sku,
            slug: slug,
            name: form.name,
            short_description: form.short_description,
            description: form.description,
            category_id: form.category_id,
            brand_id: form.brand_id,
            condition_id: form.condition_id,
            price_minor: price_minor,
            currency: form.currency,
            price_type: form.price_type,
            stock_quantity: form.stock_quantity,
            stock_status: form.stock_status,
            availability: form.availability,
            featured: form.featured,
            specifications: db::Json(specifications),
            seo_title: form.seo_title,
            seo_description: form.seo_description,
            canonical_url: form.canonical_url,
            og_title: form.og_title,
            og_description: form.og_description,
            og_image_media_id: form.og_image_media_id,
            status: form.status,
            published_at: published_at,
            updated_at: laravel::now(),
        })
        .await?;

    Ok(Redirect::to("/admin/products").with("status", "Product updated."))
}

pub async fn destroy(Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let product = Product::find_or_fail(id).await?;
    let images = ProductImage::query()
        .filter(ProductImage::product_id.eq(id))
        .count()
        .await?;

    if images > 0 {
        return Ok(Redirect::to("/admin/products")
            .with("error", "Remove this product's images before deleting it."));
    }

    product.delete().await?;
    Ok(Redirect::to("/admin/products").with("status", "Product deleted."))
}

pub async fn attach_image(
    Params(id): Params<i64>,
    Valid(form): Valid<ProductImageInput>,
) -> laravel::Result<Redirect> {
    Product::find_or_fail(id).await?;
    attach_image_record(
        id,
        form.media_asset_id,
        form.position,
        form.is_primary,
        form.alt_text,
    )
    .await?;

    Ok(
        Redirect::to(format!("/admin/products/{id}/edit"))
            .with("status", "Product image attached."),
    )
}

pub async fn upload_image(
    Params(id): Params<i64>,
    Valid(form): Valid<UploadProductImageInput>,
) -> laravel::Result<Redirect> {
    Product::find_or_fail(id).await?;
    let asset = media::store_upload(&form.file, &form.visibility).await?;

    if let Err(error) =
        attach_image_record(id, asset.id, form.position, form.is_primary, form.alt_text).await
    {
        return match media::delete_asset_and_file(asset).await {
            Ok(()) => Err(error),
            Err(cleanup_error) => Err(cleanup_error),
        };
    }

    Ok(
        Redirect::to(format!("/admin/products/{id}/edit"))
            .with("status", "Product image uploaded."),
    )
}

pub async fn update_image(
    Params(image_id): Params<i64>,
    Valid(form): Valid<ProductImageInput>,
) -> laravel::Result<Redirect> {
    let product_id = db::transaction(async |_| {
        let image = ProductImage::find_or_fail(image_id).await?;
        let product_id = image.product_id;
        ensure_position_available(product_id, form.position, Some(image_id)).await?;

        if form.is_primary {
            clear_primary_images(product_id).await?;
        }

        db::table("product_images")
            .filter(col("id").eq(image_id))
            .update(db::values! {
                media_asset_id: form.media_asset_id,
                position: form.position.unwrap_or(image.position),
                is_primary: form.is_primary,
                alt_text: form.alt_text,
                updated_at: laravel::now(),
            })
            .await?;

        Ok(product_id)
    })
    .await?;

    Ok(Redirect::to(format!("/admin/products/{product_id}/edit"))
        .with("status", "Product image updated."))
}

pub async fn delete_image(Params(image_id): Params<i64>) -> laravel::Result<Redirect> {
    let image = ProductImage::find_or_fail(image_id).await?;
    let product_id = image.product_id;
    image.delete().await?;

    Ok(Redirect::to(format!("/admin/products/{product_id}/edit"))
        .with("status", "Product image removed."))
}

async fn product_form(product: Option<Product>) -> laravel::Result<View> {
    let categories = Category::query()
        .order_by(Category::name.asc())
        .get()
        .await?;
    let brands = Brand::query().order_by(Brand::name.asc()).get().await?;
    let conditions = Condition::query()
        .order_by(Condition::sort_order.asc())
        .order_by(Condition::name.asc())
        .get()
        .await?;
    let media_assets = MediaAsset::query()
        .order_by(MediaAsset::created_at.desc())
        .get()
        .await?;
    let images = match product.as_ref() {
        Some(product) => {
            ProductImage::query()
                .filter(ProductImage::product_id.eq(product.id))
                .order_by(ProductImage::position.asc())
                .get()
                .await?
        }
        None => Vec::new(),
    };
    let price = product
        .as_ref()
        .and_then(|product| product.price_minor)
        .map(|minor| format!("{}.{:02}", minor / 100, minor % 100));
    let specifications = product
        .as_ref()
        .map(|product| {
            product
                .specifications
                .0
                .iter()
                .map(|(key, value)| format!("{key}: {value}"))
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default();

    Ok(view(
        "admin.products.form",
        data! {
            page => "products",
            product,
            categories,
            brands,
            conditions,
            media_assets,
            images,
            price,
            specifications,
        },
    ))
}

async fn ensure_unique(sku: &str, slug: &str, ignore: Option<i64>) -> laravel::Result<()> {
    let sku_matches = Product::query().filter(Product::sku.eq(sku)).get().await?;
    if sku_matches.iter().any(|product| Some(product.id) != ignore) {
        invalid!(sku => "This SKU has already been taken.");
    }

    let slug_matches = Product::query()
        .filter(Product::slug.eq(slug))
        .get()
        .await?;
    if slug_matches
        .iter()
        .any(|product| Some(product.id) != ignore)
    {
        invalid!(slug => "This slug has already been taken.");
    }

    Ok(())
}

fn resolve_slug(slug: Option<&str>, name: &str) -> String {
    let source = slug
        .filter(|value| !value.trim().is_empty())
        .unwrap_or(name);
    slugify(source)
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

fn parse_price(value: Option<&str>, price_type: &str) -> Result<Option<i64>, String> {
    let raw = value.unwrap_or_default().trim();

    if raw.is_empty() {
        return if price_type == "fixed" {
            Err("Enter a price for a fixed-price product.".to_owned())
        } else {
            Ok(None)
        };
    }

    if price_type == "call_for_price" {
        return Err("Call-for-Price products must not have a numeric price.".to_owned());
    }

    let mut parts = raw.split('.');
    let major = parts.next().unwrap_or_default();
    let minor = parts.next();
    if parts.next().is_some()
        || major.is_empty()
        || !major.chars().all(|character| character.is_ascii_digit())
        || minor.is_some_and(|part| {
            part.is_empty()
                || part.len() > 2
                || !part.chars().all(|character| character.is_ascii_digit())
        })
    {
        return Err("Enter a valid price with no more than two decimal places.".to_owned());
    }

    let major = major
        .parse::<i64>()
        .map_err(|_| "Enter a valid price.".to_owned())?;
    let minor = minor.unwrap_or("0");
    let minor = format!("{minor:0<2}")
        .parse::<i64>()
        .map_err(|_| "Enter a valid price.".to_owned())?;
    let total = major
        .checked_mul(100)
        .and_then(|amount| amount.checked_add(minor))
        .ok_or_else(|| "The price is too large.".to_owned())?;

    Ok(Some(total))
}

fn parse_specifications(value: Option<&str>) -> Result<BTreeMap<String, String>, String> {
    let mut specifications = BTreeMap::new();

    for line in value.unwrap_or_default().lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Some((key, val)) = line.split_once(':') else {
            return Err("Use one specification per line as Key: Value.".to_owned());
        };
        let key = key.trim();
        if key.is_empty() {
            return Err("Specification keys cannot be empty.".to_owned());
        }
        specifications.insert(key.to_owned(), val.trim().to_owned());
    }

    Ok(specifications)
}

async fn attach_image_record(
    product_id: i64,
    media_asset_id: i64,
    position: Option<i64>,
    is_primary: bool,
    alt_text: Option<String>,
) -> laravel::Result<()> {
    db::transaction(async |_| {
        ensure_position_available(product_id, position, None).await?;
        let position = match position {
            Some(position) => position,
            None => next_position(product_id).await?,
        };

        if is_primary {
            clear_primary_images(product_id).await?;
        }

        db::table("product_images")
            .insert(db::values! {
                product_id: product_id,
                media_asset_id: media_asset_id,
                position: position,
                is_primary: is_primary,
                alt_text: alt_text,
                created_at: laravel::now(),
                updated_at: laravel::now(),
            })
            .await?;

        Ok(())
    })
    .await
}

async fn next_position(product_id: i64) -> laravel::Result<i64> {
    let images = ProductImage::query()
        .filter(ProductImage::product_id.eq(product_id))
        .get()
        .await?;
    Ok(images
        .iter()
        .map(|image| image.position + 1)
        .max()
        .unwrap_or(0))
}

async fn ensure_position_available(
    product_id: i64,
    position: Option<i64>,
    ignore: Option<i64>,
) -> laravel::Result<()> {
    let Some(position) = position else {
        return Ok(());
    };
    let matches = ProductImage::query()
        .filter(ProductImage::product_id.eq(product_id))
        .filter(ProductImage::position.eq(position))
        .get()
        .await?;
    if matches.iter().any(|image| Some(image.id) != ignore) {
        invalid!(position => "This image position is already in use.");
    }
    Ok(())
}

async fn clear_primary_images(product_id: i64) -> laravel::Result<()> {
    db::table("product_images")
        .filter(col("product_id").eq(product_id))
        .update(db::values! { is_primary: false })
        .await?;
    Ok(())
}
