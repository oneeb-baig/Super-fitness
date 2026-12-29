use std::collections::{BTreeMap, BTreeSet};

use laravel::db::{self, col};
use laravel::model::__serde::Serialize;

use crate::models::User;

#[derive(Clone, Copy, Debug)]
pub struct PermissionDefinition {
    pub slug: &'static str,
    pub module: &'static str,
    pub protected: bool,
}

const fn permission(
    slug: &'static str,
    module: &'static str,
    protected: bool,
) -> PermissionDefinition {
    PermissionDefinition {
        slug,
        module,
        protected,
    }
}

/// The fixed, application-owned permission catalog. Custom roles may use these
/// permissions, but protected permissions remain restricted to Super Admin.
pub const PERMISSIONS: &[PermissionDefinition] = &[
    permission("dashboard.view", "dashboard", false),
    permission("products.view", "products", false),
    permission("products.create", "products", false),
    permission("products.edit", "products", false),
    permission("products.delete", "products", false),
    permission("products.publish", "products", false),
    permission("categories.view", "categories", false),
    permission("categories.create", "categories", false),
    permission("categories.edit", "categories", false),
    permission("categories.delete", "categories", false),
    permission("brands.view", "brands", false),
    permission("brands.create", "brands", false),
    permission("brands.edit", "brands", false),
    permission("brands.delete", "brands", false),
    permission("conditions.view", "conditions", false),
    permission("conditions.create", "conditions", false),
    permission("conditions.edit", "conditions", false),
    permission("conditions.delete", "conditions", false),
    permission("pages.view", "pages", false),
    permission("pages.create", "pages", false),
    permission("pages.edit", "pages", false),
    permission("pages.delete", "pages", false),
    permission("pages.publish", "pages", false),
    permission("pages.unpublish", "pages", false),
    permission("blogs.view", "blogs", false),
    permission("blogs.create", "blogs", false),
    permission("blogs.edit", "blogs", false),
    permission("blogs.delete", "blogs", false),
    permission("blogs.publish", "blogs", false),
    permission("blogs.unpublish", "blogs", false),
    permission("page_sections.view", "page_sections", false),
    permission("page_sections.create", "page_sections", false),
    permission("page_sections.edit", "page_sections", false),
    permission("page_sections.delete", "page_sections", false),
    permission("page_sections.reorder", "page_sections", false),
    permission("header.view", "header", false),
    permission("header.edit", "header", false),
    permission("footer.view", "footer", false),
    permission("footer.edit", "footer", false),
    permission("seo.view", "seo", false),
    permission("seo.edit", "seo", false),
    permission("media.view", "media", false),
    permission("media.upload", "media", false),
    permission("media.edit", "media", false),
    permission("media.delete", "media", false),
    permission("orders.view", "orders", false),
    permission("orders.create", "orders", false),
    permission("orders.edit", "orders", false),
    permission("orders.cancel", "orders", false),
    permission("orders.update_status", "orders", false),
    permission("users.view", "users", false),
    permission("users.create", "users", false),
    permission("users.edit", "users", false),
    permission("users.suspend", "users", false),
    permission("users.delete", "users", true),
    permission("roles.view", "roles", false),
    permission("roles.create", "roles", true),
    permission("roles.edit", "roles", true),
    permission("roles.delete", "roles", true),
    permission("permissions.assign", "permissions", true),
    permission("ai.view", "ai", false),
    permission("ai.use", "ai", false),
    permission("ai.configure", "ai", true),
    permission("ai.connections.manage", "ai", true),
    permission("mcp.view", "mcp", false),
    permission("mcp.clients.manage", "mcp", true),
    permission("mcp.connections.manage", "mcp", true),
    permission("mcp.credentials.manage", "mcp", true),
    permission("settings.view", "settings", false),
    permission("settings.edit", "settings", false),
    permission("security.manage", "settings", true),
    permission("audit.view", "audit", false),
    permission("audit.export", "audit", false),
];

