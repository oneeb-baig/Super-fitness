use std::collections::BTreeMap;

use laravel::broadcast::__serde_json::Value;
use laravel::db::{self, col};
use laravel::time::Timestamp;

use crate::cms::{self, registry};

#[derive(db::FromRow)]
struct IdRow {
    id: i64,
}

#[derive(db::FromRow)]
struct GlobalDocumentRow {
    id: i64,
    document: String,
}

struct MockProduct {
    slug: &'static str,
    name: &'static str,
    brand: &'static str,
    category: &'static str,
    condition: &'static str,
    price: i64,
    image: &'static str,
    alt: &'static str,
    featured: bool,
    created_at: &'static str,
    stock_status: &'static str,
}

const PRODUCTS: &[MockProduct] = &[
    MockProduct {
        slug: "life-fitness-signature-circuit",
        name: "12 Piece Life Fitness Signature Circuit",
        brand: "life-fitness",
        category: "gym-packages",
        condition: "new",
        price: 24999,
        image: "/images/products/signature-circuit.webp",
        alt: "Life Fitness signature circuit gym equipment",
        featured: true,
        created_at: "2026-12-20T10:00:00.000Z",
        stock_status: "in_stock",
    },
    MockProduct {
        slug: "technogym-black-circuit-kiosk",
        name: "10 Piece Black Technogym Circuit with Kiosk",
        brand: "technogym",
        category: "gym-packages",
        condition: "used",
        price: 18999,
        image: "/images/products/technogym-circuit.webp",
        alt: "Used Technogym circuit with kiosk",
        featured: true,
        created_at: "2026-12-19T10:00:00.000Z",
        stock_status: "in_stock",
    },
    MockProduct {
        slug: "life-fitness-insignia-leg-press",
        name: "Insignia Leg Press",
        brand: "life-fitness",
        category: "strength",
        condition: "new",
        price: 7499,
        image: "/images/products/insignia-leg-press.webp",
        alt: "Life Fitness Insignia leg press",
        featured: true,
        created_at: "2026-12-18T10:00:00.000Z",
        stock_status: "in_stock",
    },
    MockProduct {
        slug: "freemotion-i109b-incline-trainer",
        name: "i10.9B Incline Trainer",
        brand: "freemotion",
        category: "cardio",
        condition: "new",
        price: 7499,
        image: "/images/products/i109b-incline-trainer.webp",
        alt: "Freemotion i10.9B incline trainer",
        featured: true,
        created_at: "2026-12-17T10:00:00.000Z",
        stock_status: "low_stock",
    },
    MockProduct {
        slug: "cybex-bravo-functional-trainer",
        name: "Bravo Functional Trainer",
        brand: "cybex",
        category: "strength",
        condition: "used",
        price: 6999,
        image: "/images/products/bravo-functional-trainer.webp",
        alt: "Used Cybex Bravo functional trainer",
        featured: true,
        created_at: "2026-12-16T10:00:00.000Z",
        stock_status: "in_stock",
    },
    MockProduct {
        slug: "hammer-strength-super-squat-press",
        name: "Super Squat Press",
        brand: "hammer-strength",
        category: "strength",
        condition: "demo",
        price: 6739,
        image: "/images/products/super-squat-press.webp",
        alt: "Demo Hammer Strength Super Squat Press",
        featured: true,
        created_at: "2026-12-15T10:00:00.000Z",
        stock_status: "in_stock",
    },
    MockProduct {
        slug: "life-fitness-insignia-assisted-dip",
        name: "Insignia Assisted Dip",
        brand: "life-fitness",
        category: "strength",
        condition: "used",
        price: 5999,
        image: "/images/products/insignia-assisted-dip.webp",
        alt: "Used Life Fitness Insignia assisted dip station",
        featured: false,
        created_at: "2026-12-14T10:00:00.000Z",
        stock_status: "in_stock",
    },
    MockProduct {
        slug: "stairmaster-4g",
        name: "StairMaster 4G",
        brand: "stairmaster",
        category: "cardio",
        condition: "new",
        price: 5599,
        image: "/images/products/stairmaster-4g.webp",
        alt: "StairMaster 4G stair climber",
        featured: false,
        created_at: "2026-12-13T10:00:00.000Z",
        stock_status: "in_stock",
    },
    MockProduct {
        slug: "rubber-dumbbells-5-to-100-lb",
        name: "Rubber Dumbbells 5 to 100 lb",
        brand: "weights",
        category: "weights",
        condition: "new",
        price: 3999,
        image: "/images/products/rubber-dumbbells.webp",
        alt: "Rubber dumbbells from 5 to 100 pounds",
        featured: false,
        created_at: "2026-12-12T10:00:00.000Z",
        stock_status: "in_stock",
    },
    MockProduct {
        slug: "power-rack",
        name: "Power Rack",
        brand: "racks",
        category: "racks",
        condition: "used",
        price: 399,
        image: "/images/products/power-rack.webp",
        alt: "Used power rack",
        featured: false,
        created_at: "2026-12-11T10:00:00.000Z",
        stock_status: "in_stock",
    },
    MockProduct {
        slug: "nautilus-insignia-lying-leg-curl",
        name: "Brand New Life Fitness Insignia Lying Leg Curl",
        brand: "nautilus",
        category: "strength",
        condition: "new",
        price: 5999,
        image: "/images/products/insignia-lying-leg-curl.webp",
        alt: "Life Fitness Insignia lying leg curl",
        featured: false,
        created_at: "2026-12-10T10:00:00.000Z",
        stock_status: "in_stock",
    },
];

