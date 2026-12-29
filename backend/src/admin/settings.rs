use std::collections::BTreeMap;

use laravel::auth::Auth;
use laravel::db::{self, col};
use laravel::model::__serde::Serialize;
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::view::View;

use crate::models::{User, WebsiteSetting};
use crate::rbac;

#[laravel::input]
#[validate(authenticated)]
pub struct SettingInput {
    #[validate(required, max_length(255))]
    setting_key: String,
    #[validate(required, json, max_length(100000))]
    setting_value: String,
}

#[derive(Serialize)]
#[serde(crate = "::laravel::model::__serde")]
struct SettingView {
    id: i64,
    setting_key: String,
    setting_value: BTreeMap<String, String>,
    hidden: bool,
    can_edit: bool,
}

pub async fn index(auth: Auth<User>) -> laravel::Result<View> {
    let actor = auth.user().await?.or_abort(401)?;
    let can_edit = rbac::has_permission(&actor, "settings.edit").await?;
    let can_security = rbac::has_permission(&actor, "security.manage").await?;
    let settings = WebsiteSetting::query()
        .order_by(WebsiteSetting::setting_key.asc())
        .order_by(WebsiteSetting::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|setting| {
            let critical = is_critical_setting(&setting.setting_key);
            SettingView {
                id: setting.id,
                setting_key: setting.setting_key,
                setting_value: if critical && !can_security {
                    BTreeMap::new()
                } else {
                    setting.setting_value.0
                },
                hidden: critical && !can_security,
                can_edit: can_edit && (!critical || can_security),
            }
        })
        .collect::<Vec<_>>();

    Ok(view(
        "admin.settings.index",
        data! { page => "settings", settings },
    ))
}

pub async fn store(
    auth: Auth<User>,
    Valid(form): Valid<SettingInput>,
) -> laravel::Result<Redirect> {
    let actor = auth.user().await?.or_abort(401)?;
    rbac::authorize(&actor, "settings.edit").await?;
    ensure_setting_access(&actor, &form.setting_key).await?;
    let setting_value = match parse_setting_value(&form.setting_value) {
        Ok(value) => value,
        Err(message) => invalid!(setting_value => message),
    };
    ensure_unique_key(&form.setting_key, None).await?;

    db::table("website_settings")
        .insert(db::values! {
            setting_key: form.setting_key,
            setting_value: db::Json(setting_value),
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
        .await?;

    Ok(Redirect::to("/admin/settings").with("status", "Setting created."))
}

pub async fn update(
    Params(id): Params<i64>,
    auth: Auth<User>,
    Valid(form): Valid<SettingInput>,
) -> laravel::Result<Redirect> {
    let actor = auth.user().await?.or_abort(401)?;
    rbac::authorize(&actor, "settings.edit").await?;
    let setting = WebsiteSetting::find_or_fail(id).await?;
    ensure_setting_access(&actor, &setting.setting_key).await?;
    ensure_setting_access(&actor, &form.setting_key).await?;
    let setting_value = match parse_setting_value(&form.setting_value) {
        Ok(value) => value,
        Err(message) => invalid!(setting_value => message),
    };
    ensure_unique_key(&form.setting_key, Some(id)).await?;

    db::table("website_settings")
        .filter(col("id").eq(id))
        .update(db::values! {
            setting_key: form.setting_key,
            setting_value: db::Json(setting_value),
            updated_at: laravel::now(),
        })
        .await?;

    Ok(Redirect::to("/admin/settings").with("status", "Setting updated."))
}

pub async fn destroy(Params(id): Params<i64>, auth: Auth<User>) -> laravel::Result<Redirect> {
    let actor = auth.user().await?.or_abort(401)?;
    rbac::authorize(&actor, "settings.edit").await?;
    let setting = WebsiteSetting::find_or_fail(id).await?;
    ensure_setting_access(&actor, &setting.setting_key).await?;
    setting.delete().await?;

    Ok(Redirect::to("/admin/settings").with("status", "Setting deleted."))
}

fn is_critical_setting(key: &str) -> bool {
    let key = key.to_ascii_lowercase();
    [
        "security.",
        "ai.",
        "mcp.",
        "api_key",
        "oauth",
        "system.",
        "rbac.",
        "credentials",
        "secret",
        "token",
    ]
    .iter()
    .any(|prefix| key.contains(prefix))
}

async fn ensure_setting_access(actor: &User, key: &str) -> laravel::Result<()> {
    if is_critical_setting(key) {
        rbac::authorize(actor, "security.manage").await?;
    }
    Ok(())
}

async fn ensure_unique_key(setting_key: &str, ignore: Option<i64>) -> laravel::Result<()> {
    let matches = WebsiteSetting::query()
        .filter(WebsiteSetting::setting_key.eq(setting_key))
        .get()
        .await?;

    if matches.iter().any(|setting| Some(setting.id) != ignore) {
        invalid!(setting_key => "This setting key has already been taken.");
    }

    Ok(())
}

fn parse_setting_value(input: &str) -> Result<BTreeMap<String, String>, String> {
    laravel::broadcast::__serde_json::from_str(input)
        .map_err(|_| "Enter a JSON object with string keys and string values.".to_owned())
}