#[derive(Clone, Copy, Debug)]
pub struct RoleDefinition {
    pub slug: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

pub const ROLE_DEFINITIONS: &[RoleDefinition] = &[
    RoleDefinition {
        slug: "super_admin",
        name: "Super Admin",
        description: "Complete access, including protected security, AI, MCP, roles, and user administration.",
    },
    RoleDefinition {
        slug: "admin",
        name: "Admin",
        description: "Regular CMS, catalog, content, order, and permitted user operations.",
    },
    RoleDefinition {
        slug: "moderator",
        name: "Moderator",
        description: "Website content, sections, Header/Footer, SEO, and approved media.",
    },
    RoleDefinition {
        slug: "product_manager",
        name: "Product Manager",
        description: "Product catalog, taxonomy, media, and permitted order operations.",
    },
];

#[derive(db::FromRow, Serialize)]
#[serde(crate = "::laravel::model::__serde")]
pub struct RoleRecord {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub is_system: bool,
    pub is_protected: bool,
}

#[derive(db::FromRow, Serialize)]
#[serde(crate = "::laravel::model::__serde")]
pub struct PermissionRecord {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub module: String,
    pub is_protected: bool,
}

#[derive(Serialize)]
#[serde(crate = "::laravel::model::__serde")]
pub struct PermissionChoice {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub module: String,
    pub label: String,
    pub protected: bool,
    pub checked: bool,
    pub allow: bool,
    pub deny: bool,
}

#[derive(Serialize)]
#[serde(crate = "::laravel::model::__serde")]
pub struct RoleSummary {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub permission_slugs: Vec<String>,
    pub permission_labels: Vec<String>,
}

#[derive(db::FromRow)]
struct UserRoleRow {
    user_id: i64,
    role_id: i64,
}

#[derive(db::FromRow)]
struct RolePermissionRow {
    permission_id: i64,
}

#[derive(db::FromRow)]
struct UserPermissionRow {
    permission_id: i64,
    effect: String,
}

#[derive(db::FromRow)]
struct UserSeedRow {
    id: i64,
}

#[derive(Serialize)]
#[serde(crate = "::laravel::model::__serde")]
pub struct UserPermissionRecord {
    pub permission_id: i64,
    pub slug: String,
    pub effect: String,
}

fn role_allows(role: &str, slug: &str) -> bool {
    if role == "super_admin" {
        return true;
    }
    let Some((module, action)) = slug.split_once('.') else {
        return false;
    };
    match role {
        "admin" => match module {
            "dashboard" | "products" | "categories" | "brands" | "conditions" | "pages"
            | "blogs" | "page_sections" | "header" | "footer" | "seo" | "media" | "orders" => true,
            "users" => matches!(action, "view" | "create" | "edit" | "suspend"),
            "roles" => action == "view",
            "settings" => matches!(action, "view" | "edit"),
            "audit" => action == "view",
            _ => false,
        },
        "moderator" => match module {
            "dashboard" => action == "view",
            "pages" => matches!(action, "view" | "create" | "edit"),
            "blogs" => matches!(action, "view" | "create" | "edit"),
            "page_sections" => matches!(action, "view" | "create" | "edit" | "reorder"),
            "header" | "footer" | "seo" => matches!(action, "view" | "edit"),
            "media" => matches!(action, "view" | "upload" | "edit"),
            _ => false,
        },
        "product_manager" => match module {
            "dashboard" => action == "view",
            "products" => matches!(action, "view" | "create" | "edit"),
            "categories" | "brands" | "conditions" | "media" => true,
            "orders" => matches!(action, "view" | "edit" | "update_status"),
            _ => false,
        },
        _ => false,
    }
}

pub fn default_role_permissions(role: &str) -> Vec<&'static str> {
    PERMISSIONS
        .iter()
        .filter(|permission| role_allows(role, permission.slug))
        .map(|permission| permission.slug)
        .collect()
}

fn all_permission_slugs() -> BTreeSet<String> {
    PERMISSIONS
        .iter()
        .map(|permission| permission.slug.to_owned())
        .collect()
}

pub fn permission_definition(slug: &str) -> Option<&'static PermissionDefinition> {
    PERMISSIONS
        .iter()
        .find(|permission| permission.slug == slug)
}

pub fn permission_label(slug: &str) -> String {
    let action = slug.rsplit('.').next().unwrap_or(slug);
    let mut label = action.replace('_', " ");
    if let Some(first) = label.get_mut(0..1) {
        first.make_ascii_uppercase();
    }
    label
}

pub fn module_label(module: &str) -> String {
    match module {
        "page_sections" => "Page sections".to_owned(),
        "permissions" => "Permissions".to_owned(),
        "ai" => "AI".to_owned(),
        "mcp" => "MCP".to_owned(),
        "seo" => "SEO".to_owned(),
        other => {
            let mut label = other.replace('_', " ");
            if let Some(first) = label.get_mut(0..1) {
                first.make_ascii_uppercase();
            }
            label
        }
    }
}

