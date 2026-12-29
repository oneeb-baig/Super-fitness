use std::collections::BTreeMap;

use laravel::auth::Auth;
use laravel::http::{Next, Redirect, Request, Response, middleware};

use crate::models::User;
use crate::rbac;

/// Require an authenticated, active user with a specific effective permission.
/// The same service is available to future AI/MCP authorization entry points.
#[middleware]
pub async fn ensure_permission(
    auth: Auth<User>,
    request: Request,
    next: Next,
    permission: &'static str,
) -> laravel::Result<Response> {
    let Some(user) = auth.user().await? else {
        return Err(laravel::abort_with(401, "Unauthenticated."));
    };
    let permissions = rbac::effective_permissions(&user).await?;
    let allowed = user.account_status == "active" && permissions.contains(permission);

    if !allowed {
        let mut metadata = BTreeMap::new();
        metadata.insert("method".to_owned(), request.method().to_string());
        metadata.insert("path".to_owned(), request.path().to_owned());
        metadata.insert("permission".to_owned(), permission.to_owned());
        let _ = rbac::audit(
            Some(user.id),
            "request",
            Some(request.path().to_owned()),
            "authorization.denied",
            metadata,
            false,
        )
        .await;
        return Err(laravel::abort_with(
            403,
            format!("Missing required permission: {permission}"),
        ));
    }

    // Make the same effective permissions available to every CMS template in
    // this request. Templates use these only for presentation; middleware remains
    // the authority for direct URL and form access.
    laravel::view::share("permissions", rbac::permission_map(&permissions));
    laravel::view::share("current_user", user.clone());
    let current_role = rbac::user_roles(user.id)
        .await?
        .into_iter()
        .next()
        .map(|role| role.name)
        .unwrap_or_else(|| user.role.clone());
    laravel::view::share("current_role", current_role);

    let method = request.method().to_string();
    let path = request.path().to_owned();
    let response = next.run(request).await;
    if matches!(method.as_str(), "POST" | "PUT" | "PATCH" | "DELETE")
        && (response.status().is_success() || response.status().is_redirection())
    {
        let mut metadata = BTreeMap::new();
        metadata.insert("method".to_owned(), method);
        metadata.insert("path".to_owned(), path.clone());
        metadata.insert("permission".to_owned(), permission.to_owned());
        let _ = rbac::audit(
            Some(user.id),
            "request",
            Some(path),
            "cms.authorized",
            metadata,
            true,
        )
        .await;
    }
    Ok(response)
}

/// Legacy entry point for code that only needs to know whether a user can enter
/// the CMS. Granular routes use `ensure_permission` instead.
#[middleware]
pub async fn ensure_admin(
    auth: Auth<User>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let Some(user) = auth.user().await? else {
        return Err(laravel::abort_with(401, "Unauthenticated."));
    };
    laravel::abort_unless(rbac::can_access_cms(&user).await?, 403)?;
    Ok(next.run(request).await)
}

/// Redirect authenticated CMS users away from the login page while allowing
/// guests and suspended/non-CMS accounts to authenticate again.
#[middleware]
pub async fn redirect_admin_if_authenticated(
    auth: Auth<User>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if let Some(user) = auth.user().await?
        && rbac::can_access_cms(&user).await?
    {
        return Ok(Response::new(Redirect::to("/admin")));
    }

    Ok(next.run(request).await)
}
