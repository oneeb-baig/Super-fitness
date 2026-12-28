use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::view::View;

use crate::models::{Brand, Category, MediaAsset, Page, Product, User};

#[laravel::auth::page(home)]
pub async fn show(user: Authenticated<User>) -> laravel::Result<View> {
    let products = Product::query().count().await?;
    let categories = Category::query().count().await?;
    let brands = Brand::query().count().await?;
    let pages = Page::query().count().await?;
    let media = MediaAsset::query().count().await?;
    let recent_products = Product::query()
        .order_by(Product::created_at.desc())
        .order_by(Product::id.desc())
        .limit(5)
        .get()
        .await?;

    Ok(view(
        "admin.dashboard",
        data! {
            page => "dashboard",
            name => user.name.clone(),
            products,
            categories,
            brands,
            pages,
            media,
            recent_products,
        },
    ))
}