async fn setting_exists(key: &str) -> laravel::Result<bool> {
    Ok(db::table("website_settings")
        .filter(col("setting_key").eq(key))
        .count()
        .await?
        > 0)
}

async fn role_by_slug_record(slug: &str) -> laravel::Result<Option<RoleRecord>> {
    db::table("roles")
        .filter(col("slug").eq(slug))
        .first()
        .await
}

async fn permission_by_slug_record(slug: &str) -> laravel::Result<Option<PermissionRecord>> {
    db::table("permissions")
        .filter(col("slug").eq(slug))
        .first()
        .await
}

/// Seed the fixed catalog and default role grants exactly once. Later runs do
/// not delete or overwrite administrator role/permission/custom assignments.
pub async fn seed_defaults() -> laravel::Result<()> {
    db::transaction(async |_tx| {
        let already_seeded = setting_exists("rbac_seed_version").await?;
        let blog_seed_complete = setting_exists("rbac_blog_seed_version").await?;

        for definition in PERMISSIONS {
            if let Some(permission) = permission_by_slug_record(definition.slug).await? {
                if permission.module != definition.module
                    || permission.is_protected != definition.protected
                {
                    db::table("permissions")
                        .filter(col("id").eq(permission.id))
                        .update(db::values! {
                            module: definition.module,
                            is_protected: definition.protected,
                            updated_at: laravel::now(),
                        })
                        .await?;
                }
            } else {
                db::table("permissions")
                    .insert(db::values! {
                        name: permission_label(definition.slug),
                        slug: definition.slug,
                        module: definition.module,
                        is_protected: definition.protected,
                        created_at: laravel::now(),
                        updated_at: laravel::now(),
                    })
                    .await?;
            }
        }

        for definition in ROLE_DEFINITIONS {
            let existing = role_by_slug_record(definition.slug).await?;
            let role_id = if let Some(role) = existing {
                if !role.is_system || !role.is_protected {
                    db::table("roles")
                        .filter(col("id").eq(role.id))
                        .update(db::values! {
                            is_system: true,
                            is_protected: true,
                            updated_at: laravel::now(),
                        })
                        .await?;
                }
                role.id
            } else {
                db::table("roles")
                    .insert_get_id(
                        db::values! {
                            name: definition.name,
                            slug: definition.slug,
                            description: definition.description,
                            is_system: true,
                            is_protected: true,
                            created_at: laravel::now(),
                            updated_at: laravel::now(),
                        },
                        "id",
                    )
                    .await?
            };

            // On the first run, add missing default grants without removing
            // any existing custom grant. Later runs never rewrite role grants.
            if !already_seeded {
                for slug in default_role_permissions(definition.slug) {
                    let Some(permission) = permission_by_slug_record(slug).await? else {
                        continue;
                    };
                    let exists: u64 = db::table("role_permissions")
                        .filter(col("role_id").eq(role_id))
                        .filter(col("permission_id").eq(permission.id))
                        .count()
                        .await?;
                    if exists == 0 {
                        db::table("role_permissions")
                            .insert(db::values! {
                                role_id: role_id,
                                permission_id: permission.id,
                            })
                            .await?;
                    }
                }
            }
        }

        // The blog module was added after the original RBAC seed. Add only its
        // new default grants once, without restoring permissions an administrator
        // may have removed during a later run.
        if !blog_seed_complete {
            for definition in ROLE_DEFINITIONS {
                let Some(role) = role_by_slug_record(definition.slug).await? else {
                    continue;
                };
                for slug in default_role_permissions(definition.slug)
                    .into_iter()
                    .filter(|slug| slug.starts_with("blogs."))
                {
                    let Some(permission) = permission_by_slug_record(slug).await? else {
                        continue;
                    };
                    let exists: u64 = db::table("role_permissions")
                        .filter(col("role_id").eq(role.id))
                        .filter(col("permission_id").eq(permission.id))
                        .count()
                        .await?;
                    if exists == 0 {
                        db::table("role_permissions")
                            .insert(db::values! {
                                role_id: role.id,
                                permission_id: permission.id,
                            })
                            .await?;
                    }
                }
            }
            db::table("website_settings")
                .insert(db::values! {
                    setting_key: "rbac_blog_seed_version",
                    setting_value: db::Json(BTreeMap::from([(
                        "version".to_owned(),
                        "1".to_owned(),
                    )])),
                    created_at: laravel::now(),
                    updated_at: laravel::now(),
                })
                .await?;
        }

        if !already_seeded {
            // Existing administrator accounts are bootstrapped as Super Admin
            // only when they have no explicit role assignment. This preserves
            // access during the one-time migration; later changes are protected.
            let administrators: Vec<UserSeedRow> = db::table("users")
                .filter(col("is_admin").eq(true))
                .select(["id"])
                .get()
                .await?;
            let super_admin = role_by_slug_record("super_admin")
                .await?
                .ok_or_else(|| laravel::abort_with(500, "Super Admin role was not seeded."))?;
            for administrator in administrators {
                let assigned: u64 = db::table("user_roles")
                    .filter(col("user_id").eq(administrator.id))
                    .count()
                    .await?;
                if assigned == 0 {
                    db::table("user_roles")
                        .insert(db::values! {
                            user_id: administrator.id,
                            role_id: super_admin.id,
                        })
                        .await?;
                    db::table("users")
                        .filter(col("id").eq(administrator.id))
                        .update(db::values! {
                            role: "super_admin".to_owned(),
                            is_admin: true,
                            updated_at: laravel::now(),
                        })
                        .await?;
                }
            }
            db::table("website_settings")
                .insert(db::values! {
                    setting_key: "rbac_seed_version",
                    setting_value: db::Json(BTreeMap::from([("version".to_owned(), "1".to_owned())])),
                    created_at: laravel::now(),
                    updated_at: laravel::now(),
                })
                .await?;
        }
        Ok(())
    })
    .await
}

