use std::collections::BTreeMap;

use laravel::db::{self, col};
use laravel::http::Response;
use laravel::model::__serde::Serialize;
use laravel::prelude::*;
use laravel::view::View;

use crate::models::User;

#[derive(db::FromRow)]
struct AuditRow {
    id: i64,
    actor_user_id: Option<i64>,
    target_type: Option<String>,
    target_id: Option<String>,
    action: String,
    metadata: Option<String>,
    success: bool,
    created_at: laravel::time::Timestamp,
}

#[derive(Serialize)]
#[serde(crate = "::laravel::model::__serde")]
struct AuditView {
    id: i64,
    actor_user_id: Option<i64>,
    actor_name: String,
    target_type: Option<String>,
    target_id: Option<String>,
    action: String,
    metadata: Option<String>,
    success: bool,
    created_at: laravel::time::Timestamp,
}

pub async fn index() -> laravel::Result<View> {
    let rows = audit_rows(200).await?;
    let actors = actor_names().await?;
    let logs = rows
        .into_iter()
        .map(|row| AuditView {
            id: row.id,
            actor_user_id: row.actor_user_id,
            actor_name: row
                .actor_user_id
                .and_then(|id| actors.get(&id).cloned())
                .unwrap_or_else(|| "System or deleted user".to_owned()),
            target_type: row.target_type,
            target_id: row.target_id,
            action: row.action,
            metadata: row.metadata,
            success: row.success,
            created_at: row.created_at,
        })
        .collect::<Vec<_>>();
    Ok(view("admin.audit.index", data! { page => "audit", logs }))
}

pub async fn export() -> laravel::Result<Response> {
    let rows = audit_rows(10_000).await?;
    let actors = actor_names().await?;
    let mut csv = String::from(
        "id,actor_user_id,actor_name,target_type,target_id,action,success,created_at\n",
    );
    for row in rows {
        let actor_name = row
            .actor_user_id
            .and_then(|id| actors.get(&id).cloned())
            .unwrap_or_else(|| "System or deleted user".to_owned());
        let values = [
            row.id.to_string(),
            row.actor_user_id
                .map(|id| id.to_string())
                .unwrap_or_default(),
            actor_name,
            row.target_type.unwrap_or_default(),
            row.target_id.unwrap_or_default(),
            row.action,
            if row.success {
                "true".to_owned()
            } else {
                "false".to_owned()
            },
            row.created_at.to_string(),
        ];
        csv.push_str(
            &values
                .iter()
                .map(|value| csv_cell(value))
                .collect::<Vec<_>>()
                .join(","),
        );
        csv.push('\n');
    }
    Ok(Response::new(csv)
        .with_header("content-type", "text/csv; charset=utf-8")
        .with_header(
            "content-disposition",
            "attachment; filename=super-fitness-audit.csv",
        ))
}

async fn audit_rows(limit: u64) -> laravel::Result<Vec<AuditRow>> {
    db::table("audit_logs")
        .order_by(col("created_at").desc())
        .order_by(col("id").desc())
        .limit(limit)
        .get()
        .await
}

async fn actor_names() -> laravel::Result<BTreeMap<i64, String>> {
    let users = User::query().get().await?;
    Ok(users.into_iter().map(|user| (user.id, user.name)).collect())
}

fn csv_cell(value: &str) -> String {
    let mut value = value.replace('"', "\"\"");
    if value.starts_with(['=', '+', '-', '@']) {
        value.insert(0, '\'');
    }
    format!("\"{value}\"")
}
