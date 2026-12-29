use std::collections::BTreeMap;

use axum::extract::Query as AxumQuery;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::blogs;
use crate::catalog::{self, CatalogQuery};
use crate::cms::api as cms_api;
use crate::contracts::{
    BlogResponse, BrandResponse, CatalogListResponse, CategoryResponse, ConditionResponse,
    GlobalContentResponse, PageResponse, ProductResponse,
};
use crate::orders;

pub fn routes(route: &mut Router) {
    route.get("/version", version);
    route.get("/v1/products", products);
    route.get("/v1/products/{slug}", product);
    route
        .post("/v1/orders", orders::store)
        .middleware(Throttle::per_minute(10));
    route.get("/v1/categories", categories);
    route.get("/v1/brands", brands);
    route.get("/v1/conditions", conditions);
    route.get("/v1/blogs", blog_list);
    route.get("/v1/blogs/{slug}", blog);
    route.get("/v1/pages", pages);
    route.get("/v1/pages/home", home_page);
    route.get("/v1/pages/{slug}", page);
    route.get("/v1/global/{key}", global_content);
    route.get("/v1/header", header);
    route.get("/v1/footer", footer);
}

async fn version() -> Json<BTreeMap<&'static str, &'static str>> {
    Json(BTreeMap::from([
        ("name", "super-fitness"),
        ("version", env!("CARGO_PKG_VERSION")),
    ]))
}

async fn products(
    AxumQuery(pairs): AxumQuery<Vec<(String, String)>>,
) -> laravel::Result<Json<CatalogListResponse>> {
    Ok(Json(
        catalog::list_products(CatalogQuery::from_pairs(pairs)).await?,
    ))
}

async fn product(Params(slug): Params<String>) -> laravel::Result<Json<ProductResponse>> {
    let product = catalog::get_product(&slug).await?.or_abort(404)?;
    Ok(Json(product))
}

async fn categories() -> laravel::Result<Json<Vec<CategoryResponse>>> {
    Ok(Json(catalog::list_categories().await?))
}

async fn brands() -> laravel::Result<Json<Vec<BrandResponse>>> {
    Ok(Json(catalog::list_brands().await?))
}

async fn conditions() -> laravel::Result<Json<Vec<ConditionResponse>>> {
    Ok(Json(catalog::list_conditions().await?))
}

async fn blog_list() -> laravel::Result<Json<Vec<BlogResponse>>> {
    Ok(Json(blogs::list_published().await?))
}

async fn blog(Params(slug): Params<String>) -> laravel::Result<Json<BlogResponse>> {
    let blog = blogs::get_published(&slug).await?.or_abort(404)?;
    Ok(Json(blog))
}

async fn pages() -> laravel::Result<Json<Vec<PageResponse>>> {
    Ok(Json(cms_api::list_pages().await?))
}

async fn home_page() -> laravel::Result<Json<PageResponse>> {
    let page = cms_api::get_page("home").await?.or_abort(404)?;
    Ok(Json(page))
}

async fn page(Params(slug): Params<String>) -> laravel::Result<Json<PageResponse>> {
    let page = cms_api::get_page(&slug).await?.or_abort(404)?;
    Ok(Json(page))
}

async fn global_content(
    Params(key): Params<String>,
) -> laravel::Result<Json<GlobalContentResponse>> {
    let content = cms_api::get_global(&key).await?.or_abort(404)?;
    Ok(Json(content))
}

async fn header() -> laravel::Result<Json<GlobalContentResponse>> {
    let content = cms_api::get_global("header").await?.or_abort(404)?;
    Ok(Json(content))
}

async fn footer() -> laravel::Result<Json<GlobalContentResponse>> {
    let content = cms_api::get_global("footer").await?.or_abort(404)?;
    Ok(Json(content))
}