pub async fn roles() -> laravel::Result<Vec<RoleRecord>> {
    db::table("roles")
        .order_by("name")
        .order_by("id")
        .get()
        .await
}

pub async fn role_by_slug(slug: &str) -> laravel::Result<Option<RoleRecord>> {
    role_by_slug_record(slug).await
}

pub async fn permissions() -> laravel::Result<Vec<PermissionRecord>> {
    db::table("permissions")
        .order_by("module")
        .order_by("name")
        .get()
        .await
}

pub async fn permission_choices(
    granted: &BTreeSet<String>,
    allow: &BTreeSet<String>,
    deny: &BTreeSet<String>,
) -> laravel::Result<Vec<PermissionChoice>> {
    Ok(permissions()
        .await?
        .into_iter()
        .map(|permission| PermissionChoice {
            label: permission_label(&permission.slug),
            module: module_label(&permission.module),
            checked: granted.contains(&permission.slug),
            allow: allow.contains(&permission.slug),
            deny: deny.contains(&permission.slug),
            protected: permission.is_protected,
            id: permission.id,
            slug: permission.slug,
            name: permission.name,
        })
        .collect())
}

pub async fn role_summaries() -> laravel::Result<Vec<RoleSummary>> {
    let mut summaries = Vec::new();
    for role in roles().await? {
        let permissions = role_permissions(role.id).await?;
        let permission_slugs = permissions
            .iter()
            .map(|permission| permission.slug.clone())
            .collect::<Vec<_>>();
        let permission_labels = permissions
            .iter()
            .map(|permission| permission_label(&permission.slug))
            .collect::<Vec<_>>();
        summaries.push(RoleSummary {
            id: role.id,
            name: role.name,
            slug: role.slug,
            description: role.description,
            permission_slugs,
            permission_labels,
        });
    }
    Ok(summaries)
}

pub async fn role_permissions(role_id: i64) -> laravel::Result<Vec<PermissionRecord>> {
    let links: Vec<RolePermissionRow> = db::table("role_permissions")
        .filter(col("role_id").eq(role_id))
        .select(["permission_id"])
        .get()
        .await?;
    let ids: BTreeSet<i64> = links.into_iter().map(|link| link.permission_id).collect();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    db::table("permissions")
        .filter(col("id").is_in(ids.into_iter().collect::<Vec<_>>()))
        .order_by("module")
        .order_by("name")
        .get()
        .await
}

pub async fn user_roles(user_id: i64) -> laravel::Result<Vec<RoleRecord>> {
    let links: Vec<UserRoleRow> = db::table("user_roles")
        .filter(col("user_id").eq(user_id))
        .get()
        .await?;
    let ids: BTreeSet<i64> = links.into_iter().map(|link| link.role_id).collect();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    db::table("roles")
        .filter(col("id").is_in(ids.into_iter().collect::<Vec<_>>()))
        .order_by("name")
        .get()
        .await
}

