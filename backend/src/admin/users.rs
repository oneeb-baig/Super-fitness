use std::collections::{BTreeMap, BTreeSet};

use laravel::auth::Auth;
use laravel::db::{self, col};
use laravel::hash::Password;
use laravel::model::__serde::Serialize;
use laravel::prelude::*;
use laravel::view::View;

use crate::models::User;
use crate::rbac::{self, PermissionRecord, RoleRecord, UserPermissionRecord};

#[laravel::input]
#[validate(authenticated)]
pub struct CreateUserInput {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(254))]
    email: String,
    #[validate(required, min_length(8))]
    password: Password,
    #[validate(required, one_of(["active", "suspended"]))]
    account_status: String,
    #[validate(required)]
    role: String,
    #[serde(default)]
    allow_permissions: BTreeMap<String, String>,
    #[serde(default)]
    deny_permissions: BTreeMap<String, String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateUserInput {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(254))]
    email: String,
    #[serde(default)]
    #[validate(min_length(8))]
    password: Option<Password>,
    #[validate(required, one_of(["active", "suspended"]))]
    account_status: String,
    #[validate(required)]
    role: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct PermissionOverrideInput {
    #[serde(default)]
    allow_permissions: BTreeMap<String, String>,
    #[serde(default)]
    deny_permissions: BTreeMap<String, String>,
}

#[derive(Serialize)]
#[serde(crate = "::laravel::model::__serde")]
pub struct UserView {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub is_admin: bool,
    pub role: String,
    pub account_status: String,
    pub is_super_admin: bool,
    pub last_login_at: Option<laravel::time::Timestamp>,
    pub created_at: laravel::time::Timestamp,
    pub roles: Vec<RoleRecord>,
    pub role_permissions: Vec<PermissionRecord>,
    pub overrides: Vec<UserPermissionRecord>,
    pub effective_permissions: Vec<String>,
}

async fn user_view(user: &User) -> laravel::Result<UserView> {
    let roles = rbac::user_roles(user.id).await?;
    let mut role_permissions: Vec<PermissionRecord> = Vec::new();
    let mut permission_ids = BTreeSet::new();
    for role in &roles {
        for permission in rbac::role_permissions(role.id).await? {
            if permission_ids.insert(permission.id) {
                role_permissions.push(permission);
            }
        }
    }
    let overrides = rbac::user_permission_overrides(user.id).await?;
    let effective_permissions = rbac::effective_permissions(user)
        .await?
        .into_iter()
        .collect();

    Ok(UserView {
        id: user.id,
        name: user.name.clone(),
        email: user.email.clone(),
        is_admin: user.is_admin,
        role: user.role.clone(),
        account_status: user.account_status.clone(),
        is_super_admin: rbac::is_super_admin(user).await?,
        last_login_at: user.last_login_at,
        created_at: user.created_at,
        roles,
        role_permissions,
        overrides,
        effective_permissions,
    })
}

pub async fn index(auth: Auth<User>) -> laravel::Result<View> {
    let actor = auth.user().await?.or_abort(401)?;
    let accounts = User::query().order_by(User::id.asc()).get().await?;
    let mut users = Vec::with_capacity(accounts.len());
    for account in &accounts {
        users.push(user_view(account).await?);
    }
    Ok(view(
        "admin.users.index",
        data! {
            page => "users",
            users,
            actor_is_super => rbac::is_super_admin(&actor).await?,
        },
    ))
}

pub async fn create(auth: Auth<User>) -> laravel::Result<View> {
    let actor = auth.user().await?.or_abort(401)?;
    user_form(None, &actor).await
}

pub async fn store(
    auth: Auth<User>,
    Valid(form): Valid<CreateUserInput>,
) -> laravel::Result<Redirect> {
    let actor = auth.user().await?.or_abort(401)?;
    ensure_role_assignment(&actor, None, &form.role).await?;
    let (allow, deny) = permission_overrides(
        &actor,
        &form.allow_permissions,
        &form.deny_permissions,
        None,
    )
    .await?;
    if form.role != "super_admin"
        && allow.iter().any(|slug| {
            rbac::permission_definition(slug).is_some_and(|definition| definition.protected)
        })
    {
        return Err(laravel::abort_with(
            403,
            "Protected permissions can only be granted to Super Admin accounts.",
        ));
    }
    ensure_email_available(&form.email, None).await?;

    let password_hash = laravel::hash::make(&form.password).await?;
    db::transaction(async |_tx| {
        let user_id = db::table("users")
            .insert_get_id(
                db::values! {
                    name: form.name.clone(),
                    email: form.email.clone(),
                    password: password_hash.as_str().to_owned(),
                    role: form.role.clone(),
                    is_admin: true,
                    account_status: form.account_status.clone(),
                    created_at: laravel::now(),
                    updated_at: laravel::now(),
                },
                "id",
            )
            .await?;
        rbac::assign_role_direct(user_id, &form.role).await?;
        if !allow.is_empty() || !deny.is_empty() {
            rbac::set_user_permission_overrides(user_id, &allow, &deny).await?;
        }
        audit_user(&actor, user_id, "user.created", &form.role).await?;
        Ok(())
    })
    .await?;

    Ok(Redirect::to("/admin/users").with("status", "User created."))
}

