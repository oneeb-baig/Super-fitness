use laravel::db::seeder;

#[path = "content.rs"]
pub mod content;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    content::run().await
}

#[seeder]
pub async fn cms_content() -> laravel::Result<()> {
    content::run().await
}