pub async fn user_permission_overrides(user_id: i64) -> laravel::Result<Vec<UserPermissionRecord>> {
    let overrides: Vec<UserPermissionRow> = db::table("user_permissions")
        .filter(col("user_id").eq(user_id))
        .select(["permission_id", "effect"])
        .get()
        .await?;
    let ids: BTreeSet<i64> = overrides.iter().map(|row| row.permission_id).collect();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let permission_rows: Vec<PermissionRecord> = db::table("permissions")
        .filter(col("id").is_in(ids.into_iter().collect::<Vec<_>>()))
        .get()
        .await?;
    let slugs: BTreeMap<i64, String> = permission_rows
        .into_iter()
        .map(|permission| (permission.id, permission.slug))
        .collect();
    Ok(overrides
        .into_iter()
        .filter_map(|row| {
            slugs
                .get(&row.permission_id)
                .map(|slug| UserPermissionRecord {
                    permission_id: row.permission_id,
                    slug: slug.clone(),
                    effect: row.effect,
                })
        })
        .collect())
}

/// Resolve role grants and individual allow/deny overrides. Explicit deny
/// wins over role grants; explicit allow can restore a revoked role grant.
pub async fn effective_permissions(user: &User) -> laravel::Result<BTreeSet<String>> {
    if user.account_status != "active" {
        return Ok(BTreeSet::new());
    }

    let assigned_roles: Vec<UserRoleRow> = db::table("user_roles")
        .filter(col("user_id").eq(user.id))
        .get()
        .await?;
    if assigned_roles.is_empty() {
        // Backward-compatible bootstrap for accounts created before RBAC was
        // introduced. Explicit role assignments always take precedence.
        if user.is_admin {
            return Ok(default_role_permissions("admin")
                .into_iter()
                .map(str::to_owned)
                .collect());
        }
        return Ok(BTreeSet::new());
    }

    let role_ids: BTreeSet<i64> = assigned_roles
        .into_iter()
        .map(|role| role.role_id)
        .collect();
    let role_links: Vec<RolePermissionRow> = db::table("role_permissions")
        .filter(col("role_id").is_in(role_ids.into_iter().collect::<Vec<_>>()))
        .select(["permission_id"])
        .get()
        .await?;
    let overrides: Vec<UserPermissionRow> = db::table("user_permissions")
        .filter(col("user_id").eq(user.id))
        .select(["permission_id", "effect"])
        .get()
        .await?;
    let permission_ids: BTreeSet<i64> = role_links
        .iter()
        .map(|link| link.permission_id)
        .chain(overrides.iter().map(|row| row.permission_id))
        .collect();
    if permission_ids.is_empty() {
        if is_super_admin(user).await? {
            return Ok(all_permission_slugs());
        }
        return Ok(BTreeSet::new());
    }
    let permission_rows: Vec<PermissionRecord> = db::table("permissions")
        .filter(col("id").is_in(permission_ids.into_iter().collect::<Vec<_>>()))
        .get()
        .await?;
    let slugs: BTreeMap<i64, String> = permission_rows
        .into_iter()
        .map(|permission| (permission.id, permission.slug))
        .collect();

    let mut effective = BTreeSet::new();
    for link in role_links {
        if let Some(slug) = slugs.get(&link.permission_id) {
            effective.insert(slug.clone());
        }
    }
    for row in overrides {
        let Some(slug) = slugs.get(&row.permission_id) else {
            continue;
        };
        match row.effect.as_str() {
            "allow" => {
                effective.insert(slug.clone());
            }
            "deny" => {
                effective.remove(slug);
            }
            _ => {}
        }
    }
    if is_super_admin(user).await? {
        effective.extend(all_permission_slugs());
    }
    Ok(effective)
}

pub fn permission_map(permissions: &BTreeSet<String>) -> BTreeMap<String, bool> {
    let mut map = BTreeMap::new();
    for definition in PERMISSIONS {
        map.insert(
            definition.slug.to_owned(),
            permissions.contains(definition.slug),
        );
    }
    for slug in permissions {
        map.entry(slug.clone()).or_insert(true);
    }
    map
}

pub async fn has_permission(user: &User, permission: &str) -> laravel::Result<bool> {
    if user.account_status != "active" {
        return Ok(false);
    }
    Ok(effective_permissions(user).await?.contains(permission))
}

pub async fn can_access_cms(user: &User) -> laravel::Result<bool> {
    Ok(!effective_permissions(user).await?.is_empty())
}

