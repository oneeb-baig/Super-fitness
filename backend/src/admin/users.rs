use laravel::db;
use laravel::model::__serde::Serialize;
use laravel::prelude::*;
use laravel::view::View;

#[derive(db::FromRow, Serialize)]
#[serde(crate = "::laravel::model::__serde")]
struct UserRow {
    id: i64,
    name: String,
    email: String,
    is_admin: bool,
    role: String,
    account_status: String,
    created_at: laravel::time::Timestamp,
}

/// Existing accounts are read-only here. Authentication and administrator
/// authorization continue to use the established session and `is_admin` checks.
pub async fn index() -> laravel::Result<View> {
    let users: Vec<UserRow> = db::table("users")
        .select([
            "id",
            "name",
            "email",
            "is_admin",
            "role",
            "account_status",
            "created_at",
        ])
        .order_by("id")
        .get()
        .await?;
    Ok(view("admin.users.index", data! { page => "users", users }))
}
