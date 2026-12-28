use laravel::auth::Auth;
use laravel::http::{Next, Redirect, Request, Response, middleware};

use crate::models::User;

/// Allows only accounts explicitly marked as administrators.
#[middleware]
pub async fn ensure_admin(
    auth: Auth<User>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let allowed = auth.user().await?.is_some_and(|user| user.is_admin);
    laravel::abort_unless(allowed, 403)?;

    Ok(next.run(request).await)
}

/// Redirect authenticated administrators away from the login page while allowing
/// guests and non-administrator accounts to authenticate again.
#[middleware]
pub async fn redirect_admin_if_authenticated(
    auth: Auth<User>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if auth.user().await?.is_some_and(|user| user.is_admin) {
        return Ok(Response::new(Redirect::to("/admin")));
    }

    Ok(next.run(request).await)
}