/// Reusable authorization entry point for CMS handlers and future AI/MCP tools.
/// The caller must still perform any resource-specific ownership checks.
pub async fn authorize(user: &User, permission: &str) -> laravel::Result<()> {
    if user.account_status != "active" {
        return Err(laravel::abort_with(403, "This account is suspended."));
    }
    if has_permission(user, permission).await? {
        return Ok(());
    }
    Err(laravel::abort_with(
        403,
        format!("Missing required permission: {permission}"),
    ))
}

pub async fn is_super_admin(user: &User) -> laravel::Result<bool> {
    if user.account_status != "active" {
        return Ok(false);
    }
    let roles = user_roles(user.id).await?;
    if roles.is_empty() {
        // Legacy administrator compatibility only when no explicit role exists.
        return Ok(user.is_admin);
    }
    Ok(roles.iter().any(|role| role.slug == "super_admin"))
}

pub async fn active_super_admin_count() -> laravel::Result<usize> {
    let Some(role) = role_by_slug("super_admin").await? else {
        return Ok(0);
    };
    let links: Vec<UserRoleRow> = db::table("user_roles")
        .filter(col("role_id").eq(role.id))
        .get()
        .await?;
    let ids: BTreeSet<i64> = links.into_iter().map(|link| link.user_id).collect();
    if ids.is_empty() {
        return Ok(0);
    }
    let count: u64 = db::table("users")
        .filter(col("id").is_in(ids.into_iter().collect::<Vec<_>>()))
        .filter(col("account_status").eq("active"))
        .count()
        .await?;
    Ok(count as usize)
}

/// Low-level role assignment used by the one-time seeder and administrator
/// provisioning. HTTP handlers must perform their authorization checks first.
pub async fn assign_role_direct(user_id: i64, role_slug: &str) -> laravel::Result<()> {
    let role = role_by_slug(role_slug)
        .await?
        .ok_or_else(|| laravel::abort_with(422, "Unknown role."))?;
    db::transaction(async |_tx| {
        db::table("user_roles")
            .filter(col("user_id").eq(user_id))
            .delete()
            .await?;
        db::table("user_roles")
            .insert(db::values! {
                user_id: user_id,
                role_id: role.id,
            })
            .await?;
        db::table("users")
            .filter(col("id").eq(user_id))
            .update(db::values! {
                role: role.slug.clone(),
                is_admin: role.slug != "customer",
                updated_at: laravel::now(),
            })
            .await?;
        Ok(())
    })
    .await
}

/// Replace a role's permission grants after the caller has authorized the
/// operation and enforced protected-permission rules.
pub async fn set_role_permissions(role_id: i64, slugs: &BTreeSet<String>) -> laravel::Result<()> {
    db::transaction(async |_tx| {
        db::table("role_permissions")
            .filter(col("role_id").eq(role_id))
            .delete()
            .await?;
        for slug in slugs {
            let Some(permission) = permission_by_slug_record(slug).await? else {
                continue;
            };
            db::table("role_permissions")
                .insert(db::values! {
                    role_id: role_id,
                    permission_id: permission.id,
                })
                .await?;
        }
        Ok(())
    })
    .await
}

/// Replace individual allow/deny overrides after authorization checks.
pub async fn set_user_permission_overrides(
    user_id: i64,
    allow: &BTreeSet<String>,
    deny: &BTreeSet<String>,
) -> laravel::Result<()> {
    db::transaction(async |_tx| {
        db::table("user_permissions")
            .filter(col("user_id").eq(user_id))
            .delete()
            .await?;
        for (effect, slugs) in [("allow", allow), ("deny", deny)] {
            for slug in slugs {
                let Some(permission) = permission_by_slug_record(slug).await? else {
                    continue;
                };
                db::table("user_permissions")
                    .insert(db::values! {
                        user_id: user_id,
                        permission_id: permission.id,
                        effect: effect,
                    })
                    .await?;
            }
        }
        Ok(())
    })
    .await
}

/// Insert a non-sensitive security/administrative audit event.
pub async fn audit(
    actor_user_id: Option<i64>,
    target_type: &str,
    target_id: Option<String>,
    action: &str,
    metadata: BTreeMap<String, String>,
    success: bool,
) -> laravel::Result<()> {
    db::table("audit_logs")
        .insert(db::values! {
            actor_user_id: actor_user_id,
            target_type: target_type,
            target_id: target_id,
            action: action,
            metadata: db::Json(metadata),
            success: success,
            created_at: laravel::now(),
        })
        .await?;
    Ok(())
}