const BRANDS: &[(&str, &str)] = &[
    ("Life Fitness", "life-fitness"),
    ("Technogym", "technogym"),
    ("Freemotion", "freemotion"),
    ("Cybex", "cybex"),
    ("Hammer Strength", "hammer-strength"),
    ("StairMaster", "stairmaster"),
    ("Nautilus", "nautilus"),
    ("Weights", "weights"),
    ("Racks", "racks"),
];

const CATEGORIES: &[(&str, &str, Option<&str>, &str)] = &[
    (
        "Strength Equipment",
        "strength",
        None,
        "/images/categories/strength.webp",
    ),
    ("Cardio", "cardio", None, "/images/categories/cardio.webp"),
    (
        "Gym Packages",
        "gym-packages",
        Some("Circuits"),
        "/images/categories/gym-packages.webp",
    ),
    (
        "Weights",
        "weights",
        Some("Dumbbells"),
        "/images/categories/weights.webp",
    ),
    (
        "Miscellaneous",
        "rare",
        Some("Rare"),
        "/images/categories/rare.webp",
    ),
    (
        "As-Is Equipment",
        "as-is",
        Some("Clearance"),
        "/images/categories/as-is.webp",
    ),
    (
        "Racks and Benches",
        "racks",
        None,
        "/images/categories/racks.webp",
    ),
    (
        "Flooring",
        "flooring",
        None,
        "/images/categories/flooring.webp",
    ),
];

/// Existing homepage cards are retained as blog placeholders. Their bodies are
/// intentionally empty so the public detail links remain disabled.
const BLOGS: &[(&str, &str, &str, &str)] = &[
    (
        "fit-club-vegas-henderson",
        "Inside Fit Club Vegas-Henderson: Ryan Diaz’s 10,000 sq. ft. retro powerhouse",
        "/images/photos/fit-club-vegas.webp",
        "Inside Fit Club Vegas-Henderson retro powerhouse",
    ),
    (
        "alphaland-gym-upgrade",
        "Behind the scenes: Christian Guzman upgrades Alphaland",
        "/images/photos/alphaland.webp",
        "Christian Guzman upgrades Alphaland gym equipment",
    ),
    (
        "muscle-beach-miami",
        "Touring Muscle Beach Miami",
        "/images/photos/muscle-beach.webp",
        "Touring Muscle Beach Miami gym equipment event",
    ),
];

