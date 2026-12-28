pub mod admin;
mod app;
pub mod catalog;
pub mod cms;
mod console;
pub mod contracts;
pub mod models;
pub mod routes;
pub mod testing;

#[path = "../database/seeders/mod.rs"]
pub mod seeders;

pub use app::configure;
