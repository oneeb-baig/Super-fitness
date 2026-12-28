use std::collections::BTreeMap;

use laravel::db::{self, col};
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::view::View;

use crate::models::WebsiteSetting;

#[laravel::input]
#[validate(authenticated)]
pub struct SettingInput {
    #[validate(required, max_length(255))]
    setting_key: String,
    #[validate(required, json, max_length(100000))]
    setting_value: String,
}

pub async fn index() -> laravel::Result<View> {
    let settings = WebsiteSetting::query()
        .order_by(WebsiteSetting::setting_key.asc())
        .order_by(WebsiteSetting::id.asc())
        .get()
        .await?;

    Ok(view(
        "admin.settings.index",
        data! { page => "settings", settings },
    ))
}

pub async fn store(Valid(form): Valid<SettingInput>) -> laravel::Result<Redirect> {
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
    Valid(form): Valid<SettingInput>,
) -> laravel::Result<Redirect> {
    WebsiteSetting::find_or_fail(id).await?;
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

pub async fn destroy(Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let setting = WebsiteSetting::find_or_fail(id).await?;
    setting.delete().await?;

    Ok(Redirect::to("/admin/settings").with("status", "Setting deleted."))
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
    // Reuse Laravel Rust's JSON parser instead of adding another direct dependency.
    laravel::broadcast::__serde_json::from_str(input)
        .map_err(|_| "Enter a JSON object with string keys and string values.".to_owned())
}