pub async fn edit(Params(id): Params<i64>, auth: Auth<User>) -> laravel::Result<View> {
    let actor = auth.user().await?.or_abort(401)?;
    let account = User::find_or_fail(id).await?;
    ensure_target_access(&actor, &account).await?;
    user_form(Some(account), &actor).await
}

pub async fn update(
    Params(id): Params<i64>,
    auth: Auth<User>,
    Valid(form): Valid<UpdateUserInput>,
) -> laravel::Result<Redirect> {
    let actor = auth.user().await?.or_abort(401)?;
    let account = User::find_or_fail(id).await?;
    ensure_target_access(&actor, &account).await?;
    ensure_role_assignment(&actor, Some(&account), &form.role).await?;
    ensure_self_role_unchanged(&actor, &account, &form.role).await?;
    ensure_self_status_unchanged(&actor, &account, &form.account_status)?;
    ensure_last_super_admin(&account, &form.role, &form.account_status).await?;
    ensure_email_available(&form.email, Some(id)).await?;

    let password_hash = match form.password.as_ref() {
        Some(password) => Some(laravel::hash::make(password).await?),
        None => None,
    };
    db::transaction(async |_tx| {
        if let Some(password_hash) = password_hash.as_ref() {
            db::table("users")
                .filter(col("id").eq(id))
                .update(db::values! {
                    name: form.name.clone(),
                    email: form.email.clone(),
                    password: password_hash.as_str().to_owned(),
                    account_status: form.account_status.clone(),
                    updated_at: laravel::now(),
                })
                .await?;
        } else {
            db::table("users")
                .filter(col("id").eq(id))
                .update(db::values! {
                    name: form.name.clone(),
                    email: form.email.clone(),
                    account_status: form.account_status.clone(),
                    updated_at: laravel::now(),
                })
                .await?;
        }
        rbac::assign_role_direct(id, &form.role).await?;
        if form.account_status == "suspended" {
            db::table("sessions")
                .filter(col("user_id").eq(id))
                .delete()
                .await?;
        }
        audit_user(&actor, id, "user.updated", &form.role).await?;
        Ok(())
    })
    .await?;

    Ok(Redirect::to("/admin/users").with("status", "User updated."))
}

pub async fn suspend(Params(id): Params<i64>, auth: Auth<User>) -> laravel::Result<Redirect> {
    change_account_status(id, &auth, "suspended").await
}

pub async fn reactivate(Params(id): Params<i64>, auth: Auth<User>) -> laravel::Result<Redirect> {
    change_account_status(id, &auth, "active").await
}

async fn change_account_status(
    id: i64,
    auth: &Auth<User>,
    status: &str,
) -> laravel::Result<Redirect> {
    let actor = auth.user().await?.or_abort(401)?;
    let account = User::find_or_fail(id).await?;
    ensure_target_access(&actor, &account).await?;
    if actor.id == id && status == "suspended" {
        return Err(laravel::abort_with(
            403,
            "You cannot suspend your own account.",
        ));
    }
    ensure_last_super_admin(&account, &account.role, status).await?;
    db::transaction(async |_tx| {
        db::table("users")
            .filter(col("id").eq(id))
            .update(db::values! { account_status: status.to_owned(), updated_at: laravel::now() })
            .await?;
        if status == "suspended" {
            db::table("sessions")
                .filter(col("user_id").eq(id))
                .delete()
                .await?;
        }
        audit_user(
            &actor,
            id,
            if status == "suspended" {
                "user.suspended"
            } else {
                "user.reactivated"
            },
            &account.role,
        )
        .await?;
        Ok(())
    })
    .await?;
    Ok(Redirect::to("/admin/users").with(
        "status",
        if status == "suspended" {
            "User suspended."
        } else {
            "User reactivated."
        },
    ))
}