/// Runs the initial import transactionally. Later runs only register newly added
/// templates; existing pages, sections, and administrator edits are left untouched.
pub async fn run() -> laravel::Result<()> {
    if setting_exists("cms_seed_version").await? {
        ensure_new_templates().await?;
        ensure_blogs().await?;
        ensure_blog_navigation().await?;
        return crate::rbac::seed_defaults().await;
    }

    db::transaction(async |_tx| {
        seed_catalog().await?;
        seed_content().await?;
        ensure_blogs().await?;
        ensure_blog_navigation().await?;
        let mut marker = BTreeMap::new();
        marker.insert("version".to_owned(), "1".to_owned());
        db::table("website_settings")
            .insert(db::values! {
                setting_key: "cms_seed_version",
                setting_value: db::Json(marker),
                created_at: laravel::now(),
                updated_at: laravel::now(),
            })
            .await?;
        Ok(())
    })
    .await?;
    crate::rbac::seed_defaults().await
}

pub async fn seed_catalog() -> laravel::Result<()> {
    for (name, slug) in BRANDS {
        ensure_brand(name, slug).await?;
    }
    for (name, slug, _sort_order) in [
        ("New", "new", 1),
        ("Demo", "demo", 2),
        ("Used", "used", 3),
        ("As-is", "as-is", 4),
    ] {
        ensure_condition(name, slug, _sort_order).await?;
    }
    for (name, slug, subtitle, image) in CATEGORIES {
        ensure_category(name, slug, *subtitle, image).await?;
    }
    for product in PRODUCTS {
        ensure_product(product).await?;
    }
    Ok(())
}

pub async fn seed_content() -> laravel::Result<()> {
    for template in registry::templates() {
        ensure_template(&template).await?;
        ensure_page(&template).await?;
    }
    ensure_global("header", header_document()).await?;
    ensure_global("footer", footer_document()).await?;
    Ok(())
}

async fn ensure_new_templates() -> laravel::Result<()> {
    for template in registry::templates() {
        if id_by("page_templates", "template_id", &template.template_id)
            .await?
            .is_none()
        {
            ensure_template(&template).await?;
            ensure_page(&template).await?;
        }
    }
    Ok(())
}

async fn setting_exists(key: &str) -> laravel::Result<bool> {
    Ok(db::table("website_settings")
        .filter(col("setting_key").eq(key))
        .count()
        .await?
        > 0)
}

async fn id_by(table: &str, column: &str, value: &str) -> laravel::Result<Option<i64>> {
    let row: Option<IdRow> = db::table(table)
        .filter(col(column).eq(value))
        .select(["id"])
        .first()
        .await?;
    Ok(row.map(|row| row.id))
}

async fn ensure_brand(name: &str, slug: &str) -> laravel::Result<()> {
    if id_by("brands", "slug", slug).await?.is_none() {
        db::table("brands")
            .insert(db::values! {
                name: name,
                slug: slug,
                created_at: laravel::now(),
                updated_at: laravel::now(),
            })
            .await?;
    }
    Ok(())
}

async fn ensure_condition(name: &str, slug: &str, sort_order: i64) -> laravel::Result<()> {
    if id_by("conditions", "slug", slug).await?.is_none() {
        db::table("conditions")
            .insert(db::values! {
                name: name,
                slug: slug,
                sort_order: sort_order,
                created_at: laravel::now(),
                updated_at: laravel::now(),
            })
            .await?;
    }
    Ok(())
}

