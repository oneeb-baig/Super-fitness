pub mod admin;
mod app;

#[derive(Clone)]
pub(crate) struct FrontendConfig {
    pub url: Option<String>,
}
pub mod blogs;
pub mod catalog;
pub mod cms;
mod console;
pub mod contracts;
pub mod models;
pub mod orders;
pub mod rbac;
pub mod routes;
pub mod testing;

#[path = "../database/seeders/mod.rs"]
pub mod seeders;

pub use app::configure;