pub async fn destroy(Params(id): Params<i64>, auth: Auth<User>) -> laravel::Result<Redirect> {
    let actor = auth.user().await?.or_abort(401)?;
    let account = User::find_or_fail(id).await?;
    ensure_target_access(&actor, &account).await?;
    if actor.id == id {
        return Err(laravel::abort_with(
            403,
            "You cannot delete your own account.",
        ));
    }
    if rbac::is_super_admin(&account).await?
        && account.account_status == "active"
        && rbac::active_super_admin_count().await? <= 1
    {
        return Err(laravel::abort_with(
            422,
            "The last active Super Admin cannot be deleted.",
        ));
    }
    let role = account.role.clone();
    db::transaction(async |_tx| {
        db::table("sessions")
            .filter(col("user_id").eq(id))
            .delete()
            .await?;
        db::table("user_roles")
            .filter(col("user_id").eq(id))
            .delete()
            .await?;
        db::table("user_permissions")
            .filter(col("user_id").eq(id))
            .delete()
            .await?;
        db::table("users").filter(col("id").eq(id)).delete().await?;
        audit_user(&actor, id, "user.deleted", &role).await?;
        Ok(())
    })
    .await?;
    Ok(Redirect::to("/admin/users").with("status", "User deleted."))
}

pub async fn update_permissions(
    Params(id): Params<i64>,
    auth: Auth<User>,
    Valid(form): Valid<PermissionOverrideInput>,
) -> laravel::Result<Redirect> {
    let actor = auth.user().await?.or_abort(401)?;
    rbac::authorize(&actor, "permissions.assign").await?;
    let account = User::find_or_fail(id).await?;
    ensure_target_access(&actor, &account).await?;
    let (allow, deny) = permission_overrides(
        &actor,
        &form.allow_permissions,
        &form.deny_permissions,
        Some(&account),
    )
    .await?;
    ensure_self_overrides_unchanged(&actor, &account, &allow, &deny).await?;
    db::transaction(async |_tx| {
        rbac::set_user_permission_overrides(id, &allow, &deny).await?;
        audit_user(&actor, id, "user.permissions_updated", &account.role).await?;
        Ok(())
    })
    .await?;
    Ok(Redirect::to(format!("/admin/users/{id}/edit"))
        .with("status", "Permission overrides updated."))
}

async fn user_form(account: Option<User>, actor: &User) -> laravel::Result<View> {
    let roles = rbac::role_summaries().await?;
    let (current_allow, current_deny) = match account.as_ref() {
        Some(account) => {
            let overrides = rbac::user_permission_overrides(account.id).await?;
            let allow = overrides
                .iter()
                .filter(|row| row.effect == "allow")
                .map(|row| row.slug.clone())
                .collect();
            let deny = overrides
                .iter()
                .filter(|row| row.effect == "deny")
                .map(|row| row.slug.clone())
                .collect();
            (allow, deny)
        }
        None => (BTreeSet::new(), BTreeSet::new()),
    };
    let permissions =
        rbac::permission_choices(&BTreeSet::new(), &current_allow, &current_deny).await?;
    let selected_role = account
        .as_ref()
        .map(|account| account.role.clone())
        .or_else(|| roles.first().map(|role| role.slug.clone()))
        .unwrap_or_else(|| "moderator".to_owned());
    let user = match account.as_ref() {
        Some(account) => Some(user_view(account).await?),
        None => None,
    };
    Ok(view(
        "admin.users.form",
        data! {
            page => "users",
            user,
            roles,
            permission_choices => permissions,
            selected_role,
            can_assign_permissions => rbac::has_permission(actor, "permissions.assign").await?,
            actor_is_super => rbac::is_super_admin(actor).await?,
        },
    ))
}

async fn ensure_target_access(actor: &User, account: &User) -> laravel::Result<()> {
    if !rbac::is_super_admin(actor).await? && rbac::is_super_admin(account).await? {
        return Err(laravel::abort_with(
            403,
            "Only a Super Admin can modify a Super Admin account.",
        ));
    }
    Ok(())
}

async fn ensure_role_assignment(
    actor: &User,
    account: Option<&User>,
    role_slug: &str,
) -> laravel::Result<()> {
    let role = rbac::role_by_slug(role_slug)
        .await?
        .ok_or_else(|| laravel::abort_with(422, "Select a valid role."))?;
    if let Some(account) = account
        && actor.id == account.id
        && account.role == role.slug
    {
        return Ok(());
    }
    let actor_is_super = rbac::is_super_admin(actor).await?;
    if role.slug == "super_admin" && !actor_is_super {
        return Err(laravel::abort_with(
            403,
            "Only a Super Admin can assign the Super Admin role.",
        ));
    }
    if !actor_is_super && !matches!(role.slug.as_str(), "moderator" | "product_manager") {
        return Err(laravel::abort_with(
            403,
            "Your role can only assign Moderator or Product Manager accounts.",
        ));
    }
    if role.slug != "super_admin" {
        let grants = rbac::role_permissions(role.id).await?;
        if grants.iter().any(|permission| permission.is_protected) {
            return Err(laravel::abort_with(
                403,
                "Protected permissions cannot be assigned to this role.",
            ));
        }
    }
    if let Some(account) = account
        && actor.id == account.id
        && account.role != role.slug
    {
        return Err(laravel::abort_with(
            403,
            "You cannot change your own role or promote yourself.",
        ));
    }
    Ok(())
}

