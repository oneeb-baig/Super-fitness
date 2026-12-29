use laravel::console::{Console, command};
use laravel::model::create;

use crate::models::User;
use crate::rbac;

fn valid_email(email: &str) -> bool {
    if email.chars().any(char::is_control) || email.len() > 254 {
        return false;
    }
    let Some((local, domain)) = email.rsplit_once('@') else {
        return false;
    };
    !local.is_empty()
        && !domain.is_empty()
        && local.len() <= 64
        && !local
            .chars()
            .any(|character| character.is_whitespace() || matches!(character, '(' | ')'))
        && !domain.chars().any(char::is_whitespace)
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !domain.contains("..")
}

/// Create an administrator account without storing its password in a file or command argument.
#[command("admin:create")]
pub async fn create_admin(console: &mut Console) -> laravel::Result<()> {
    let name = console.ask("Administrator name").required(true).await?;
    let email = console
        .ask("Administrator email")
        .required(true)
        .validate(|email: &String| {
            if valid_email(email) {
                Ok(())
            } else {
                Err("Enter a valid email address.")
            }
        })
        .await?
        .to_lowercase();
    let password = console
        .password("Choose a password (at least 8 characters)")
        .required(true)
        .validate(|password: &String| {
            if password.len() >= 8 {
                Ok(())
            } else {
                Err("Use at least 8 characters.")
            }
        })
        .await?;

    if !console
        .confirm("Create this administrator?")
        .default(true)
        .await?
    {
        return Ok(());
    }

    if !User::query()
        .filter(User::email.eq(&email))
        .get()
        .await?
        .is_empty()
    {
        console.error("An administrator with that email already exists.");
        return Ok(());
    }

    rbac::seed_defaults().await?;
    let user = create!(User {
        name: &name,
        email: &email,
        password: &password,
        is_admin: true,
        role: "super_admin",
    })
    .await?;
    rbac::assign_role_direct(user.id, "super_admin").await?;

    console.success("Administrator created.");
    Ok(())
}
