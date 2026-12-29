use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::admin::middleware::{ensure_permission, redirect_admin_if_authenticated};
use crate::admin::{
    audit, auth, blogs, brands, categories, conditions, dashboard, global_content, media, orders,
    pages, products, roles, settings, users,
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
        .middleware((Authenticate, ensure_permission("dashboard.view")));
    route.get("/media/{id}", media::public_download);
    route
        .prefix("/admin")
        .middleware(Authenticate)
        .group(|route| {
            route
                .redirect("/dashboard", "/admin")
                .middleware(ensure_permission("dashboard.view"));

            route
                .get("/categories", categories::index)
                .middleware(ensure_permission("categories.view"));
            route
                .get("/categories/create", categories::create)
                .middleware(ensure_permission("categories.create"));
            route
                .post("/categories", categories::store)
                .middleware(ensure_permission("categories.create"));
            route
                .get("/categories/{id}/edit", categories::edit)
                .middleware(ensure_permission("categories.edit"));
            route
                .put("/categories/{id}/update", categories::update)
                .middleware(ensure_permission("categories.edit"));
            route
                .post("/categories/{id}/delete", categories::destroy)
                .middleware(ensure_permission("categories.delete"));

            route
                .get("/brands", brands::index)
                .middleware(ensure_permission("brands.view"));
            route
                .get("/brands/create", brands::create)
                .middleware(ensure_permission("brands.create"));
            route
                .post("/brands", brands::store)
                .middleware(ensure_permission("brands.create"));
            route
                .get("/brands/{id}/edit", brands::edit)
                .middleware(ensure_permission("brands.edit"));
            route
                .put("/brands/{id}/update", brands::update)
                .middleware(ensure_permission("brands.edit"));
            route
                .post("/brands/{id}/delete", brands::destroy)
                .middleware(ensure_permission("brands.delete"));

            route
                .get("/conditions", conditions::index)
                .middleware(ensure_permission("conditions.view"));
            route
                .get("/conditions/create", conditions::create)
                .middleware(ensure_permission("conditions.create"));
            route
                .post("/conditions", conditions::store)
                .middleware(ensure_permission("conditions.create"));
            route
                .get("/conditions/{id}/edit", conditions::edit)
                .middleware(ensure_permission("conditions.edit"));
            route
                .put("/conditions/{id}/update", conditions::update)
                .middleware(ensure_permission("conditions.edit"));
            route
                .post("/conditions/{id}/delete", conditions::destroy)
                .middleware(ensure_permission("conditions.delete"));

            route
                .get("/header", global_content::header)
                .middleware(ensure_permission("header.view"));
            route
                .post("/header/update", global_content::update_header)
                .middleware(ensure_permission("header.edit"));
            route
                .get("/footer", global_content::footer)
                .middleware(ensure_permission("footer.view"));
            route
                .post("/footer/update", global_content::update_footer)
                .middleware(ensure_permission("footer.edit"));

            route
                .get("/orders", orders::index)
                .middleware(ensure_permission("orders.view"));
            route
                .post("/orders/{id}/status", orders::update_status)
                .middleware(ensure_permission("orders.update_status"));

            route
                .get("/users", users::index)
                .middleware(ensure_permission("users.view"));
            route
                .get("/users/create", users::create)
                .middleware(ensure_permission("users.create"));
            route
                .post("/users", users::store)
                .middleware(ensure_permission("users.create"));
            route
                .get("/users/{id}/edit", users::edit)
                .middleware(ensure_permission("users.edit"));
            route
                .put("/users/{id}/update", users::update)
                .middleware(ensure_permission("users.edit"));
            route
                .post("/users/{id}/suspend", users::suspend)
                .middleware(ensure_permission("users.suspend"));
            route
                .post("/users/{id}/reactivate", users::reactivate)
                .middleware(ensure_permission("users.suspend"));
            route
                .post("/users/{id}/delete", users::destroy)
                .middleware(ensure_permission("users.delete"));
            route
                .post("/users/{id}/permissions", users::update_permissions)
                .middleware(ensure_permission("permissions.assign"));

            route
                .get("/roles", roles::index)
                .middleware(ensure_permission("roles.view"));
            route
                .get("/roles/create", roles::create)
                .middleware(ensure_permission("roles.create"));
            route
                .post("/roles", roles::store)
                .middleware(ensure_permission("roles.create"));
            route
                .get("/roles/{id}/edit", roles::edit)
                .middleware(ensure_permission("roles.edit"));
            route
                .put("/roles/{id}/update", roles::update)
                .middleware(ensure_permission("roles.edit"));
            route
                .post("/roles/{id}/delete", roles::destroy)
                .middleware(ensure_permission("roles.delete"));

            route
                .get("/audit", audit::index)
                .middleware(ensure_permission("audit.view"));
            route
                .get("/audit/export", audit::export)
                .middleware(ensure_permission("audit.export"));

            route
                .get("/pages", pages::index)
                .middleware(ensure_permission("pages.view"));
            route
                .get("/pages/create", pages::create)
                .middleware(ensure_permission("pages.create"));
            route
                .post("/pages", pages::store)
                .middleware(ensure_permission("pages.create"));
            route
                .get("/pages/{id}/edit", pages::edit)
                .middleware(ensure_permission("pages.edit"));
            route
                .put("/pages/{id}/update", pages::update)
                .middleware(ensure_permission("pages.edit"));
            route
                .post("/pages/{id}/delete", pages::destroy)
                .middleware(ensure_permission("pages.delete"));

            route
                .get("/blogs", blogs::index)
                .middleware(ensure_permission("blogs.view"));
            route
                .get("/blogs/create", blogs::create)
                .middleware(ensure_permission("blogs.create"));
            route
                .post("/blogs", blogs::store)
                .middleware(ensure_permission("blogs.create"));
            route
                .get("/blogs/{id}/edit", blogs::edit)
                .middleware(ensure_permission("blogs.edit"));
            route
                .put("/blogs/{id}/update", blogs::update)
                .middleware(ensure_permission("blogs.edit"));
            route
                .post("/blogs/{id}/delete", blogs::destroy)
                .middleware(ensure_permission("blogs.delete"));

            route
                .get("/media", media::index)
                .middleware(ensure_permission("media.view"));
            route
                .get("/media/library", media::library)
                .middleware(ensure_permission("media.view"));
            route
                .post("/media/library/upload", media::store_library_upload)
                .middleware(ensure_permission("media.upload"));
            route
                .get("/media/{id}/preview", media::preview)
                .middleware(ensure_permission("media.view"));
            route
                .get("/media/{id}/download", media::download)
                .middleware(ensure_permission("media.view"));
            route
                .post("/media", media::store)
                .middleware(ensure_permission("media.upload"));
            route
                .post("/media/{id}/delete", media::destroy)
                .middleware(ensure_permission("media.delete"));

            route
                .get("/settings", settings::index)
                .middleware(ensure_permission("settings.view"));
            route
                .post("/settings", settings::store)
                .middleware(ensure_permission("settings.edit"));
            route
                .put("/settings/{id}/update", settings::update)
                .middleware(ensure_permission("settings.edit"));
            route
                .post("/settings/{id}/delete", settings::destroy)
                .middleware(ensure_permission("settings.edit"));

            route
                .get("/products", products::index)
                .middleware(ensure_permission("products.view"));
            route
                .get("/products/create", products::create)
                .middleware(ensure_permission("products.create"));
            route
                .post("/products", products::store)
                .middleware(ensure_permission("products.create"));
            route
                .get("/products/{id}/edit", products::edit)
                .middleware(ensure_permission("products.edit"));
            route
                .put("/products/{id}/update", products::update)
                .middleware(ensure_permission("products.edit"));
            route
                .post("/products/{id}/delete", products::destroy)
                .middleware(ensure_permission("products.delete"));
            route
                .post("/products/{id}/images", products::attach_image)
                .middleware(ensure_permission("products.edit"));
            route
                .post("/products/{id}/images/upload", products::upload_image)
                .middleware(ensure_permission("products.edit"));
            route
                .put("/product-images/{image_id}/update", products::update_image)
                .middleware(ensure_permission("products.edit"));
            route
                .post("/product-images/{image_id}/delete", products::delete_image)
                .middleware(ensure_permission("products.edit"));
        });
}
