use std::collections::BTreeSet;

use laravel::db::{self, col, values};
use laravel::hash;
use laravel::testing::prelude::*;

use app::models::{Blog, User};
use app::rbac;

#[derive(db::FromRow)]
struct IdRow {
    id: i64,
}

#[derive(db::FromRow)]
struct BlogTitleRow {
    title: String,
    body: Option<String>,
}

#[derive(db::FromRow)]
struct GlobalDocumentRow {
    document: String,
}

async fn seed(app: &Application) -> laravel::Result<()> {
    app.scope(async || rbac::seed_defaults().await).await
}

async fn make_user(app: &Application, email: &str, role: &str) -> laravel::Result<User> {
    let password = app
        .scope(async || hash::make("secret-password").await)
        .await?;
    let id = db::table("users")
        .insert_get_id(
            values! {
                name: email.to_owned(),
                email: email.to_owned(),
                password: password,
                is_admin: true,
                role: role.to_owned(),
                account_status: "active".to_owned(),
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await?;
    rbac::assign_role_direct(id, role).await?;
    User::find_or_fail(id).await
}

async fn insert_media(visibility: &str) -> laravel::Result<i64> {
    let public_url = (visibility == "public").then(|| "/images/photos/blog-test.webp".to_owned());
    db::table("media_assets")
        .insert_get_id(
            values! {
                disk: "local",
                path: format!("blog/{visibility}.webp"),
                visibility: visibility.to_owned(),
                mime_type: "image/webp",
                public_url: public_url,
                size_bytes: 1_000,
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await
}

async fn insert_blog(
    slug: &str,
    status: &str,
    body: Option<&str>,
    image_media_id: Option<i64>,
) -> laravel::Result<i64> {
    let published_at = (status == "published").then(|| laravel::now().timestamp());
    db::table("blogs")
        .insert_get_id(
            values! {
                title: slug.to_owned(),
                slug: slug.to_owned(),
                eyebrow: Some("Gym tour".to_owned()),
                excerpt: Some(format!("{slug} excerpt")),
                body: body.map(str::to_owned),
                image_media_id: image_media_id,
                image_alt: Some(format!("{slug} image")),
                status: status.to_owned(),
                published_at: published_at,
                created_at: laravel::now().timestamp(),
                updated_at: laravel::now().timestamp(),
            },
            "id",
        )
        .await
}

#[laravel::test]
async fn blog_module_enforces_all_four_role_permissions(app: Application) -> laravel::Result<()> {
    seed(&app).await?;
    let super_admin = make_user(&app, "blog-super@example.com", "super_admin").await?;
    let admin = make_user(&app, "blog-admin@example.com", "admin").await?;
    let moderator = make_user(&app, "blog-moderator@example.com", "moderator").await?;
    let manager = make_user(&app, "blog-manager@example.com", "product_manager").await?;

    app.get("/admin/blogs")
        .acting_as(&super_admin)
        .await
        .assert_ok();
    app.get("/admin/blogs/create")
        .acting_as(&super_admin)
        .await
        .assert_ok();
    app.get("/admin/blogs").acting_as(&admin).await.assert_ok();
    app.get("/admin/blogs/create")
        .acting_as(&admin)
        .await
        .assert_ok();
    app.get("/admin/blogs")
        .acting_as(&moderator)
        .await
        .assert_ok();
    app.get("/admin/blogs/create")
        .acting_as(&moderator)
        .await
        .assert_ok();
    app.get("/admin/blogs")
        .acting_as(&manager)
        .await
        .assert_forbidden();
    app.get("/admin/blogs/1/edit")
        .acting_as(&manager)
        .await
        .assert_forbidden();
    app.get("/admin/blogs")
        .header("accept", "application/json")
        .await
        .assert_status(401);

    let manager_dashboard = app.get("/admin").acting_as(&manager).await;
    manager_dashboard.assert_ok();
    assert!(!manager_dashboard.text().contains("href=\"/admin/blogs\""));
    let moderator_dashboard = app.get("/admin").acting_as(&moderator).await;
    moderator_dashboard.assert_ok();
    assert!(moderator_dashboard.text().contains("href=\"/admin/blogs\""));

    let moderator_permissions = rbac::default_role_permissions("moderator");
    assert!(moderator_permissions.contains(&"blogs.view"));
    assert!(moderator_permissions.contains(&"blogs.create"));
    assert!(moderator_permissions.contains(&"blogs.edit"));
    assert!(!moderator_permissions.contains(&"blogs.publish"));
    assert!(
        !rbac::default_role_permissions("product_manager")
            .iter()
            .any(|permission| permission.starts_with("blogs."))
    );
    Ok(())
}

#[laravel::test]
async fn moderator_can_save_a_draft_but_cannot_publish_it(app: Application) -> laravel::Result<()> {
    seed(&app).await?;
    let moderator = make_user(&app, "draft-moderator@example.com", "moderator").await?;
    let super_admin = make_user(&app, "publish-super@example.com", "super_admin").await?;

    app.post("/admin/blogs")
        .acting_as(&moderator)
        .form(json!({
            "title": "Moderator draft",
            "slug": "moderator-draft",
            "eyebrow": "Gym tour",
            "body": "",
            "status": "draft"
        }))
        .await
        .assert_redirect();
    let row: Option<IdRow> = db::table("blogs")
        .filter(col("slug").eq("moderator-draft"))
        .select(["id"])
        .first()
        .await?;
    let blog_id = row.expect("created blog").id;

    app.post(format!("/admin/blogs/{blog_id}/update"))
        .acting_as(&moderator)
        .form(json!({
            "_method": "PUT",
            "title": "Moderator draft",
            "slug": "moderator-draft",
            "body": "Published body",
            "status": "published"
        }))
        .await
        .assert_forbidden();

    app.post(format!("/admin/blogs/{blog_id}/update"))
        .acting_as(&super_admin)
        .form(json!({
            "_method": "PUT",
            "title": "Moderator draft",
            "slug": "moderator-draft",
            "body": "Published body",
            "status": "published"
        }))
        .await
        .assert_redirect();
    app.get("/api/v1/blogs/moderator-draft")
        .await
        .assert_ok()
        .assert_json_path("body", "Published body");
    assert_eq!(Blog::find_or_fail(blog_id).await?.status, "published");
    Ok(())
}

#[laravel::test]
async fn public_blog_api_hides_drafts_and_private_images(app: Application) -> laravel::Result<()> {
    let public_media = insert_media("public").await?;
    let private_media = insert_media("private").await?;
    insert_blog(
        "published-post",
        "published",
        Some("Public body"),
        Some(public_media),
    )
    .await?;
    insert_blog(
        "draft-post",
        "draft",
        Some("Draft secret"),
        Some(public_media),
    )
    .await?;
    insert_blog(
        "private-image-post",
        "published",
        Some("Private image body"),
        Some(private_media),
    )
    .await?;
    insert_blog("empty-post", "published", None, Some(public_media)).await?;

    let response = app.get("/api/v1/blogs").await;
    response
        .assert_ok()
        .assert_json_count(3)
        .assert_see("published-post")
        .assert_see("private-image-post")
        .assert_see("empty-post");
    assert!(!response.text().contains("draft-post"));
    app.get("/api/v1/blogs/draft-post").await.assert_not_found();
    app.get("/api/v1/blogs/empty-post").await.assert_not_found();
    app.get("/api/v1/blogs/private-image-post")
        .await
        .assert_ok()
        .assert_json_path("image", "");
    Ok(())
}

#[laravel::test]
async fn blog_seed_is_idempotent_and_preserves_administrator_edits(
    _app: Application,
) -> laravel::Result<()> {
    app::seeders::content::run().await?;
    assert_eq!(db::table("blogs").count().await?, 3);
    db::table("blogs")
        .filter(col("slug").eq("fit-club-vegas-henderson"))
        .update(values! {
            title: "Administrator title".to_owned(),
            body: "Administrator body".to_owned(),
        })
        .await?;

    app::seeders::content::run().await?;
    assert_eq!(db::table("blogs").count().await?, 3);
    let row: Option<BlogTitleRow> = db::table("blogs")
        .filter(col("slug").eq("fit-club-vegas-henderson"))
        .select(["title", "body"])
        .first()
        .await?;
    let row = row.expect("seeded blog");
    assert_eq!(row.title, "Administrator title");
    assert_eq!(row.body.as_deref(), Some("Administrator body"));

    let header: Option<GlobalDocumentRow> = db::table("global_content")
        .filter(col("content_key").eq("header"))
        .select(["document"])
        .first()
        .await?;
    assert!(header.expect("seeded header").document.contains("/blogs"));
    Ok(())
}

#[laravel::test]
async fn blog_permission_upgrade_does_not_restore_customized_grants(
    app: Application,
) -> laravel::Result<()> {
    seed(&app).await?;
    let admin_role = rbac::role_by_slug("admin")
        .await?
        .expect("seeded admin role");
    let without_blogs = rbac::role_permissions(admin_role.id)
        .await?
        .into_iter()
        .filter(|permission| permission.module != "blogs")
        .map(|permission| permission.slug)
        .collect::<BTreeSet<String>>();
    rbac::set_role_permissions(admin_role.id, &without_blogs).await?;
    db::table("website_settings")
        .filter(col("setting_key").eq("rbac_blog_seed_version"))
        .delete()
        .await?;

    rbac::seed_defaults().await?;
    let upgraded = rbac::role_permissions(admin_role.id)
        .await?
        .into_iter()
        .map(|permission| permission.slug)
        .collect::<BTreeSet<String>>();
    assert!(upgraded.contains("blogs.view"));

    let mut customized = upgraded;
    customized.remove("blogs.view");
    rbac::set_role_permissions(admin_role.id, &customized).await?;
    rbac::seed_defaults().await?;
    let after_customization = rbac::role_permissions(admin_role.id)
        .await?
        .into_iter()
        .map(|permission| permission.slug)
        .collect::<BTreeSet<String>>();
    assert!(!after_customization.contains("blogs.view"));
    Ok(())
}
