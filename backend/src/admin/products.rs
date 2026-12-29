use std::collections::BTreeMap;

use laravel::auth::Auth;
use laravel::db::{self, col};
use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::view::View;

use crate::admin::media;
use crate::models::{Brand, Category, Condition, MediaAsset, Product, ProductImage, User};
use crate::rbac;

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
    #[serde(default)]
    seo_submitted: bool,
    #[serde(default)]
    og_image_submitted: bool,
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

pub async fn create(auth: Auth<User>) -> laravel::Result<View> {
    let actor = auth.user().await?.or_abort(401)?;
    product_form(None, &actor).await
}

pub async fn store(
    auth: Auth<User>,
    Valid(form): Valid<ProductInput>,
) -> laravel::Result<Redirect> {
    let actor = auth.user().await?.or_abort(401)?;
    if form.status == "published" {
        rbac::authorize(&actor, "products.publish").await?;
    }
    ensure_seo_access(&actor, None, &form).await?;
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
    let can_edit_seo = rbac::has_permission(&actor, "seo.edit").await?;
    let seo_title = if can_edit_seo {
        form.seo_title.clone()
    } else {
        None
    };
    let seo_description = if can_edit_seo {
        form.seo_description.clone()
    } else {
        None
    };
    let canonical_url = if can_edit_seo {
        form.canonical_url.clone()
    } else {
        None
    };
    let og_title = if can_edit_seo {
        form.og_title.clone()
    } else {
        None
    };
    let og_description = if can_edit_seo {
        form.og_description.clone()
    } else {
        None
    };
    let og_image_media_id = if form.og_image_submitted {
        form.og_image_media_id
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
                seo_title: seo_title,
                seo_description: seo_description,
                canonical_url: canonical_url,
                og_title: og_title,
                og_description: og_description,
                og_image_media_id: og_image_media_id,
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

pub async fn edit(Params(id): Params<i64>, auth: Auth<User>) -> laravel::Result<View> {
    let actor = auth.user().await?.or_abort(401)?;
    let product = Product::find_or_fail(id).await?;
    product_form(Some(product), &actor).await
}

pub async fn update(
    Params(id): Params<i64>,
    auth: Auth<User>,
    Valid(form): Valid<ProductInput>,
) -> laravel::Result<Redirect> {
    let actor = auth.user().await?.or_abort(401)?;
    let existing = Product::find_or_fail(id).await?;
    ensure_publication_transition(&actor, Some(&existing.status), &form.status).await?;
    ensure_seo_access(&actor, Some(&existing), &form).await?;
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
    let can_edit_seo = rbac::has_permission(&actor, "seo.edit").await?;
    let seo_title = if can_edit_seo && form.seo_submitted {
        form.seo_title.clone()
    } else {
        existing.seo_title.clone()
    };
    let seo_description = if can_edit_seo && form.seo_submitted {
        form.seo_description.clone()
    } else {
        existing.seo_description.clone()
    };
    let canonical_url = if can_edit_seo && form.seo_submitted {
        form.canonical_url.clone()
    } else {
        existing.canonical_url.clone()
    };
    let og_title = if can_edit_seo && form.seo_submitted {
        form.og_title.clone()
    } else {
        existing.og_title.clone()
    };
    let og_description = if can_edit_seo && form.seo_submitted {
        form.og_description.clone()
    } else {
        existing.og_description.clone()
    };
    let og_image_media_id = if form.og_image_submitted {
        form.og_image_media_id
    } else {
        existing.og_image_media_id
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
            seo_title: seo_title,
            seo_description: seo_description,
            canonical_url: canonical_url,
            og_title: og_title,
            og_description: og_description,
            og_image_media_id: og_image_media_id,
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
    auth: Auth<User>,
    Valid(form): Valid<ProductImageInput>,
) -> laravel::Result<Redirect> {
    let actor = auth.user().await?.or_abort(401)?;
    rbac::authorize(&actor, "media.view").await?;
    rbac::authorize(&actor, "media.edit").await?;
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
    auth: Auth<User>,
    Valid(form): Valid<UploadProductImageInput>,
) -> laravel::Result<Redirect> {
    let actor = auth.user().await?.or_abort(401)?;
    rbac::authorize(&actor, "media.upload").await?;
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
    auth: Auth<User>,
    Valid(form): Valid<ProductImageInput>,
) -> laravel::Result<Redirect> {
    let actor = auth.user().await?.or_abort(401)?;
    rbac::authorize(&actor, "media.view").await?;
    rbac::authorize(&actor, "media.edit").await?;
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

pub async fn delete_image(
    Params(image_id): Params<i64>,
    auth: Auth<User>,
) -> laravel::Result<Redirect> {
    let actor = auth.user().await?.or_abort(401)?;
    rbac::authorize(&actor, "media.delete").await?;
    let image = ProductImage::find_or_fail(image_id).await?;
    let product_id = image.product_id;
    image.delete().await?;

    Ok(Redirect::to(format!("/admin/products/{product_id}/edit"))
        .with("status", "Product image removed."))
}

async fn product_form(product: Option<Product>, actor: &User) -> laravel::Result<View> {
    let can_categories = rbac::has_permission(actor, "categories.view").await?;
    let can_brands = rbac::has_permission(actor, "brands.view").await?;
    let can_conditions = rbac::has_permission(actor, "conditions.view").await?;
    let can_media_view = rbac::has_permission(actor, "media.view").await?;
    let categories = if can_categories {
        Category::query()
            .order_by(Category::name.asc())
            .get()
            .await?
    } else {
        Vec::new()
    };
    let brands = if can_brands {
        Brand::query().order_by(Brand::name.asc()).get().await?
    } else {
        Vec::new()
    };
    let conditions = if can_conditions {
        Condition::query()
            .order_by(Condition::sort_order.asc())
            .order_by(Condition::name.asc())
            .get()
            .await?
    } else {
        Vec::new()
    };
    let media_assets = if can_media_view {
        MediaAsset::query()
            .order_by(MediaAsset::created_at.desc())
            .get()
            .await?
    } else {
        Vec::new()
    };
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
            can_publish => rbac::has_permission(actor, "products.publish").await?,
            can_view_seo => rbac::has_permission(actor, "seo.view").await?,
            can_edit_seo => rbac::has_permission(actor, "seo.edit").await?,
            can_media_view,
            can_media_edit => rbac::has_permission(actor, "media.edit").await?,
            can_media_upload => rbac::has_permission(actor, "media.upload").await?,
            can_media_delete => rbac::has_permission(actor, "media.delete").await?,
        },
    ))
}

async fn ensure_publication_transition(
    actor: &User,
    old_status: Option<&str>,
    new_status: &str,
) -> laravel::Result<()> {
    if old_status == Some(new_status) {
        return Ok(());
    }
    if new_status == "published" || new_status == "unpublished" || old_status == Some("published") {
        rbac::authorize(actor, "products.publish").await?;
    }
    Ok(())
}

async fn ensure_seo_access(
    actor: &User,
    existing: Option<&Product>,
    form: &ProductInput,
) -> laravel::Result<()> {
    let can_edit_seo = rbac::has_permission(actor, "seo.edit").await?;
    let seo_changed = match existing {
        Some(product) => {
            if can_edit_seo && !form.seo_submitted {
                false
            } else {
                let title_changed = form.seo_title.as_deref() != product.seo_title.as_deref();
                let description_changed =
                    form.seo_description.as_deref() != product.seo_description.as_deref();
                let canonical_changed =
                    form.canonical_url.as_deref() != product.canonical_url.as_deref();
                let og_title_changed = form.og_title.as_deref() != product.og_title.as_deref();
                let og_description_changed =
                    form.og_description.as_deref() != product.og_description.as_deref();
                if can_edit_seo {
                    title_changed
                        || description_changed
                        || canonical_changed
                        || og_title_changed
                        || og_description_changed
                } else {
                    (form.seo_title.is_some() && title_changed)
                        || (form.seo_description.is_some() && description_changed)
                        || (form.canonical_url.is_some() && canonical_changed)
                        || (form.og_title.is_some() && og_title_changed)
                        || (form.og_description.is_some() && og_description_changed)
                }
            }
        }
        None => [
            form.seo_title.as_deref(),
            form.seo_description.as_deref(),
            form.canonical_url.as_deref(),
            form.og_title.as_deref(),
            form.og_description.as_deref(),
        ]
        .into_iter()
        .flatten()
        .any(|value| !value.trim().is_empty()),
    };
    if seo_changed {
        rbac::authorize(actor, "seo.edit").await?;
    }

    let can_edit_media = rbac::has_permission(actor, "media.edit").await?;
    let image_changed = match existing {
        Some(product) => {
            form.og_image_submitted && form.og_image_media_id != product.og_image_media_id
        }
        None => form.og_image_submitted && form.og_image_media_id.is_some(),
    };
    if image_changed || (!can_edit_media && form.og_image_media_id.is_some()) {
        rbac::authorize(actor, "media.view").await?;
        rbac::authorize(actor, "media.edit").await?;
    }
    Ok(())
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
