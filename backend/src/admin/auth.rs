use std::collections::{BTreeMap, BTreeSet};

use laravel::auth::Auth;
use laravel::db::{self, col};
use laravel::hash::Password;
use laravel::prelude::*;
use laravel::rate_limit::Limit;
use laravel::validation::invalid;
use laravel::view::View;

use crate::models::User;
use crate::rbac;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn show_login() -> View {
    view("auth.login", ())
}

pub async fn login(auth: Auth<User>, Valid(form): Valid<Login>) -> laravel::Result<Redirect> {
    let user = auth
        .attempt(&form.email, &form.password)
        .remember(form.remember)
        .throttle(Limit::per_minute(5))
        .await?;
    let permissions = rbac::effective_permissions(&user).await?;

    if user.account_status != "active" || permissions.is_empty() {
        auth.logout().await?;
        invalid!(email => "This account does not have active CMS access.");
    }

    db::table("users")
        .filter(col("id").eq(user.id))
        .update(db::values! { last_login_at: laravel::now() })
        .await?;
    rbac::audit(
        Some(user.id),
        "user",
        Some(user.id.to_string()),
        "auth.login",
        BTreeMap::new(),
        true,
    )
    .await?;

    Ok(Redirect::to(landing_path(&permissions)))
}

fn landing_path(permissions: &BTreeSet<String>) -> &'static str {
    if permissions.contains("dashboard.view") {
        "/admin"
    } else if permissions.contains("products.view") {
        "/admin/products"
    } else if permissions.contains("pages.view") {
        "/admin/pages"
    } else if permissions.contains("orders.view") {
        "/admin/orders"
    } else if permissions.contains("media.view") {
        "/admin/media"
    } else if permissions.contains("users.view") {
        "/admin/users"
    } else if permissions.contains("settings.view") {
        "/admin/settings"
    } else if permissions.contains("products.create") {
        "/admin/products/create"
    } else if permissions.contains("pages.create") {
        "/admin/pages/create"
    } else {
        "/admin"
    }
}

pub async fn logout(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;
    Ok(Redirect::to("/login"))
}
