use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel::model;

use crate::models::User;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_auth(|auth, config| {
            auth.session::<model::Users<User>>();
            auth.remember_for(config.session.lifetime);
        })
        .with_migrations(migrations())
        .with_routing(|routing, _| {
            routing
                .web(crate::routes::web::routes)
                .api(crate::routes::api::routes)
                .health("/up");
        })
}
