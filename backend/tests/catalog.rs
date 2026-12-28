use std::collections::BTreeMap;

use app::models::Condition;
use laravel::db::{self, values};
use laravel::testing::prelude::*;

async fn condition_id(slug: &str) -> laravel::Result<i64> {
    Ok(Condition::query()
        .filter(Condition::slug.eq(slug))
        .get()
        .await?
        .into_iter()
        .next()
        .expect("the initial condition should exist")
        .id)
}

async fn seed_catalog() -> laravel::Result<(i64, i64)> {
    let public_media_id = db::table("media_assets")
        .insert_get_id(
            values! {
                disk: "local",
                path: "products/public.webp",
                visibility: "public",
                mime_type: "image/webp",
                public_url: None::<String>,
                size_bytes: 1_000,
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await?;
    let private_media_id = db::table("media_assets")
        .insert_get_id(
            values! {
                disk: "local",
                path: "private/secret.webp",
                visibility: "private",
                mime_type: "image/webp",
                size_bytes: 2_000,
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await?;

    let strength_id = db::table("categories")
        .insert_get_id(
            values! {
                name: "Strength",
                slug: "strength",
                subtitle: Some("Strength equipment".to_owned()),
                image_media_id: Some(public_media_id),
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await?;
    let cardio_id = db::table("categories")
        .insert_get_id(
            values! {
                name: "Cardio",
                slug: "cardio",
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await?;
    let technogym_id = db::table("brands")
        .insert_get_id(
            values! {
                name: "Technogym",
                slug: "technogym",
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await?;
    let life_fitness_id = db::table("brands")
        .insert_get_id(
            values! {
                name: "Life Fitness",
                slug: "life-fitness",
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await?;
    let new_id = condition_id("new").await?;
    let used_id = condition_id("used").await?;

    let fixed_id = db::table("products")
        .insert_get_id(
            values! {
                sku: "FIXED-001",
                slug: "published-fixed",
                name: "Published Fixed",
                short_description: Some("A published product".to_owned()),
                category_id: strength_id,
                brand_id: technogym_id,
                condition_id: new_id,
                price_minor: 749_900,
                price_type: "fixed",
                stock_quantity: 4,
                stock_status: "in_stock",
                availability: "available",
                featured: true,
                specifications: db::Json(BTreeMap::from([(
                    "warranty".to_owned(),
                    "2 years".to_owned(),
                )])),
                status: "published",
                published_at: laravel::now(),
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await?;
    let call_id = db::table("products")
        .insert_get_id(
            values! {
                sku: "CALL-001",
                slug: "published-call",
                name: "Published Call",
                category_id: cardio_id,
                brand_id: life_fitness_id,
                condition_id: used_id,
                price_minor: None::<i64>,
                price_type: "call_for_price",
                stock_quantity: 1,
                stock_status: "low_stock",
                availability: "available",
                featured: false,
                status: "published",
                published_at: laravel::now(),
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await?;
    db::table("products")
        .insert_get_id(
            values! {
                sku: "FIXED-002",
                slug: "published-other",
                name: "Published Other",
                category_id: strength_id,
                brand_id: life_fitness_id,
                condition_id: new_id,
                price_minor: 100_000,
                price_type: "fixed",
                stock_quantity: 2,
                stock_status: "in_stock",
                availability: "available",
                featured: false,
                status: "published",
                published_at: laravel::now(),
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await?;
    db::table("products")
        .insert_get_id(
            values! {
                sku: "DRAFT-001",
                slug: "draft-secret",
                name: "Draft Secret",
                category_id: strength_id,
                brand_id: technogym_id,
                condition_id: new_id,
                price_minor: 100,
                price_type: "fixed",
                stock_quantity: 1,
                stock_status: "in_stock",
                availability: "available",
                featured: false,
                status: "draft",
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await?;
    db::table("products")
        .insert_get_id(
            values! {
                sku: "UNPUBLISHED-001",
                slug: "unpublished-secret",
                name: "Unpublished Secret",
                category_id: strength_id,
                brand_id: technogym_id,
                condition_id: new_id,
                price_minor: 100,
                price_type: "fixed",
                stock_quantity: 1,
                stock_status: "in_stock",
                availability: "available",
                featured: false,
                status: "unpublished",
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await?;

    db::table("product_images")
        .insert(values! {
            product_id: fixed_id,
            media_asset_id: public_media_id,
            position: 0,
            is_primary: true,
            alt_text: Some("Public product image".to_owned()),
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
        .await?;
    db::table("product_images")
        .insert(values! {
            product_id: call_id,
            media_asset_id: private_media_id,
            position: 0,
            is_primary: true,
            alt_text: Some("Private product image".to_owned()),
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
        .await?;

    db::table("pages")
        .insert(values! {
            title: "About",
            slug: "about",
            body: Some("Published about page".to_owned()),
            status: "published",
            seo_title: Some("About Super Fitness".to_owned()),
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
        .await?;
    db::table("pages")
        .insert(values! {
            title: "Secret",
            slug: "secret-page",
            body: Some("Draft page".to_owned()),
            status: "draft",
            seo_title: None::<String>,
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
        .await?;

    Ok((public_media_id, private_media_id))
}

#[laravel::test]
async fn migrations_create_the_initial_tables(_app: Application) -> laravel::Result<()> {
    assert_eq!(db::table("products").count().await?, 0);
    assert_eq!(db::table("product_images").count().await?, 0);
    assert_eq!(db::table("conditions").count().await?, 4);
    assert_eq!(db::table("pages").count().await?, 0);
    assert_eq!(db::table("website_settings").count().await?, 0);
    assert_eq!(db::table("content_versions").count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn public_api_hides_drafts_and_private_media(app: Application) -> laravel::Result<()> {
    let (public_media_id, _) = seed_catalog().await?;

    let response = app.get("/api/v1/products").await;
    response
        .assert_ok()
        .assert_json_count_at("data", 3)
        .assert_json_path("meta.total", 3)
        .assert_json_missing_path("data.0.path")
        .assert_json_missing_path("data.0.images.0.mediaId")
        .assert_json_path("data.0.images.0.url", format!("/media/{public_media_id}"))
        .assert_json_path_where("data.0.updatedAt", |value: String| !value.is_empty());
    assert!(!response.text().contains("private/secret.webp"));

    app.get("/api/v1/products/draft-secret")
        .await
        .assert_not_found();
    app.get("/api/v1/products/unpublished-secret")
        .await
        .assert_not_found();
    app.get("/api/v1/products/published-call")
        .await
        .assert_ok()
        .assert_json(json!({
            "price": null,
            "priceType": "call_for_price",
            "image": ""
        }))
        .assert_json_count_at("images", 0);

    Ok(())
}

#[laravel::test]
async fn filters_use_or_within_groups_and_and_between_groups(
    app: Application,
) -> laravel::Result<()> {
    seed_catalog().await?;

    app.get("/api/v1/products?category=strength")
        .await
        .assert_ok()
        .assert_json_count_at("data", 2);
    app.get("/api/v1/products?category=strength&category=cardio")
        .await
        .assert_ok()
        .assert_json_count_at("data", 3);
    app.get("/api/v1/products?category=strength&brand=life-fitness")
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.slug", "published-other");
    app.get("/api/v1/products?price=under_5000")
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.slug", "published-other");
    app.get("/api/v1/products?price=call_for_price")
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.slug", "published-call");
    app.get("/api/v1/products?condition=used")
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.slug", "published-call");
    app.get("/api/v1/products?availability=available")
        .await
        .assert_ok()
        .assert_json_count_at("data", 3);
    app.get("/api/v1/products?availability=unavailable")
        .await
        .assert_ok()
        .assert_json_count_at("data", 0);

    Ok(())
}

#[laravel::test]
async fn facets_are_disjunctive_and_keep_selected_zero_count_options(
    app: Application,
) -> laravel::Result<()> {
    seed_catalog().await?;

    app.get("/api/v1/products?category=strength")
        .await
        .assert_ok()
        .assert_json_fragment(json!({ "value": "strength", "count": 2, "selected": true }))
        .assert_json_fragment(json!({ "value": "cardio", "count": 1, "selected": false }))
        .assert_json_fragment(json!({ "value": "technogym", "count": 1, "selected": false }))
        .assert_json_fragment(json!({ "value": "new", "count": 2, "selected": false }))
        .assert_json_fragment(json!({ "value": "under_5000", "count": 1, "selected": false }))
        .assert_json_fragment(json!({ "value": "available", "count": 2, "selected": false }));

    app.get("/api/v1/products?category=not-a-category")
        .await
        .assert_ok()
        .assert_json_count_at("data", 0)
        .assert_json_fragment(json!({ "value": "not-a-category", "count": 0, "selected": true }));

    Ok(())
}

#[laravel::test]
async fn sorting_and_pagination_are_server_side(app: Application) -> laravel::Result<()> {
    seed_catalog().await?;

    app.get("/api/v1/products?sort=price_asc")
        .await
        .assert_ok()
        .assert_json_path("data.0.slug", "published-other")
        .assert_json_path("data.1.slug", "published-fixed")
        .assert_json_path("data.2.slug", "published-call");

    app.get("/api/v1/products?sort=price_desc")
        .await
        .assert_ok()
        .assert_json_path("data.0.slug", "published-fixed")
        .assert_json_path("data.1.slug", "published-other")
        .assert_json_path("data.2.slug", "published-call");
    app.get("/api/v1/products?sort=name_asc")
        .await
        .assert_ok()
        .assert_json_path("data.0.slug", "published-call")
        .assert_json_path("data.1.slug", "published-fixed")
        .assert_json_path("data.2.slug", "published-other");
    app.get("/api/v1/products?sort=name_desc")
        .await
        .assert_ok()
        .assert_json_path("data.0.slug", "published-other")
        .assert_json_path("data.1.slug", "published-fixed")
        .assert_json_path("data.2.slug", "published-call");
    app.get("/api/v1/products?sort=featured")
        .await
        .assert_ok()
        .assert_json_path("data.0.slug", "published-fixed");

    app.get("/api/v1/products?page=2&per_page=2")
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("meta.page", 2)
        .assert_json_path("meta.perPage", 2)
        .assert_json_path("meta.total", 3)
        .assert_json_path("meta.lastPage", 2)
        .assert_json_path("meta.hasMorePages", false);

    Ok(())
}

#[laravel::test]
async fn query_validation_and_published_pages_are_enforced(
    app: Application,
) -> laravel::Result<()> {
    seed_catalog().await?;

    app.get("/api/v1/products?sort=bogus")
        .await
        .assert_bad_request();
    app.get("/api/v1/products?page=0")
        .await
        .assert_bad_request();
    app.get("/api/v1/products?per_page=101")
        .await
        .assert_bad_request();
    app.get("/api/v1/products?condition=bogus")
        .await
        .assert_bad_request();
    app.get("/api/v1/products?availability=bogus")
        .await
        .assert_bad_request();
    app.get("/api/v1/products?price=bogus")
        .await
        .assert_bad_request();
    app.get("/api/v1/products?limit=0")
        .await
        .assert_bad_request();
    app.get("/api/v1/products?per_page=0")
        .await
        .assert_bad_request();
    app.get("/api/v1/products?page=-1")
        .await
        .assert_bad_request();

    app.get("/api/v1/pages/about")
        .await
        .assert_ok()
        .assert_json_path("slug", "about")
        .assert_json_path_where("updatedAt", |value: String| !value.is_empty());
    app.get("/api/v1/pages/secret-page")
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn taxonomy_endpoints_return_public_options(app: Application) -> laravel::Result<()> {
    seed_catalog().await?;

    app.get("/api/v1/categories")
        .await
        .assert_ok()
        .assert_json_count(2)
        .assert_json_path("0.slug", "cardio")
        .assert_json_path("0.listingCount", 1);
    app.get("/api/v1/brands")
        .await
        .assert_ok()
        .assert_json_count(2)
        .assert_json_path("0.slug", "life-fitness");
    app.get("/api/v1/conditions")
        .await
        .assert_ok()
        .assert_json_count(4)
        .assert_json_path("0.slug", "new");

    Ok(())
}

#[laravel::test]
async fn cms_conditions_are_valid_public_filter_values(app: Application) -> laravel::Result<()> {
    seed_catalog().await?;
    let custom_id = db::table("conditions")
        .insert_get_id(
            values! {
                name: "Refurbished",
                slug: "refurbished",
                sort_order: 5,
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await?;
    db::table("products")
        .filter(laravel::db::col("slug").eq("published-other"))
        .update(values! { condition_id: custom_id })
        .await?;

    app.get("/api/v1/products?condition=refurbished")
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.slug", "published-other");
    app.get("/api/v1/conditions")
        .await
        .assert_ok()
        .assert_json_fragment(json!({ "slug": "refurbished" }));
    app.get("/api/v1/products?condition=bogus")
        .await
        .assert_bad_request();

    Ok(())
}

#[laravel::test]
async fn bracketed_query_arrays_are_supported(app: Application) -> laravel::Result<()> {
    seed_catalog().await?;

    app.get("/api/v1/products?category[]=strength&category[]=cardio")
        .await
        .assert_ok()
        .assert_json_count_at("data", 3);

    Ok(())
}

#[laravel::test]
async fn public_media_routes_enforce_visibility(app: Application) -> laravel::Result<()> {
    let disk = laravel::storage::fake("local")?;
    disk.put("products/public.webp", "public-image").await?;
    disk.put("private/secret.webp", "private-image").await?;
    let (public_media_id, private_media_id) = seed_catalog().await?;

    app.get(format!("/media/{public_media_id}"))
        .await
        .assert_ok()
        .assert_see("public-image");

    let private_response = app.get(format!("/media/{private_media_id}")).await;
    private_response.assert_not_found();
    assert!(!private_response.text().contains("private-image"));

    app.get(format!("/admin/media/{private_media_id}/download"))
        .await
        .assert_redirect();

    Ok(())
}
