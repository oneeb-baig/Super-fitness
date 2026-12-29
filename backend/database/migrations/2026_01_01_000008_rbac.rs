use laravel::db::{col, Transaction};

/// Extends the existing RBAC foundation without replacing authentication or
/// removing any existing users, roles, permissions, or assignments.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.timestamp("last_login_at").nullable();
        })
        .await?;

    tx.schema()
        .alter("roles", |table| {
            table.boolean("is_system").default(false);
            table.boolean("is_protected").default(false);
        })
        .await?;

    tx.schema()
        .alter("permissions", |table| {
            table.string("module").default("general");
            table.boolean("is_protected").default(false);
        })
        .await?;

    tx.schema()
        .create("user_permissions", |table| {
            table
                .foreign_id("user_id")
                .constrained()
                .cascade_on_delete();
            table
                .foreign_id("permission_id")
                .constrained()
                .cascade_on_delete();
            table.string("effect");
            table.primary(["user_id", "permission_id"]);
            table.check("user_permissions_effect_check", col("effect").is_in(["allow", "deny"]));
        })
        .await?;

    tx.schema()
        .create("audit_logs", |table| {
            table.id();
            table
                .foreign_id("actor_user_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.string("target_type").nullable();
            table.string("target_id").nullable();
            table.string("action");
            table.text("metadata").nullable();
            table.boolean("success");
            table.timestamp("created_at").use_current();
            table.index("actor_user_id");
            table.index("created_at");
        })
        .await?;

    Ok(())
}
