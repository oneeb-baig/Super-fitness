use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::view::View;

use crate::models::{Blog, Brand, Category, MediaAsset, Page, Product, User};
use crate::rbac;

#[laravel::auth::page(home)]
pub async fn show(auth: Auth<User>) -> laravel::Result<View> {
    let user = auth.user().await?.or_abort(401)?;
    let can_products = rbac::has_permission(&user, "products.view").await?;
    let can_categories = rbac::has_permission(&user, "categories.view").await?;
    let can_brands = rbac::has_permission(&user, "brands.view").await?;
    let can_pages = rbac::has_permission(&user, "pages.view").await?;
    let can_blogs = rbac::has_permission(&user, "blogs.view").await?;
    let can_media = rbac::has_permission(&user, "media.view").await?;

    let products = if can_products {
        Product::query().count().await?
    } else {
        0
    };
    let categories = if can_categories {
        Category::query().count().await?
    } else {
        0
    };
    let brands = if can_brands {
        Brand::query().count().await?
    } else {
        0
    };
    let pages = if can_pages {
        Page::query().count().await?
    } else {
        0
    };
    let blogs = if can_blogs {
        Blog::query().count().await?
    } else {
        0
    };
    let media = if can_media {
        MediaAsset::query().count().await?
    } else {
        0
    };
    let recent_products = if can_products {
        Product::query()
            .order_by(Product::created_at.desc())
            .order_by(Product::id.desc())
            .limit(5)
            .get()
            .await?
    } else {
        Vec::new()
    };

    Ok(view(
        "admin.dashboard",
        data! {
            page => "dashboard",
            name => user.name.clone(),
            products,
            categories,
            brands,
            pages,
            blogs,
            media,
            recent_products,
        },
    ))
}
