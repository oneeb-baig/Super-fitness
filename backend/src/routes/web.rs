use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::admin::middleware::{ensure_admin, redirect_admin_if_authenticated};
use crate::admin::{
    auth, brands, categories, conditions, dashboard, global_content, media, orders, pages,
    products, settings, users,
};

pub fn routes(route: &mut Router) {
    route
        .middleware(redirect_admin_if_authenticated)
        .group(|route| {
            route.get("/login", auth::show_login);
            route.post("/login", auth::login);
        });

    route.post("/logout", auth::logout).middleware(Authenticate);

    route
        .get("/admin", dashboard::show)
        .middleware((Authenticate, ensure_admin));
    route.get("/media/{id}", media::public_download);
    route
        .prefix("/admin")
        .middleware((Authenticate, ensure_admin))
        .group(|route| {
            route.redirect("/dashboard", "/admin");
            route.get("/categories", categories::index);
            route.get("/categories/create", categories::create);
            route.post("/categories", categories::store);
            route.get("/categories/{id}/edit", categories::edit);
            route.put("/categories/{id}/update", categories::update);
            route.post("/categories/{id}/delete", categories::destroy);
            route.get("/brands", brands::index);
            route.get("/brands/create", brands::create);
            route.post("/brands", brands::store);
            route.get("/brands/{id}/edit", brands::edit);
            route.put("/brands/{id}/update", brands::update);
            route.post("/brands/{id}/delete", brands::destroy);
            route.get("/conditions", conditions::index);
            route.get("/conditions/create", conditions::create);
            route.post("/conditions", conditions::store);
            route.get("/conditions/{id}/edit", conditions::edit);
            route.put("/conditions/{id}/update", conditions::update);
            route.post("/conditions/{id}/delete", conditions::destroy);
            route.get("/header", global_content::header);
            route.post("/header/update", global_content::update_header);
            route.get("/footer", global_content::footer);
            route.post("/footer/update", global_content::update_footer);
            route.get("/orders", orders::index);
            route.post("/orders/{id}/status", orders::update_status);
            route.get("/users", users::index);
            route.get("/pages", pages::index);
            route.get("/pages/create", pages::create);
            route.post("/pages", pages::store);
            route.get("/pages/{id}/edit", pages::edit);
            route.put("/pages/{id}/update", pages::update);
            route.post("/pages/{id}/delete", pages::destroy);
            route.get("/media", media::index);
            route.get("/media/library", media::library);
            route.post("/media/library/upload", media::store_library_upload);
            route.get("/media/{id}/preview", media::preview);
            route.get("/media/{id}/download", media::download);
            route.post("/media", media::store);
            route.post("/media/{id}/delete", media::destroy);
            route.get("/settings", settings::index);
            route.post("/settings", settings::store);
            route.put("/settings/{id}/update", settings::update);
            route.post("/settings/{id}/delete", settings::destroy);
            route.get("/products", products::index);
            route.get("/products/create", products::create);
            route.post("/products", products::store);
            route.get("/products/{id}/edit", products::edit);
            route.put("/products/{id}/update", products::update);
            route.post("/products/{id}/delete", products::destroy);
            route.post("/products/{id}/images", products::attach_image);
            route.post("/products/{id}/images/upload", products::upload_image);
            route.put("/product-images/{image_id}/update", products::update_image);
            route.post("/product-images/{image_id}/delete", products::delete_image);
        });
}