async fn ensure_self_role_unchanged(
    actor: &User,
    account: &User,
    role_slug: &str,
) -> laravel::Result<()> {
    if actor.id == account.id && account.role != role_slug {
        return Err(laravel::abort_with(
            403,
            "You cannot change your own role or promote yourself.",
        ));
    }
    Ok(())
}

fn ensure_self_status_unchanged(actor: &User, account: &User, status: &str) -> laravel::Result<()> {
    if actor.id == account.id && account.account_status != status {
        return Err(laravel::abort_with(
            403,
            "You cannot suspend or reactivate your own account.",
        ));
    }
    Ok(())
}

async fn ensure_last_super_admin(
    account: &User,
    new_role: &str,
    new_status: &str,
) -> laravel::Result<()> {
    let was_super = rbac::is_super_admin(account).await?;
    let will_be_super = new_role == "super_admin";
    let will_be_active = new_status == "active";
    if was_super
        && account.account_status == "active"
        && (!will_be_super || !will_be_active)
        && rbac::active_super_admin_count().await? <= 1
    {
        return Err(laravel::abort_with(
            422,
            "The last active Super Admin cannot be demoted or suspended.",
        ));
    }
    Ok(())
}

async fn ensure_email_available(email: &str, ignore: Option<i64>) -> laravel::Result<()> {
    let matches = User::query().filter(User::email.eq(email)).get().await?;
    if matches.iter().any(|user| Some(user.id) != ignore) {
        return Err(laravel::validation::InvalidInput::new()
            .with("email", "This email address is already in use.")
            .into());
    }
    Ok(())
}

fn selected_slugs(values: &BTreeMap<String, String>) -> BTreeSet<String> {
    values
        .iter()
        .filter(|(_, value)| matches!(value.as_str(), "1" | "true" | "on" | "yes"))
        .map(|(slug, _)| slug.clone())
        .collect()
}

async fn permission_overrides(
    actor: &User,
    allow_values: &BTreeMap<String, String>,
    deny_values: &BTreeMap<String, String>,
    account: Option<&User>,
) -> laravel::Result<(BTreeSet<String>, BTreeSet<String>)> {
    let allow = selected_slugs(allow_values);
    let deny = selected_slugs(deny_values);
    if (allow.is_empty() && deny.is_empty())
        || rbac::has_permission(actor, "permissions.assign").await?
    {
        for slug in allow.iter().chain(deny.iter()) {
            if rbac::permission_definition(slug).is_none() {
                return Err(laravel::abort_with(
                    422,
                    "Unknown permission in the submitted overrides.",
                ));
            }
        }
        if allow.intersection(&deny).next().is_some() {
            return Err(laravel::abort_with(
                422,
                "A permission cannot be both allowed and denied.",
            ));
        }
        if let Some(account) = account {
            let target_is_super = rbac::is_super_admin(account).await?;
            for slug in &allow {
                if rbac::permission_definition(slug).is_some_and(|definition| definition.protected)
                    && !target_is_super
                {
                    return Err(laravel::abort_with(
                        403,
                        "Protected permissions can only be granted to Super Admin accounts.",
                    ));
                }
            }
        }
        Ok((allow, deny))
    } else {
        Err(laravel::abort_with(
            403,
            "You do not have permission to assign individual permissions.",
        ))
    }
}

async fn ensure_self_overrides_unchanged(
    actor: &User,
    account: &User,
    allow: &BTreeSet<String>,
    deny: &BTreeSet<String>,
) -> laravel::Result<()> {
    if actor.id != account.id {
        return Ok(());
    }
    let current = rbac::user_permission_overrides(account.id).await?;
    let current_allow = current
        .iter()
        .filter(|row| row.effect == "allow")
        .map(|row| row.slug.clone())
        .collect::<BTreeSet<_>>();
    let current_deny = current
        .iter()
        .filter(|row| row.effect == "deny")
        .map(|row| row.slug.clone())
        .collect::<BTreeSet<_>>();
    if current_allow != *allow || current_deny != *deny {
        return Err(laravel::abort_with(
            403,
            "You cannot change your own permission overrides.",
        ));
    }
    Ok(())
}

async fn audit_user(actor: &User, target_id: i64, action: &str, role: &str) -> laravel::Result<()> {
    rbac::audit(
        Some(actor.id),
        "user",
        Some(target_id.to_string()),
        action,
        BTreeMap::from([("role".to_owned(), role.to_owned())]),
        true,
    )
    .await
}