async fn ensure_media(path: &str, public_url: &str) -> laravel::Result<i64> {
    if let Some(id) = id_by("media_assets", "path", path).await? {
        return Ok(id);
    }
    db::table("media_assets")
        .insert_get_id(
            db::values! {
                disk: "public",
                path: path,
                visibility: "public",
                mime_type: "image/webp",
                public_url: Some(public_url.to_owned()),
                size_bytes: 1,
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await
}

pub async fn ensure_blogs() -> laravel::Result<()> {
    if setting_exists("blog_seed_version").await? {
        return Ok(());
    }
    for (slug, title, image, alt) in BLOGS {
        if id_by("blogs", "slug", slug).await?.is_some() {
            continue;
        }
        let media_id = ensure_media(image, image).await?;
        let now = laravel::now().timestamp();
        db::table("blogs")
            .insert(db::values! {
                title: (*title).to_owned(),
                slug: (*slug).to_owned(),
                eyebrow: Some("Gym tour".to_owned()),
                excerpt: Option::<String>::None,
                body: Option::<String>::None,
                image_media_id: Some(media_id),
                image_alt: Some((*alt).to_owned()),
                status: "published",
                published_at: Some(now),
                created_at: now,
                updated_at: now,
            })
            .await?;
    }
    mark_seed("blog_seed_version").await?;
    Ok(())
}

async fn ensure_category(
    name: &str,
    slug: &str,
    subtitle: Option<&str>,
    image: &str,
) -> laravel::Result<()> {
    if id_by("categories", "slug", slug).await?.is_some() {
        return Ok(());
    }
    let media_id = ensure_media(image, image).await?;
    db::table("categories")
        .insert(db::values! {
            name: name,
            slug: slug,
            subtitle: subtitle.map(str::to_owned),
            image_media_id: media_id,
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
        .await?;
    Ok(())
}

async fn ensure_product(product: &MockProduct) -> laravel::Result<()> {
    if id_by("products", "slug", product.slug).await?.is_some() {
        return Ok(());
    }
    let category_id = required_id("categories", "slug", product.category).await?;
    let brand_id = required_id("brands", "slug", product.brand).await?;
    let condition_id = required_id("conditions", "slug", product.condition).await?;
    let media_id = ensure_media(product.image, product.image).await?;
    let sku = format!(
        "MOCK-{}",
        product.slug.to_ascii_uppercase().replace('-', "_")
    );
    let created_at = timestamp(product.created_at)?;
    let stock_quantity = if product.stock_status == "out_of_stock" {
        0
    } else {
        1
    };

    let product_id = db::table("products")
        .insert_get_id(
            db::values! {
                sku: sku,
                slug: product.slug,
                name: product.name,
                short_description: Some(product.name.to_owned()),
                description: Option::<String>::None,
                category_id: category_id,
                brand_id: brand_id,
                condition_id: condition_id,
                price_minor: Some(product.price * 100),
                currency: "USD",
                price_type: "fixed",
                stock_quantity: stock_quantity,
                stock_status: product.stock_status,
                availability: "available",
                featured: product.featured,
                specifications: db::Json(BTreeMap::<String, String>::new()),
                seo_title: Some(product.name.to_owned()),
                seo_description: Option::<String>::None,
                canonical_url: Option::<String>::None,
                og_title: Some(product.name.to_owned()),
                og_description: Option::<String>::None,
                og_image_media_id: Some(media_id),
                status: "published",
                published_at: Some(created_at),
                created_at: created_at,
                updated_at: created_at,
            },
            "id",
        )
        .await?;

    db::table("product_images")
        .insert(db::values! {
            product_id: product_id,
            media_asset_id: media_id,
            position: 0,
            is_primary: true,
            alt_text: Some(product.alt.to_owned()),
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
        .await?;
    Ok(())
}

async fn required_id(table: &str, column: &str, value: &str) -> laravel::Result<i64> {
    id_by(table, column, value)
        .await?
        .ok_or_else(|| laravel::abort_with(500, format!("Missing seeded {table} record: {value}")))
}

fn timestamp(value: &str) -> laravel::Result<Timestamp> {
    value
        .parse::<Timestamp>()
        .map_err(|_| laravel::abort_with(500, format!("Invalid seed timestamp: {value}")))
}

async fn ensure_template(template: &registry::TemplateDefinition) -> laravel::Result<()> {
    if id_by("page_templates", "template_id", &template.template_id)
        .await?
        .is_some()
    {
        return Ok(());
    }
    let supported = laravel::broadcast::__serde_json::Value::Array(
        template
            .sections
            .iter()
            .map(|section| cms::string(&section.section_type))
            .collect(),
    );
    db::table("page_templates")
        .insert(db::values! {
            template_id: template.template_id.clone(),
            name: template.name.clone(),
            slug: template.slug.clone(),
            supported_section_types: cms::json_string(&supported)?,
            content_schema: cms::json_string(&registry::template_schema(template))?,
            schema_version: template.schema_version,
            status: "active",
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
        .await?;
    Ok(())
}

async fn ensure_page(template: &registry::TemplateDefinition) -> laravel::Result<()> {
    let slug = match template.template_id.as_str() {
        "home" => "home",
        "product_detail" => "product-details",
        _ => template.slug.trim_start_matches('/'),
    };
    if id_by("pages", "slug", slug).await?.is_some() {
        return Ok(());
    }
    let page_id = db::table("pages")
        .insert_get_id(
            db::values! {
                title: template.name.clone(),
                slug: slug,
                body: Option::<String>::None,
                status: "published",
                seo_title: Some(template.name.clone()),
                seo_description: Option::<String>::None,
                template_id: template.template_id.clone(),
                schema_version: template.schema_version,
                published_at: Some(laravel::now()),
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await?;

    for (key, section_type, position, enabled, content) in
        registry::initial_sections(&template.template_id)
    {
        db::table("page_sections")
            .insert(db::values! {
                page_id: page_id,
                section_key: key,
                section_type: section_type,
                position: position,
                enabled: enabled,
                content: cms::json_string(&content)?,
                created_at: laravel::now(),
                updated_at: laravel::now(),
            })
            .await?;
    }
    Ok(())
}

async fn ensure_global(
    key: &str,
    document: laravel::broadcast::__serde_json::Value,
) -> laravel::Result<()> {
    if id_by("global_content", "content_key", key).await?.is_some() {
        return Ok(());
    }
    db::table("global_content")
        .insert(db::values! {
            content_key: key,
            document: cms::json_string(&document)?,
            status: "published",
            schema_version: 1,
            published_at: Some(laravel::now()),
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
        .await?;
    Ok(())
}

async fn ensure_blog_navigation() -> laravel::Result<()> {
    if setting_exists("blog_navigation_seed_version").await? {
        return Ok(());
    }
    let row: Option<GlobalDocumentRow> = db::table("global_content")
        .filter(col("content_key").eq("header"))
        .select(["id", "document"])
        .first()
        .await?;
    let Some(row) = row else {
        return Ok(());
    };
    let mut document = cms::parse_json(&row.document)?;
    let Some(navigation) = document.get_mut("navigation").and_then(Value::as_array_mut) else {
        return Ok(());
    };
    let has_blog_link = navigation.iter().any(|item| {
        item.get("label")
            .and_then(Value::as_str)
            .is_some_and(|label| label.eq_ignore_ascii_case("blogs"))
            || item.get("url").and_then(Value::as_str) == Some("/blogs")
    });
    if has_blog_link {
        return mark_seed("blog_navigation_seed_version").await;
    }

    navigation.push(nav("BLOGS", "/blogs", true));
    let encoded = cms::json_string(&document)?;
    db::table("global_content")
        .filter(col("id").eq(row.id))
        .update(db::values! {
            document: encoded,
            updated_at: laravel::now(),
        })
        .await?;
    mark_seed("blog_navigation_seed_version").await?;
    Ok(())
}

async fn mark_seed(key: &str) -> laravel::Result<()> {
    db::table("website_settings")
        .insert(db::values! {
            setting_key: key.to_owned(),
            setting_value: db::Json(BTreeMap::from([(
                "version".to_owned(),
                "1".to_owned(),
            )])),
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
        .await?;
    Ok(())
}

fn header_document() -> laravel::broadcast::__serde_json::Value {
    use laravel::broadcast::__serde_json::Value;
    cms::object(vec![
        ("logo_src", cms::string("/images/logo-full.webp")),
        (
            "logo_alt",
            cms::string("Super Fitness New and Used Gym Equipment"),
        ),
        ("logo_href", cms::string("/")),
        ("logo_visible", Value::from(true)),
        ("search_visible", Value::from(true)),
        ("search_placeholder", cms::string("Search Products Here..")),
        ("search_url", cms::string("/inventory")),
        ("search_param", cms::string("q")),
        ("cta_label", cms::string("SUBSCRIBE")),
        ("cta_url", cms::string("")),
        ("cta_visible", Value::from(true)),
        ("social_visible", Value::from(true)),
        (
            "navigation",
            Value::Array(vec![
                nav("HOME", "/", true),
                nav("BLOGS", "/blogs", true),
                nav("ABOUT", "", true),
                nav("SELL EQUIPMENT", "/#sell", true),
                nav("SHIPPING QUOTE", "/#delivery", true),
                nav("VIEW INVOICE", "", true),
                nav("SHOP MERCH", "/inventory?category=weights", true),
                nav("SHOP EQUIPMENT", "/inventory", true),
            ]),
        ),
        ("navigation_dropdowns", Value::Array(Vec::new())),
        ("social_links", Value::Array(Vec::new())),
    ])
}

fn nav(label: &str, url: &str, visible: bool) -> laravel::broadcast::__serde_json::Value {
    cms::object(vec![
        ("label", cms::string(label)),
        ("url", cms::string(url)),
        (
            "visible",
            laravel::broadcast::__serde_json::Value::from(visible),
        ),
    ])
}

fn footer_document() -> laravel::broadcast::__serde_json::Value {
    use laravel::broadcast::__serde_json::Value;
    cms::object(vec![
        ("logo_src", cms::string("/images/logo-full.webp")),
        (
            "logo_alt",
            cms::string("Super Fitness New and Used Gym Equipment"),
        ),
        ("logo_href", cms::string("/")),
        (
            "description",
            cms::string(
                "New, demo, used, and clearance commercial gym equipment in Burlington, North Carolina.",
            ),
        ),
        ("contact_phone", cms::string("+13362138397")),
        (
            "contact_address",
            cms::string("908 Sandy Cross Rd, Burlington, NC 27217"),
        ),
        (
            "contact_hours",
            cms::string("Mon-Fri 9am-5pm\nSat by appointment\nSun closed"),
        ),
        ("copyright", cms::string("Super Fitness")),
        ("privacy_policy_url", cms::string("")),
        ("terms_url", cms::string("")),
        ("show_contact", Value::from(true)),
        ("show_navigation", Value::from(true)),
        ("show_social", Value::from(true)),
        (
            "navigation_links",
            Value::Array(vec![
                cms::object(vec![
                    ("column", cms::string("Shop")),
                    ("label", cms::string("Shop Equipment")),
                    ("url", cms::string("/inventory")),
                ]),
                cms::object(vec![
                    ("column", cms::string("Shop")),
                    ("label", cms::string("Sell Equipment")),
                    ("url", cms::string("/#sell")),
                ]),
                cms::object(vec![
                    ("column", cms::string("Sales")),
                    ("label", cms::string("Bryce · 336-213-8397")),
                    ("url", cms::string("tel:+13362138397")),
                ]),
                cms::object(vec![
                    ("column", cms::string("Sales")),
                    ("label", cms::string("Steven · 336-516-9650")),
                    ("url", cms::string("tel:+13365169650")),
                ]),
            ]),
        ),
        ("social_links", Value::Array(Vec::new())),
        ("legal_links", Value::Array(Vec::new())),
    ])
}
