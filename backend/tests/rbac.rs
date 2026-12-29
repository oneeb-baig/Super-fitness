use std::collections::{BTreeMap, BTreeSet};

use laravel::db::{self, values};
use laravel::hash;
use laravel::testing::prelude::*;

use app::models::{Product, User};
use app::rbac;

#[derive(db::FromRow)]
struct AuditEvent {
    metadata: Option<String>,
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

async fn make_member(app: &Application, email: &str) -> laravel::Result<User> {
    let password = app
        .scope(async || hash::make("secret-password").await)
        .await?;
    let id = db::table("users")
        .insert_get_id(
            values! {
                name: email.to_owned(),
                email: email.to_owned(),
                password: password,
                is_admin: false,
                role: "customer".to_owned(),
                account_status: "active".to_owned(),
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await?;
    User::find_or_fail(id).await
}

async fn seed_product() -> laravel::Result<(i64, i64, i64, i64)> {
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
                name: "RBAC condition",
                slug: "rbac-condition",
                sort_order: 1,
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await?;
    let product_id = db::table("products")
        .insert_get_id(
            values! {
                sku: "RBAC-1",
                slug: "rbac-product",
                name: "RBAC product",
                category_id: category_id,
                brand_id: brand_id,
                condition_id: condition_id,
                price_minor: 10_000,
                price_type: "fixed",
                currency: "USD",
                stock_quantity: 1,
                stock_status: "in_stock",
                availability: "available",
                featured: false,
                specifications: db::Json(BTreeMap::<String, String>::new()),
                seo_title: "Existing SEO",
                status: "draft",
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await?;
    Ok((category_id, brand_id, condition_id, product_id))
}

#[laravel::test]
async fn all_four_roles_have_their_intended_granular_access(
    app: Application,
) -> laravel::Result<()> {
    seed(&app).await?;
    let super_admin = make_user(&app, "super@example.com", "super_admin").await?;
    let admin = make_user(&app, "admin@example.com", "admin").await?;
    let moderator = make_user(&app, "moderator@example.com", "moderator").await?;
    let product_manager = make_user(&app, "manager@example.com", "product_manager").await?;

    app.get("/admin/products")
        .acting_as(&super_admin)
        .await
        .assert_ok();
    app.get("/admin/roles")
        .acting_as(&super_admin)
        .await
        .assert_ok();
    app.get("/admin/products")
        .acting_as(&admin)
        .await
        .assert_ok();
    app.get("/admin/roles/create")
        .acting_as(&admin)
        .await
        .assert_forbidden();
    app.get("/admin/pages")
        .acting_as(&moderator)
        .await
        .assert_ok();
    app.get("/admin/products")
        .acting_as(&moderator)
        .await
        .assert_forbidden();
    app.get("/admin/products")
        .acting_as(&product_manager)
        .await
        .assert_ok();
    app.get("/admin/pages")
        .acting_as(&product_manager)
        .await
        .assert_forbidden();

    db::table("roles")
        .filter(laravel::db::col("slug").eq("admin"))
        .update(values! { is_system: false, is_protected: false })
        .await?;
    db::table("permissions")
        .filter(laravel::db::col("slug").eq("security.manage"))
        .update(values! { module: "general".to_owned(), is_protected: false })
        .await?;
    rbac::seed_defaults().await?;
    assert!(
        rbac::role_by_slug("admin")
            .await?
            .is_some_and(|role| role.is_system && role.is_protected)
    );
    assert!(rbac::permissions().await?.into_iter().any(|permission| {
        permission.slug == "security.manage"
            && permission.module == "settings"
            && permission.is_protected
    }));

    rbac::set_user_permission_overrides(
        super_admin.id,
        &BTreeSet::new(),
        &BTreeSet::from(["security.manage".to_owned()]),
    )
    .await?;
    assert!(rbac::has_permission(&super_admin, "security.manage").await?);
    Ok(())
}

#[laravel::test]
async fn guests_and_authenticated_users_without_permissions_are_rejected(
    app: Application,
) -> laravel::Result<()> {
    seed(&app).await?;
    let member = make_member(&app, "member@example.com").await?;

    app.get("/admin/products")
        .header("accept", "application/json")
        .await
        .assert_status(401);
    app.get("/admin/products")
        .acting_as(&member)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn individual_allow_and_deny_overrides_change_effective_access(
    app: Application,
) -> laravel::Result<()> {
    seed(&app).await?;
    let moderator = make_user(&app, "moderator@example.com", "moderator").await?;
    rbac::set_user_permission_overrides(
        moderator.id,
        &BTreeSet::from(["products.view".to_owned()]),
        &BTreeSet::from(["pages.view".to_owned()]),
    )
    .await?;

    let effective = rbac::effective_permissions(&moderator).await?;
    assert!(effective.contains("products.view"));
    assert!(!effective.contains("pages.view"));
    app.get("/admin/products")
        .acting_as(&moderator)
        .await
        .assert_ok();
    app.get("/admin/pages")
        .acting_as(&moderator)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn suspended_account_loses_an_existing_cms_session(app: Application) -> laravel::Result<()> {
    seed(&app).await?;
    let moderator = make_user(&app, "moderator@example.com", "moderator").await?;
    let guest = app.get("/login").await;
    guest.assert_ok();
    let xsrf = guest
        .session("_token")
        .and_then(|value| value.as_str())
        .expect("login page should have a CSRF token")
        .to_owned();
    let login = app
        .post("/login")
        .with_cookies_from(&guest)
        .header("x-csrf-token", &xsrf)
        .form(json!({
            "email": "moderator@example.com",
            "password": "secret-password"
        }))
        .await;
    login.assert_redirect();

    db::table("users")
        .filter(laravel::db::col("id").eq(moderator.id))
        .update(values! { account_status: "suspended".to_owned() })
        .await?;
    app.get("/admin/pages")
        .with_cookies_from(&login)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn admin_cannot_modify_super_admin_and_users_cannot_promote_themselves(
    app: Application,
) -> laravel::Result<()> {
    seed(&app).await?;
    let super_admin = make_user(&app, "super@example.com", "super_admin").await?;
    let admin = make_user(&app, "admin@example.com", "admin").await?;

    app.post(format!("/admin/users/{}/update", admin.id))
        .acting_as(&admin)
        .form(json!({
            "_method": "PUT",
            "name": "Admin profile",
            "email": "admin@example.com",
            "account_status": "active",
            "role": "admin"
        }))
        .await
        .assert_redirect();

    app.post(format!("/admin/users/{}/update", super_admin.id))
        .acting_as(&admin)
        .form(json!({
            "_method": "PUT",
            "name": "Changed",
            "email": "super@example.com",
            "account_status": "active",
            "role": "admin"
        }))
        .await
        .assert_forbidden();

    app.post(format!("/admin/users/{}/update", super_admin.id))
        .acting_as(&super_admin)
        .form(json!({
            "_method": "PUT",
            "name": "Changed",
            "email": "super@example.com",
            "account_status": "active",
            "role": "admin"
        }))
        .await
        .assert_forbidden();
    assert!(rbac::is_super_admin(&User::find_or_fail(super_admin.id).await?).await?);
    Ok(())
}

#[laravel::test]
async fn last_active_super_admin_cannot_be_suspended(app: Application) -> laravel::Result<()> {
    seed(&app).await?;
    let super_admin = make_user(&app, "super@example.com", "super_admin").await?;
    assert_eq!(rbac::active_super_admin_count().await?, 1);

    app.post(format!("/admin/users/{}/suspend", super_admin.id))
        .acting_as(&super_admin)
        .await
        .assert_forbidden();
    assert_eq!(rbac::active_super_admin_count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn product_manager_can_edit_without_seo_or_publish_permission(
    app: Application,
) -> laravel::Result<()> {
    seed(&app).await?;
    let manager = make_user(&app, "manager@example.com", "product_manager").await?;
    let (category_id, brand_id, condition_id, product_id) = seed_product().await?;

    app.get(format!("/admin/products/{product_id}/edit"))
        .acting_as(&manager)
        .await
        .assert_ok();
    app.post(format!("/admin/products/{product_id}/update"))
        .acting_as(&manager)
        .form(json!({
            "_method": "PUT",
            "sku": "RBAC-1",
            "slug": "rbac-product",
            "name": "Updated by manager",
            "category_id": category_id,
            "brand_id": brand_id,
            "condition_id": condition_id,
            "price_type": "fixed",
            "price": "100.00",
            "currency": "USD",
            "stock_quantity": 1,
            "stock_status": "in_stock",
            "availability": "available",
            "status": "draft"
        }))
        .await
        .assert_redirect();

    let product = Product::find_or_fail(product_id).await?;
    assert_eq!(product.name, "Updated by manager");
    assert_eq!(product.seo_title.as_deref(), Some("Existing SEO"));
    Ok(())
}

#[laravel::test]
async fn moderator_can_edit_page_details_but_cannot_publish(
    app: Application,
) -> laravel::Result<()> {
    seed(&app).await?;
    let moderator = make_user(&app, "moderator@example.com", "moderator").await?;
    let page_id = db::table("pages")
        .insert_get_id(
            values! {
                title: "About",
                slug: "about",
                body: "Original",
                status: "draft",
                template_id: "default",
                schema_version: 1,
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await?;

    app.post(format!("/admin/pages/{page_id}/update"))
        .acting_as(&moderator)
        .form(json!({
            "_method": "PUT",
            "title": "About us",
            "slug": "about",
            "template_id": "default",
            "status": "draft",
            "body": "Updated"
        }))
        .await
        .assert_redirect();
    app.post(format!("/admin/pages/{page_id}/update"))
        .acting_as(&moderator)
        .form(json!({
            "_method": "PUT",
            "title": "About us",
            "slug": "about",
            "template_id": "default",
            "status": "published",
            "body": "Updated"
        }))
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn protected_individual_grants_cannot_be_added_to_lower_role_users(
    app: Application,
) -> laravel::Result<()> {
    seed(&app).await?;
    let super_admin = make_user(&app, "super@example.com", "super_admin").await?;

    app.post("/admin/users")
        .acting_as(&super_admin)
        .form(json!({
            "name": "Lower role",
            "email": "lower-role@example.com",
            "password": "secret-password",
            "account_status": "active",
            "role": "moderator",
            "allow_permissions[security.manage]": "1"
        }))
        .await
        .assert_forbidden();
    assert_eq!(
        db::table("users")
            .filter(laravel::db::col("email").eq("lower-role@example.com"))
            .count()
            .await?,
        0
    );
    Ok(())
}

#[laravel::test]
async fn management_screens_and_audit_export_render_for_super_admin(
    app: Application,
) -> laravel::Result<()> {
    seed(&app).await?;
    let super_admin = make_user(&app, "super@example.com", "super_admin").await?;

    for path in ["/admin/users/create", "/admin/roles/create", "/admin/audit"] {
        app.get(path).acting_as(&super_admin).await.assert_ok();
    }
    app.get(format!("/admin/users/{}/edit", super_admin.id))
        .acting_as(&super_admin)
        .await
        .assert_ok()
        .assert_see("Effective permissions");
    let role = rbac::role_by_slug("super_admin")
        .await?
        .expect("seeded Super Admin role");
    app.get(format!("/admin/roles/{}/edit", role.id))
        .acting_as(&super_admin)
        .await
        .assert_ok()
        .assert_see("Permission grants");
    app.get("/admin/audit/export")
        .acting_as(&super_admin)
        .await
        .assert_ok()
        .assert_header("content-type", "text/csv; charset=utf-8");
    Ok(())
}

#[laravel::test]
async fn user_creation_and_permission_changes_are_audited_without_secrets(
    app: Application,
) -> laravel::Result<()> {
    seed(&app).await?;
    let super_admin = make_user(&app, "super@example.com", "super_admin").await?;

    app.post("/admin/users")
        .acting_as(&super_admin)
        .form(json!({
            "name": "Moderator One",
            "email": "moderator-one@example.com",
            "password": "secret-password",
            "account_status": "active",
            "role": "moderator"
        }))
        .await
        .assert_redirect();

    let events: Vec<AuditEvent> = db::table("audit_logs")
        .filter(laravel::db::col("action").eq("user.created"))
        .get()
        .await?;
    assert_eq!(events.len(), 1);
    let metadata = events[0].metadata.clone().unwrap_or_default();
    assert!(!metadata.contains("secret-password"));
    assert!(!metadata.contains("password"));

    app.post("/admin/brands")
        .acting_as(&super_admin)
        .form(json!({ "name": "Audit Brand", "slug": "audit-brand" }))
        .await
        .assert_redirect();
    let authorized: Vec<AuditEvent> = db::table("audit_logs")
        .filter(laravel::db::col("action").eq("cms.authorized"))
        .get()
        .await?;
    assert!(authorized.iter().any(|event| {
        event
            .metadata
            .as_deref()
            .is_some_and(|metadata| metadata.contains("/admin/brands"))
    }));
    Ok(())
}
