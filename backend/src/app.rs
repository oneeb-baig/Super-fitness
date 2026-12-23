use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure().with_routing(|routing, _| {
        routing
            .web(crate::routes::web::routes)
            .api(crate::routes::api::routes)
            .health("/up");
    })
}
