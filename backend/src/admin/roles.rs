use std::collections::{BTreeMap, BTreeSet};

use laravel::auth::Auth;
use laravel::db::{self, col};
use laravel::model::__serde::Serialize;
use laravel::prelude::*;
use laravel::view::View;

use crate::models::User;
use crate::rbac::{self, PermissionChoice, RoleRecord};

#[laravel::input]
#[validate(authenticated)]
pub struct RoleInput {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(max_length(100))]
    slug: Option<String>,
    #[validate(max_length(2000))]
    description: Option<String>,
    #[serde(default)]
    permissions: BTreeMap<String, String>,
}

#[derive(Serialize)]
#[serde(crate = "::laravel::model::__serde")]
struct RoleView {
    id: i64,
    name: String,
    slug: String,
    description: Option<String>,
    is_system: bool,
    is_protected: bool,
    user_count: usize,
    permission_labels: Vec<String>,
}

#[derive(Serialize)]
#[serde(crate = "::laravel::model::__serde")]
struct PermissionGroup {
    module: String,
    permissions: Vec<PermissionChoice>,
}

pub async fn index(auth: Auth<User>) -> laravel::Result<View> {
    let actor = auth.user().await?.or_abort(401)?;
    let mut roles = Vec::new();
    for role in rbac::roles().await? {
        let user_count = db::table("user_roles")
            .filter(col("role_id").eq(role.id))
            .count()
            .await? as usize;
        let permission_labels = rbac::role_permissions(role.id)
            .await?
            .iter()
            .map(|permission| rbac::permission_label(&permission.slug))
            .collect();
        roles.push(RoleView {
            id: role.id,
            name: role.name,
            slug: role.slug,
            description: role.description,
            is_system: role.is_system,
            is_protected: role.is_protected,
            user_count,
            permission_labels,
        });
    }
    Ok(view(
        "admin.roles.index",
        data! {
            page => "roles",
            roles,
            can_manage_roles => rbac::has_permission(&actor, "roles.edit").await? || rbac::has_permission(&actor, "roles.create").await?,
            actor_is_super => rbac::is_super_admin(&actor).await?,
        },
    ))
}

pub async fn create(auth: Auth<User>) -> laravel::Result<View> {
    let actor = auth.user().await?.or_abort(401)?;
    ensure_super_admin(&actor).await?;
    role_form(None).await
}

pub async fn store(auth: Auth<User>, Valid(form): Valid<RoleInput>) -> laravel::Result<Redirect> {
    let actor = auth.user().await?.or_abort(401)?;
    ensure_super_admin(&actor).await?;
    let slug = resolve_slug(form.slug.as_deref(), &form.name);
    if slug.is_empty() {
        return Err(laravel::abort_with(422, "Enter a role name or slug."));
    }
    ensure_unique_slug(&slug, None).await?;
    let permissions = validate_permissions(&slug, selected_slugs(&form.permissions)).await?;
    db::transaction(async |_tx| {
        let role_id = db::table("roles")
            .insert_get_id(
                db::values! {
                    name: form.name.clone(),
                    slug: slug.clone(),
                    description: form.description.clone(),
                    is_system: false,
                    is_protected: false,
                    created_at: laravel::now(),
                    updated_at: laravel::now(),
                },
                "id",
            )
            .await?;
        rbac::set_role_permissions(role_id, &permissions).await?;
        audit_role(&actor, role_id, &slug, "role.created", &permissions).await?;
        Ok(())
    })
    .await?;
    Ok(Redirect::to("/admin/roles").with("status", "Role created."))
}

pub async fn edit(Params(id): Params<i64>, auth: Auth<User>) -> laravel::Result<View> {
    let actor = auth.user().await?.or_abort(401)?;
    ensure_super_admin(&actor).await?;
    let role = role_or_fail(id).await?;
    role_form(Some(role)).await
}

pub async fn update(
    Params(id): Params<i64>,
    auth: Auth<User>,
    Valid(form): Valid<RoleInput>,
) -> laravel::Result<Redirect> {
    let actor = auth.user().await?.or_abort(401)?;
    ensure_super_admin(&actor).await?;
    let role = role_or_fail(id).await?;
    if form.slug.as_deref().is_some_and(|slug| slug != role.slug) {
        return Err(laravel::abort_with(
            422,
            "A role slug cannot be changed after creation.",
        ));
    }
    let permissions = validate_permissions(&role.slug, selected_slugs(&form.permissions)).await?;
    db::transaction(async |_tx| {
        db::table("roles")
            .filter(col("id").eq(id))
            .update(db::values! {
                name: form.name.clone(),
                description: form.description.clone(),
                updated_at: laravel::now(),
            })
            .await?;
        rbac::set_role_permissions(id, &permissions).await?;
        audit_role(
            &actor,
            id,
            &role.slug,
            "role.permissions_updated",
            &permissions,
        )
        .await?;
        Ok(())
    })
    .await?;
    Ok(Redirect::to("/admin/roles").with("status", "Role permissions updated."))
}

