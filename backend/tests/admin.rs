use std::collections::BTreeMap;

use laravel::db::{self, values};
use laravel::hash;
use laravel::http::client::Attachment;
use laravel::testing::prelude::*;

use app::admin::media::delete_asset_and_file;
use app::models::{Category, MediaAsset, Product, ProductImage, User};

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR";

async fn make_user(app: &Application, email: &str, is_admin: bool) -> laravel::Result<User> {
    let password = app
        .scope(async || hash::make("secret-password").await)
        .await?;
    let id = db::table("users")
        .insert_get_id(
            values! {
                name: "Test User",
                email: email.to_owned(),
                is_admin: is_admin,
                password: password,
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await?;
    User::find_or_fail(id).await
}

async fn seed_taxonomy() -> laravel::Result<(i64, i64, i64)> {
    let category_id = db::table("categories")
        .insert_get_id(
            values! {
                name: "Strength",
                slug: "strength",
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await?;
    let brand_id = db::table("brands")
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
    let condition_id = db::table("conditions")
        .insert_get_id(
            values! {
                name: "Test Condition",
                slug: "test-condition",
                sort_order: 1,
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await?;
    Ok((category_id, brand_id, condition_id))
}

async fn seed_product(category_id: i64, brand_id: i64, condition_id: i64) -> laravel::Result<i64> {
    db::table("products")
        .insert_get_id(
            values! {
                sku: "SKU-1",
                slug: "product-1",
                name: "Product 1",
                category_id: category_id,
                brand_id: brand_id,
                condition_id: condition_id,
                price_minor: 100_000,
                price_type: "fixed",
                currency: "USD",
                stock_quantity: 1,
                stock_status: "in_stock",
                availability: "available",
                featured: false,
                specifications: db::Json(BTreeMap::<String, String>::new()),
                status: "draft",
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await
}

async fn seed_media(
    disk: &str,
    path: &str,
    visibility: &str,
    public_url: Option<String>,
) -> laravel::Result<i64> {
    db::table("media_assets")
        .insert_get_id(
            values! {
                disk: disk.to_owned(),
                path: path.to_owned(),
                visibility: visibility.to_owned(),
                mime_type: "image/png".to_owned(),
                public_url: public_url,
                size_bytes: 100,
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await
}

#[laravel::test]
async fn new_users_are_not_administrators_by_default(app: Application) -> laravel::Result<()> {
    let password = app
        .scope(async || hash::make("secret-password").await)
        .await?;
    let id = db::table("users")
        .insert_get_id(
            values! {
                name: "Member",
                email: "member@example.com".to_owned(),
                password: password,
            },
            "id",
        )
        .await?;

    let user = User::find_or_fail(id).await?;
    assert!(!user.is_admin);
    assert_eq!(db::table("sessions").count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn admin_routes_require_authentication_and_admin_role(
    app: Application,
) -> laravel::Result<()> {
    let admin = make_user(&app, "admin@example.com", true).await?;
    let member = make_user(&app, "member@example.com", false).await?;
    let paths = [
        "/admin",
        "/admin/products",
        "/admin/products/create",
        "/admin/categories",
        "/admin/categories/create",
        "/admin/brands",
        "/admin/brands/create",
        "/admin/conditions",
        "/admin/conditions/create",
        "/admin/pages",
        "/admin/pages/create",
        "/admin/media",
        "/admin/settings",
    ];

    for path in paths {
        app.get(path).await.assert_redirect();
        app.get(path).acting_as(&admin).await.assert_ok();
    }

    app.get("/admin")
        .acting_as(&member)
        .await
        .assert_forbidden();
    app.get("/login").acting_as(&member).await.assert_ok();
    app.get("/login").acting_as(&admin).await.assert_redirect();
    app.get("/admin/dashboard")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin");
    Ok(())
}

#[laravel::test]
async fn login_logout_session_renewal_and_csrf_are_enforced(
    app: Application,
) -> laravel::Result<()> {
    make_user(&app, "admin@example.com", true).await?;
    let session_cookie = app.config().session.cookie.clone();
    let guest = app.get("/login").await;
    guest.assert_ok().assert_see("Administrator login");
    let original_session = guest.cookie(&session_cookie);
    let xsrf = guest
        .session("_token")
        .and_then(|value| value.as_str())
        .expect("the login page should have a session CSRF token")
        .to_owned();

    app.post("/login")
        .with_cookies_from(&guest)
        .header("sec-fetch-site", "cross-site")
        .form(json!({
            "email": "admin@example.com",
            "password": "secret-password"
        }))
        .await
        .assert_forbidden()
        .assert_header("x-csrf-error", "token-mismatch");

    let login = app
        .post("/login")
        .with_cookies_from(&guest)
        .header("sec-fetch-site", "cross-site")
        .header("x-csrf-token", &xsrf)
        .form(json!({
            "email": "admin@example.com",
            "password": "secret-password"
        }))
        .await;
    login.assert_redirect();
    assert_ne!(original_session, login.cookie(&session_cookie));

    app.get("/admin")
        .with_cookies_from(&login)
        .await
        .assert_ok();

    let logout = app.post("/logout").with_cookies_from(&login).await;
    logout.assert_redirect_to("/login");
    app.get("/admin")
        .with_cookies_from(&logout)
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn admin_writes_enforce_csrf(app: Application) -> laravel::Result<()> {
    let admin = make_user(&app, "admin@example.com", true).await?;

    let response = app
        .post("/admin/brands")
        .acting_as(&admin)
        .header("sec-fetch-site", "cross-site")
        .form(json!({ "name": "Cross-site brand" }))
        .await;
    response
        .assert_forbidden()
        .assert_header("x-csrf-error", "token-mismatch");
    assert_eq!(db::table("brands").count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn non_admin_login_is_rejected(app: Application) -> laravel::Result<()> {
    make_user(&app, "member@example.com", false).await?;

    let response = app
        .post("/login")
        .form(json!({
            "email": "member@example.com",
            "password": "secret-password"
        }))
        .await;
    response.assert_invalid(&["email"]);
    app.get("/admin")
        .with_cookies_from(&response)
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn product_validation_and_media_labels_are_safe(app: Application) -> laravel::Result<()> {
    let admin = make_user(&app, "admin@example.com", true).await?;
    let (category_id, brand_id, condition_id) = seed_taxonomy().await?;
    seed_media("local", "private/label.png", "private", None).await?;

    let create = app.get("/admin/products/create").acting_as(&admin).await;
    create.assert_ok().assert_see("Media #");

    let invalid_price = app
        .post("/admin/products")
        .acting_as(&admin)
        .form(json!({
            "sku": "SKU-1",
            "name": "Product 1",
            "category_id": category_id,
            "brand_id": brand_id,
            "condition_id": condition_id,
            "price_type": "fixed",
            "price": "not-a-price",
            "currency": "USD",
            "stock_quantity": 1,
            "stock_status": "in_stock",
            "availability": "available",
            "status": "draft"
        }))
        .await;
    invalid_price.assert_invalid(&["price"]);

    let invalid_url = app
        .post("/admin/products")
        .acting_as(&admin)
        .form(json!({
            "sku": "SKU-1",
            "name": "Product 1",
            "category_id": category_id,
            "brand_id": brand_id,
            "condition_id": condition_id,
            "price_type": "fixed",
            "price": "100.00",
            "currency": "123",
            "stock_quantity": 1,
            "stock_status": "in_stock",
            "availability": "available",
            "status": "draft",
            "canonical_url": "javascript:alert(1)"
        }))
        .await;
    invalid_url.assert_invalid(&["canonical_url", "currency"]);
    assert_eq!(Product::query().count().await?, 0);

    app.post("/admin/products")
        .acting_as(&admin)
        .form(json!({
            "sku": "SKU-1",
            "name": "Product 1",
            "category_id": category_id,
            "brand_id": brand_id,
            "condition_id": condition_id,
            "price_type": "fixed",
            "price": "100.00",
            "currency": "USD",
            "stock_quantity": 1,
            "stock_status": "in_stock",
            "availability": "available",
            "status": "published",
            "canonical_url": "https://example.com/product"
        }))
        .await
        .assert_redirect();

    let products = Product::query()
        .filter(Product::sku.eq("SKU-1"))
        .get()
        .await?;
    assert_eq!(products.len(), 1);
    assert_eq!(products[0].price_minor, Some(10_000));

    let edit = app
        .get(format!("/admin/products/{}/edit", products[0].id))
        .acting_as(&admin)
        .await;
    edit.assert_ok();
    assert!(edit.text().contains("value=\"private\" selected"));
    Ok(())
}

#[laravel::test]
async fn admin_media_delete_cleans_file_and_metadata(app: Application) -> laravel::Result<()> {
    let admin = make_user(&app, "admin@example.com", true).await?;
    let disk = laravel::storage::fake("local")?;
    disk.put("private/delete.png", "delete-image").await?;
    let media_id = seed_media("local", "private/delete.png", "private", None).await?;

    app.get(format!("/admin/media/{media_id}/download"))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("delete-image");

    app.post(format!("/admin/media/{media_id}/delete"))
        .acting_as(&admin)
        .await
        .assert_redirect();

    disk.assert_missing("private/delete.png").await;
    assert_eq!(MediaAsset::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn media_metadata_failure_restores_file(_app: Application) -> laravel::Result<()> {
    let disk = laravel::storage::fake("local")?;
    disk.put("private/restore.png", "restore-image").await?;
    let media_id = seed_media("local", "private/restore.png", "private", None).await?;
    laravel::db::query!(
        "CREATE TRIGGER reject_media_delete BEFORE DELETE ON media_assets BEGIN SELECT RAISE(ABORT, 'blocked'); END;"
    )
    .statement()
    .await?;

    let asset = MediaAsset::find_or_fail(media_id).await?;
    assert!(delete_asset_and_file(asset).await.is_err());
    disk.assert_exists("private/restore.png").await;
    disk.assert_contents("private/restore.png", "restore-image")
        .await;
    assert_eq!(MediaAsset::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn referenced_media_cannot_be_deleted(_app: Application) -> laravel::Result<()> {
    let disk = laravel::storage::fake("local")?;
    disk.put("private/referenced.png", "referenced-image")
        .await?;
    let media_id = seed_media("local", "private/referenced.png", "private", None).await?;
    let category_id = db::table("categories")
        .insert_get_id(
            values! {
                name: "Referenced category",
                slug: "referenced-category",
                image_media_id: media_id,
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await?;

    let asset = MediaAsset::find_or_fail(media_id).await?;
    assert!(delete_asset_and_file(asset).await.is_err());
    disk.assert_exists("private/referenced.png").await;
    assert_eq!(
        Category::find_or_fail(category_id).await?.image_media_id,
        Some(media_id)
    );
    assert_eq!(MediaAsset::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn media_cleanup_preserves_asset_when_storage_fails(
    _app: Application,
) -> laravel::Result<()> {
    let _disk = laravel::storage::fake("local")?;
    let media_id = seed_media("local", "../invalid.png", "private", None).await?;
    let asset = MediaAsset::find_or_fail(media_id).await?;

    assert!(delete_asset_and_file(asset).await.is_err());
    assert_eq!(MediaAsset::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn htmx_asset_and_boost_are_present(app: Application) -> laravel::Result<()> {
    let admin = make_user(&app, "admin@example.com", true).await?;

    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("hx-boost")
        .assert_see("htmx.min.js");
    app.get("/login")
        .await
        .assert_ok()
        .assert_see("hx-boost")
        .assert_see("htmx.min.js");
    app.get("/htmx.min.js").await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn failed_product_image_attachment_cleans_new_asset(app: Application) -> laravel::Result<()> {
    let admin = make_user(&app, "admin@example.com", true).await?;
    let disk = laravel::storage::fake("local")?;
    disk.put("private/existing.png", "existing-image").await?;
    let (category_id, brand_id, condition_id) = seed_taxonomy().await?;
    let product_id = seed_product(category_id, brand_id, condition_id).await?;
    let existing_media_id = seed_media("local", "private/existing.png", "private", None).await?;
    db::table("product_images")
        .insert(values! {
            product_id: product_id,
            media_asset_id: existing_media_id,
            position: 0,
            is_primary: true,
            alt_text: None::<String>,
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
        .await?;

    let response = app
        .post(format!("/admin/products/{product_id}/images/upload"))
        .acting_as(&admin)
        .form(json!({
            "visibility": "private",
            "position": 0,
            "is_primary": false,
            "alt_text": "duplicate position"
        }))
        .attach("file", Attachment::from_data(PNG, "duplicate.png"))
        .await;
    response.assert_invalid(&["position"]);

    assert_eq!(MediaAsset::query().count().await?, 1);
    assert_eq!(ProductImage::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn failed_primary_image_update_rolls_back(app: Application) -> laravel::Result<()> {
    let admin = make_user(&app, "admin@example.com", true).await?;
    let (category_id, brand_id, condition_id) = seed_taxonomy().await?;
    let product_id = seed_product(category_id, brand_id, condition_id).await?;
    let first_media_id = seed_media("local", "private/first.png", "private", None).await?;
    let second_media_id = seed_media("local", "private/second.png", "private", None).await?;
    let first_image_id = db::table("product_images")
        .insert_get_id(
            values! {
                product_id: product_id,
                media_asset_id: first_media_id,
                position: 0,
                is_primary: true,
                alt_text: None::<String>,
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await?;
    let second_image_id = db::table("product_images")
        .insert_get_id(
            values! {
                product_id: product_id,
                media_asset_id: second_media_id,
                position: 1,
                is_primary: false,
                alt_text: None::<String>,
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await?;
    laravel::db::query!(
        "CREATE TRIGGER reject_primary_image_update BEFORE UPDATE ON product_images WHEN NEW.is_primary = 1 BEGIN SELECT RAISE(ABORT, 'blocked'); END;"
    )
    .statement()
    .await?;

    app.post(format!("/admin/product-images/{second_image_id}/update"))
        .acting_as(&admin)
        .form(json!({
            "_method": "PUT",
            "media_asset_id": second_media_id,
            "position": 1,
            "is_primary": true,
            "alt_text": "Updated"
        }))
        .await
        .assert_internal_server_error();

    let images = ProductImage::query()
        .filter(ProductImage::product_id.eq(product_id))
        .order_by(ProductImage::position.asc())
        .get()
        .await?;
    assert_eq!(images.len(), 2);
    assert_eq!(images[0].id, first_image_id);
    assert!(images[0].is_primary);
    assert_eq!(images[1].id, second_image_id);
    assert!(!images[1].is_primary);
    Ok(())
}

#[laravel::test]
async fn content_validation_and_private_storage_constraints_are_enforced(
    app: Application,
) -> laravel::Result<()> {
    let admin = make_user(&app, "admin@example.com", true).await?;

    app.post("/admin/brands")
        .acting_as(&admin)
        .form(json!({ "name": "" }))
        .await
        .assert_invalid(&["name"]);
    app.post("/admin/pages")
        .acting_as(&admin)
        .form(json!({
            "title": "Page",
            "slug": "page",
            "status": "invalid"
        }))
        .await
        .assert_invalid(&["status"]);
    app.post("/admin/settings")
        .acting_as(&admin)
        .form(json!({
            "setting_key": "site",
            "setting_value": "not json"
        }))
        .await
        .assert_invalid(&["setting_value"]);

    assert!(
        seed_media(
            "public",
            "private/secret.png",
            "private",
            Some("/secret.png".to_owned()),
        )
        .await
        .is_err()
    );
    app.get("/admin/products/999/edit")
        .acting_as(&admin)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn settings_forms_keep_old_input_scoped(app: Application) -> laravel::Result<()> {
    let admin = make_user(&app, "admin@example.com", true).await?;
    let first_id = db::table("website_settings")
        .insert_get_id(
            values! {
                setting_key: "site.first",
                setting_value: db::Json(BTreeMap::from([(
                    "label".to_owned(),
                    "First".to_owned(),
                )])),
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await?;
    db::table("website_settings")
        .insert(values! {
            setting_key: "site.second",
            setting_value: db::Json(BTreeMap::from([(
                "label".to_owned(),
                "Second".to_owned(),
            )])),
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
        .await?;

    app.get("/admin/settings")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("form_id");

    let invalid = app
        .post(format!("/admin/settings/{first_id}/update"))
        .acting_as(&admin)
        .form(json!({
            "_method": "PUT",
            "form_id": first_id.to_string(),
            "setting_key": "changed-key",
            "setting_value": "not json"
        }))
        .await;
    invalid.assert_invalid(&["setting_value"]);

    let page = app
        .get("/admin/settings")
        .with_cookies_from(&invalid)
        .acting_as(&admin)
        .await;
    page.assert_ok();
    let html = page.text();
    assert_eq!(html.matches("changed-key").count(), 1);
    assert_eq!(html.matches("not json").count(), 1);
    assert!(html.contains("site.second"));
    Ok(())
}

#[laravel::test]
async fn media_library_uses_public_fallback(app: Application) -> laravel::Result<()> {
    let admin = make_user(&app, "admin@example.com", true).await?;
    seed_media("local", "public/fallback.png", "public", None).await?;

    let response = app.get("/admin/media").acting_as(&admin).await;
    response
        .assert_ok()
        .assert_see("Public")
        .assert_see("/media/");
    assert!(!response.text().contains("Private media"));
    Ok(())
}
