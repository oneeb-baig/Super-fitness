use std::collections::BTreeMap;

use laravel::db::{self, col, values};
use laravel::hash;
use laravel::testing::prelude::*;

use app::models::User;

#[derive(db::FromRow)]
struct TitleRow {
    title: String,
}

#[derive(db::FromRow)]
struct IdRow {
    id: i64,
}

#[derive(db::FromRow)]
struct PageMetaRow {
    id: i64,
    template_id: String,
}

async fn make_admin(app: &Application) -> laravel::Result<User> {
    let password = app
        .scope(async || hash::make("secret-password").await)
        .await?;
    let id = db::table("users")
        .insert_get_id(
            values! {
                name: "CMS Admin",
                email: "cms-admin@example.com".to_owned(),
                is_admin: true,
                password: password,
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await?;
    User::find_or_fail(id).await
}

async fn insert_page(slug: &str, status: &str) -> laravel::Result<i64> {
    db::table("pages")
        .insert_get_id(
            values! {
                title: slug.to_owned(),
                slug: slug,
                status: status,
                template_id: "home",
                schema_version: 1,
                published_at: (status == "published").then(laravel::now),
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await
}

async fn insert_section(
    page_id: i64,
    key: &str,
    section_type: &str,
    position: i64,
    enabled: bool,
    content: &str,
) -> laravel::Result<i64> {
    db::table("page_sections")
        .insert_get_id(
            values! {
                page_id: page_id,
                section_key: key,
                section_type: section_type,
                position: position,
                enabled: enabled,
                content: content,
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await
}

#[laravel::test]
async fn registered_pages_are_published_ordered_and_draft_safe(
    app: Application,
) -> laravel::Result<()> {
    let page_id = insert_page("home", "published").await?;
    insert_page("secret", "draft").await?;
    insert_section(
        page_id,
        "later",
        "photos",
        1,
        true,
        r#"{"heading":"Later"}"#,
    )
    .await?;
    insert_section(page_id, "hero", "hero", 0, true, r#"{"heading":"First"}"#).await?;
    insert_section(
        page_id,
        "hidden",
        "categories",
        2,
        false,
        r#"{"heading":"Hidden"}"#,
    )
    .await?;

    let response = app.get("/api/v1/pages/home").await;
    response
        .assert_ok()
        .assert_json_count_at("sections", 2)
        .assert_json_path("sections.0.key", "hero")
        .assert_json_path("sections.1.key", "later");
    app.get("/api/v1/pages/secret").await.assert_not_found();
    app.get("/api/v1/pages")
        .await
        .assert_ok()
        .assert_json_count(1);
    Ok(())
}

#[laravel::test]
async fn global_header_updates_are_public_only_when_published(
    app: Application,
) -> laravel::Result<()> {
    let admin = make_admin(&app).await?;
    app.get("/admin/header")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Global Header")
        .assert_see("Choose from library")
        .assert_see("content[logo_src]");
    app.get("/admin/footer")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Choose from library")
        .assert_see("content[logo_src]");
    app.get("/admin/orders").acting_as(&admin).await.assert_ok();
    app.get("/admin/users").acting_as(&admin).await.assert_ok();
    db::table("global_content")
        .insert(values! {
            content_key: "header",
            document: "{}",
            status: "draft",
            schema_version: 1,
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
        .await?;
    app.get("/api/v1/header").await.assert_not_found();

    let content = json!({
        "logo_src": "/images/logo-full.webp",
        "logo_alt": "Super Fitness",
        "logo_href": "/",
        "logo_visible": "true",
        "search_visible": "true",
        "cta_visible": "false"
    });
    app.post("/admin/header/update")
        .acting_as(&admin)
        .json(json!({
            "content": content,
            "items": [
                {
                    "group": "social_links",
                    "label": "Facebook",
                    "url": ""
                }
            ],
            "status": "published",
            "publication_action": "published"
        }))
        .await
        .assert_redirect();
    let published = app.get("/api/v1/header").await;
    published.assert_ok();
    let published_body = published.json();
    assert_eq!(
        published_body["document"]["logo_src"].as_str(),
        Some("/images/logo-full.webp")
    );
    assert_eq!(
        published_body["document"]["social_links"]
            .as_array()
            .map(Vec::len),
        Some(0)
    );

    app.post("/admin/header/update")
        .acting_as(&admin)
        .json(json!({
            "content": content,
            "items": [
                {
                    "group": "social_links",
                    "label": "Facebook",
                    "url": "https://facebook.com/example"
                }
            ],
            "status": "published",
            "publication_action": "published"
        }))
        .await
        .assert_redirect();
    let updated = app.get("/api/v1/header").await;
    updated.assert_ok();
    let updated_body = updated.json();
    assert_eq!(
        updated_body["document"]["social_links"][0]["label"].as_str(),
        Some("Facebook")
    );
    assert_eq!(
        updated_body["document"]["social_links"][0]["url"].as_str(),
        Some("https://facebook.com/example")
    );

    app.post("/admin/header/update")
        .acting_as(&admin)
        .json(json!({
            "content": content,
            "items": [],
            "status": "published",
            "publication_action": "draft"
        }))
        .await
        .assert_redirect();
    app.get("/api/v1/header").await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn structured_page_editing_validates_and_protects_drafts(
    app: Application,
) -> laravel::Result<()> {
    let admin = make_admin(&app).await?;
    let page_id = insert_page("home", "published").await?;
    let section_id = insert_section(
        page_id,
        "hero",
        "hero",
        0,
        true,
        r#"{"heading":"Original"}"#,
    )
    .await?;
    app.get(format!("/admin/pages/{page_id}/edit"))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Ordered content sections")
        .assert_see("Choose from library")
        .assert_see("data-media-picker-open")
        .assert_see("sections[0][content][background_image]");
    let form = json!({
        "title": "Homepage",
        "slug": "home",
        "template_id": "home",
        "status": "published",
        "sections": [{
            "id": section_id,
            "section_key": "hero",
            "section_type": "hero",
            "position": 0,
            "enabled": true,
            "content": {
                "heading": "Updated heading",
                "description": "Updated description",
                "background_image": "/images/hero-warehouse.webp",
                "image_alt": "Warehouse"
            },
            "items": []
        }]
    });
    app.put(format!("/admin/pages/{page_id}/update"))
        .acting_as(&admin)
        .json(form.clone())
        .await
        .assert_redirect();
    app.get("/api/v1/pages/home")
        .await
        .assert_ok()
        .assert_json_path("sections.0.content.heading", "Updated heading");

    let mut draft = form;
    draft["publication_action"] = json!("draft");
    app.put(format!("/admin/pages/{page_id}/update"))
        .acting_as(&admin)
        .json(draft)
        .await
        .assert_redirect();
    app.get("/api/v1/pages/home").await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn cms_validation_preserves_nested_old_input(app: Application) -> laravel::Result<()> {
    let admin = make_admin(&app).await?;
    let page_id = insert_page("home", "published").await?;
    let section_id = insert_section(
        page_id,
        "hero",
        "hero",
        0,
        true,
        r#"{"heading":"Original"}"#,
    )
    .await?;
    let invalid = app
        .put(format!("/admin/pages/{page_id}/update"))
        .acting_as(&admin)
        .form(BTreeMap::from([
            ("title", "Homepage".to_owned()),
            ("slug", "home".to_owned()),
            ("template_id", "home".to_owned()),
            ("status", "published".to_owned()),
            ("sections[0][id]", section_id.to_string()),
            ("sections[0][section_key]", "hero".to_owned()),
            ("sections[0][section_type]", "hero".to_owned()),
            ("sections[0][position]", "0".to_owned()),
            ("sections[0][enabled]", "1".to_owned()),
            ("sections[0][content][heading]", "".to_owned()),
            (
                "sections[0][content][description]",
                "Submitted but invalid".to_owned(),
            ),
            (
                "sections[0][content][background_image]",
                "/images/hero-warehouse.webp".to_owned(),
            ),
            ("sections[0][content][image_alt]", "Warehouse".to_owned()),
        ]))
        .await;
    invalid.assert_invalid(&["sections"]);
    let page = app
        .get(format!("/admin/pages/{page_id}/edit"))
        .with_cookies_from(&invalid)
        .acting_as(&admin)
        .await;
    page.assert_ok();
    assert!(page.text().contains("Submitted but invalid"));
    Ok(())
}

#[laravel::test]
async fn page_creation_uses_a_registered_template_and_initial_sections(
    app: Application,
) -> laravel::Result<()> {
    let admin = make_admin(&app).await?;
    app.post("/admin/pages")
        .acting_as(&admin)
        .json(json!({
            "title": "Inventory draft",
            "slug": "inventory-draft",
            "template_id": "inventory",
            "status": "draft"
        }))
        .await
        .assert_redirect();
    let page: Option<PageMetaRow> = db::table("pages")
        .filter(col("slug").eq("inventory-draft"))
        .select(["id", "template_id"])
        .first()
        .await?;
    let page = page.expect("created page");
    assert_eq!(page.template_id, "inventory");
    assert_eq!(
        db::table("page_sections")
            .filter(col("page_id").eq(page.id))
            .count()
            .await?,
        3
    );
    app.get("/api/v1/pages/inventory-draft")
        .await
        .assert_not_found();
    Ok(())
}

#[test]
fn registered_templates_have_unique_typed_section_schemas() {
    let templates = app::cms::registry::templates();
    assert_eq!(templates.len(), 3);
    for template in templates {
        let mut keys = std::collections::BTreeSet::new();
        let mut types = std::collections::BTreeSet::new();
        for section in &template.sections {
            assert!(keys.insert(section.key.clone()));
            assert!(types.insert(section.section_type.clone()));
            assert!(!section.label.is_empty());
        }
        let schema = app::cms::registry::template_schema(&template);
        assert!(
            schema
                .get("sections")
                .is_some_and(|sections| sections.is_array())
        );
    }
    let home_sections = app::cms::registry::initial_sections("home");
    let preview = home_sections
        .iter()
        .find(|(key, _, _, _, _)| key == "inventory_preview")
        .expect("homepage inventory preview");
    assert_eq!(
        preview.4.get("limit").and_then(|value| value.as_i64()),
        Some(0)
    );
}

#[laravel::test]
async fn seeded_cms_editors_render_registered_sections_and_repeaters(
    app: Application,
) -> laravel::Result<()> {
    app::seeders::content::run().await?;
    let admin = make_admin(&app).await?;
    let page: Option<IdRow> = db::table("pages")
        .filter(col("slug").eq("home"))
        .select(["id"])
        .first()
        .await?;
    let page_id = page.expect("seeded page id").id;
    app.get(format!("/admin/pages/{page_id}/edit"))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Quick actions");
    app.get("/admin/header")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Main navigation")
        .assert_see("Social media preview links")
        .assert_see("Facebook")
        .assert_see("Instagram")
        .assert_see("YouTube");
    app.get("/admin/footer")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Navigation columns");

    let product_page: Option<IdRow> = db::table("pages")
        .filter(col("slug").eq("product-details"))
        .select(["id"])
        .first()
        .await?;
    let product_page_id = product_page.expect("seeded product template page").id;
    app.get("/admin/pages")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Product details");
    app.get(format!("/admin/pages/{product_page_id}/edit"))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Order form introduction")
        .assert_see("Description fallback");
    app.get("/api/v1/pages/product-details")
        .await
        .assert_ok()
        .assert_json_path("templateId", "product_detail")
        .assert_json_count_at("sections", 2);
    Ok(())
}

#[laravel::test]
async fn footer_updates_are_public_only_when_published(app: Application) -> laravel::Result<()> {
    let admin = make_admin(&app).await?;
    let content = json!({
        "logo_src": "/images/logo-full.webp",
        "logo_alt": "Super Fitness",
        "logo_href": "/",
        "show_contact": "true",
        "show_navigation": "true",
        "show_social": "true",
        "copyright": "Updated copyright"
    });
    app.post("/admin/footer/update")
        .acting_as(&admin)
        .json(json!({
            "content": content.clone(),
            "items": [],
            "status": "published",
            "publication_action": "published"
        }))
        .await
        .assert_redirect();
    app.get("/api/v1/footer")
        .await
        .assert_ok()
        .assert_json_path("document.copyright", "Updated copyright");

    app.post("/admin/footer/update")
        .acting_as(&admin)
        .json(json!({
            "content": content,
            "items": [],
            "status": "published",
            "publication_action": "draft"
        }))
        .await
        .assert_redirect();
    app.get("/api/v1/footer").await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn cms_section_reordering_and_visibility_are_enforced(
    app: Application,
) -> laravel::Result<()> {
    let admin = make_admin(&app).await?;
    let page_id = insert_page("home", "published").await?;
    let hero_id = insert_section(
        page_id,
        "hero",
        "hero",
        0,
        true,
        r#"{"heading":"Original","description":"Original description","background_image":"/images/hero-warehouse.webp","image_alt":"Warehouse"}"#,
    )
    .await?;
    let preview_id = insert_section(
        page_id,
        "preview",
        "inventory_preview",
        1,
        true,
        r#"{"heading":"Original preview","limit":4}"#,
    )
    .await?;
    let form = json!({
        "title": "Homepage",
        "slug": "home",
        "template_id": "home",
        "status": "published",
        "move_section": format!("{preview_id}:up"),
        "sections": [
            {
                "id": hero_id,
                "section_key": "hero",
                "section_type": "hero",
                "position": 0,
                "enabled": true,
                "content": {
                    "heading": "Updated hero",
                    "description": "Updated description",
                    "background_image": "/images/hero-warehouse.webp",
                    "image_alt": "Warehouse"
                },
                "items": []
            },
            {
                "id": preview_id,
                "section_key": "preview",
                "section_type": "inventory_preview",
                "position": 1,
                "enabled": true,
                "content": {
                    "heading": "Updated preview",
                    "limit": "4"
                },
                "items": []
            }
        ]
    });
    app.put(format!("/admin/pages/{page_id}/update"))
        .acting_as(&admin)
        .json(form.clone())
        .await
        .assert_redirect();
    app.get("/api/v1/pages/home")
        .await
        .assert_ok()
        .assert_json_count_at("sections", 2)
        .assert_json_path("sections.0.key", "preview")
        .assert_json_path("sections.1.key", "hero");

    let mut disable_hero = form;
    disable_hero["sections"][0]["enabled"] = json!(false);
    disable_hero
        .as_object_mut()
        .expect("page form object")
        .remove("move_section");
    app.put(format!("/admin/pages/{page_id}/update"))
        .acting_as(&admin)
        .json(disable_hero)
        .await
        .assert_redirect();
    app.get("/api/v1/pages/home")
        .await
        .assert_ok()
        .assert_json_count_at("sections", 1)
        .assert_json_path("sections.0.key", "preview");
    Ok(())
}

#[laravel::test]
async fn bare_domain_button_urls_are_normalized_to_https(app: Application) -> laravel::Result<()> {
    let admin = make_admin(&app).await?;
    let page_id = insert_page("home", "published").await?;
    let section_id = insert_section(
        page_id,
        "hero",
        "hero",
        0,
        true,
        r#"{"heading":"Original","description":"Original description","background_image":"/images/hero-warehouse.webp","image_alt":"Warehouse"}"#,
    )
    .await?;
    app.put(format!("/admin/pages/{page_id}/update"))
        .acting_as(&admin)
        .json(json!({
            "title": "Homepage",
            "slug": "home",
            "template_id": "home",
            "status": "published",
            "sections": [{
                "id": section_id,
                "section_key": "hero",
                "section_type": "hero",
                "position": 0,
                "enabled": true,
                "content": {
                    "heading": "Updated hero",
                    "description": "Updated description",
                    "background_image": "/images/hero-warehouse.webp",
                    "image_alt": "Warehouse",
                    "primary_url": "mis.technotch.dev"
                },
                "items": []
            }]
        }))
        .await
        .assert_redirect();
    app.get("/api/v1/pages/home")
        .await
        .assert_ok()
        .assert_json_path(
            "sections.0.content.primary_url",
            "https://mis.technotch.dev",
        );
    Ok(())
}

#[laravel::test]
async fn invalid_section_urls_show_field_errors_and_highlighting(
    app: Application,
) -> laravel::Result<()> {
    let admin = make_admin(&app).await?;
    let page_id = insert_page("home", "published").await?;
    let section_id = insert_section(
        page_id,
        "hero",
        "hero",
        0,
        true,
        r#"{"heading":"Original","description":"Original description","background_image":"/images/hero-warehouse.webp","image_alt":"Warehouse"}"#,
    )
    .await?;
    let invalid = app
        .put(format!("/admin/pages/{page_id}/update"))
        .acting_as(&admin)
        .form(BTreeMap::from([
            ("title", "Homepage".to_owned()),
            ("slug", "home".to_owned()),
            ("template_id", "home".to_owned()),
            ("status", "published".to_owned()),
            ("publication_action", "published".to_owned()),
            ("sections[0][id]", section_id.to_string()),
            ("sections[0][section_key]", "hero".to_owned()),
            ("sections[0][section_type]", "hero".to_owned()),
            ("sections[0][position]", "0".to_owned()),
            ("sections[0][enabled]", "1".to_owned()),
            ("sections[0][content][heading]", "Updated hero".to_owned()),
            (
                "sections[0][content][description]",
                "Updated description".to_owned(),
            ),
            (
                "sections[0][content][background_image]",
                "/images/hero-warehouse.webp".to_owned(),
            ),
            ("sections[0][content][image_alt]", "Warehouse".to_owned()),
            (
                "sections[0][content][primary_url]",
                "javascript:alert(1)".to_owned(),
            ),
        ]))
        .await;
    invalid.assert_invalid(&["sections.0.content.primary_url"]);
    let page = app
        .get(format!("/admin/pages/{page_id}/edit"))
        .with_cookies_from(&invalid)
        .acting_as(&admin)
        .await;
    page.assert_ok();
    let html = page.text();
    assert!(html.contains("One or more content sections are invalid."));
    assert!(html.contains("The Primary button URL field must contain"));
    assert!(html.contains("admin-input border-red-500"));
    assert!(html.contains("javascript:alert(1)"));
    Ok(())
}

#[laravel::test]
async fn content_seed_is_idempotent_and_does_not_overwrite_edits(
    _app: Application,
) -> laravel::Result<()> {
    app::seeders::content::run().await?;
    assert_eq!(db::table("products").count().await?, 11);
    assert_eq!(db::table("pages").count().await?, 3);
    db::table("pages")
        .filter(col("slug").eq("home"))
        .update(values! { title: "Administrator title" })
        .await?;
    app::seeders::content::run().await?;
    assert_eq!(db::table("products").count().await?, 11);
    assert_eq!(db::table("pages").count().await?, 3);
    let row: Option<TitleRow> = db::table("pages")
        .filter(col("slug").eq("home"))
        .select(["title"])
        .first()
        .await?;
    assert_eq!(
        row.map(|row| row.title).as_deref(),
        Some("Administrator title")
    );
    Ok(())
}