pub async fn destroy(Params(id): Params<i64>, auth: Auth<User>) -> laravel::Result<Redirect> {
    let actor = auth.user().await?.or_abort(401)?;
    ensure_super_admin(&actor).await?;
    let role = role_or_fail(id).await?;
    if role.is_system || role.is_protected {
        return Err(laravel::abort_with(
            403,
            "Protected system roles cannot be deleted.",
        ));
    }
    let assigned = db::table("user_roles")
        .filter(col("role_id").eq(id))
        .count()
        .await?;
    if assigned > 0 {
        return Err(laravel::abort_with(
            422,
            "Reassign users before deleting this role.",
        ));
    }
    db::transaction(async |_tx| {
        db::table("role_permissions")
            .filter(col("role_id").eq(id))
            .delete()
            .await?;
        db::table("roles").filter(col("id").eq(id)).delete().await?;
        audit_role(&actor, id, &role.slug, "role.deleted", &BTreeSet::new()).await?;
        Ok(())
    })
    .await?;
    Ok(Redirect::to("/admin/roles").with("status", "Role deleted."))
}

async fn role_form(role: Option<RoleRecord>) -> laravel::Result<View> {
    let granted = match role.as_ref() {
        Some(role) => rbac::role_permissions(role.id)
            .await?
            .into_iter()
            .map(|permission| permission.slug)
            .collect(),
        None => BTreeSet::new(),
    };
    let choices = rbac::permission_choices(&granted, &BTreeSet::new(), &BTreeSet::new()).await?;
    let mut grouped: BTreeMap<String, Vec<PermissionChoice>> = BTreeMap::new();
    for choice in choices {
        grouped
            .entry(choice.module.clone())
            .or_default()
            .push(choice);
    }
    let permission_groups = grouped
        .into_iter()
        .map(|(module, permissions)| PermissionGroup {
            module,
            permissions,
        })
        .collect::<Vec<_>>();
    Ok(view(
        "admin.roles.form",
        data! { page => "roles", role, permission_groups },
    ))
}

async fn role_or_fail(id: i64) -> laravel::Result<RoleRecord> {
    let role: Option<RoleRecord> = db::table("roles").filter(col("id").eq(id)).first().await?;
    role.or_abort(404)
}

async fn ensure_super_admin(actor: &User) -> laravel::Result<()> {
    if rbac::is_super_admin(actor).await? {
        Ok(())
    } else {
        Err(laravel::abort_with(
            403,
            "Only a Super Admin can manage roles and permissions.",
        ))
    }
}

fn selected_slugs(values: &BTreeMap<String, String>) -> BTreeSet<String> {
    values
        .iter()
        .filter(|(_, value)| matches!(value.as_str(), "1" | "true" | "on" | "yes"))
        .map(|(slug, _)| slug.clone())
        .collect()
}

async fn validate_permissions(
    role_slug: &str,
    selected: BTreeSet<String>,
) -> laravel::Result<BTreeSet<String>> {
    for slug in &selected {
        let Some(definition) = rbac::permission_definition(slug) else {
            return Err(laravel::abort_with(
                422,
                "Unknown permission in the submitted role grants.",
            ));
        };
        if definition.protected && role_slug != "super_admin" {
            return Err(laravel::abort_with(
                403,
                "Protected permissions can only be granted to the Super Admin role.",
            ));
        }
    }
    if role_slug == "super_admin" {
        let all = rbac::PERMISSIONS
            .iter()
            .map(|permission| permission.slug.to_owned())
            .collect::<BTreeSet<_>>();
        if selected != all {
            return Err(laravel::abort_with(
                422,
                "The Super Admin role must retain every permission.",
            ));
        }
    }
    Ok(selected)
}

async fn ensure_unique_slug(slug: &str, ignore: Option<i64>) -> laravel::Result<()> {
    let matches: Vec<RoleRecord> = db::table("roles")
        .filter(col("slug").eq(slug))
        .get()
        .await?;
    if matches.iter().any(|role| Some(role.id) != ignore) {
        return Err(laravel::abort_with(
            422,
            "This role slug is already in use.",
        ));
    }
    Ok(())
}

fn resolve_slug(slug: Option<&str>, name: &str) -> String {
    let source = slug
        .filter(|value| !value.trim().is_empty())
        .unwrap_or(name);
    let mut output = String::new();
    let mut separator = false;
    for character in source.chars() {
        if character.is_ascii_alphanumeric() {
            if separator && !output.is_empty() {
                output.push('-');
            }
            separator = false;
            output.push(character.to_ascii_lowercase());
        } else {
            separator = true;
        }
    }
    output
}

async fn audit_role(
    actor: &User,
    role_id: i64,
    role_slug: &str,
    action: &str,
    permissions: &BTreeSet<String>,
) -> laravel::Result<()> {
    rbac::audit(
        Some(actor.id),
        "role",
        Some(role_id.to_string()),
        action,
        BTreeMap::from([
            ("role".to_owned(), role_slug.to_owned()),
            (
                "permissions".to_owned(),
                permissions.iter().cloned().collect::<Vec<_>>().join(","),
            ),
        ]),
        true,
    )
    .await
}
