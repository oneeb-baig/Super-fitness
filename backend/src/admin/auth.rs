use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::prelude::*;
use laravel::rate_limit::Limit;
use laravel::validation::invalid;
use laravel::view::View;

use crate::admin::dashboard;
use crate::models::User;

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

    if !user.is_admin {
        auth.logout().await?;
        invalid!(email => "This account does not have administrator access.");
    }

    Ok(Redirect::intended(dashboard::show, ()))
}

pub async fn logout(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;
    Ok(Redirect::to("/login"))
}
