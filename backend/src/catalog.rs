use std::collections::BTreeMap;

use laravel::db::{self, col};
use laravel::time::Timestamp;

use crate::contracts::{
    BrandResponse, CatalogListResponse, CategoryResponse, ConditionResponse, FacetResponse,
    FilterOption, PageResponse, PaginationMeta, ProductImageResponse, ProductResponse, SeoResponse,
};

const MAX_PER_PAGE: u64 = 100;
const PRICE_UNDER_5000_MAX: i64 = 500_000;
const PRICE_OVER_10000_MIN: i64 = 1_000_000;

pub struct CatalogQuery {
    pub q: String,
    pub category: Vec<String>,
    pub brand: Vec<String>,
    pub condition: Vec<String>,
    pub price: Vec<String>,
    pub page: String,
    pub per_page: String,
    pub limit: Option<String>,
    pub sort: String,
    pub availability: Option<String>,
}

impl Default for CatalogQuery {
    fn default() -> Self {
        Self {
            q: String::new(),
            category: Vec::new(),
            brand: Vec::new(),
            condition: Vec::new(),
            price: Vec::new(),
            page: "1".to_owned(),
            per_page: "24".to_owned(),
            limit: None,
            sort: "featured".to_owned(),
            availability: None,
        }
    }
}

impl CatalogQuery {
    pub fn from_pairs(pairs: impl IntoIterator<Item = (String, String)>) -> Self {
        let mut query = Self::default();
        for (key, value) in pairs {
            let base = key.split('[').next().unwrap_or(&key);
            match base {
                "q" => query.q = value,
                "category" => query.category.push(value),
                "brand" => query.brand.push(value),
                "condition" => query.condition.push(value),
                "price" => query.price.push(value),
                "page" => query.page = value,
                "per_page" => query.per_page = value,
                "limit" => query.limit = Some(value),
                "sort" => query.sort = value,
                "availability" => query.availability = Some(value),
                _ => {}
            }
        }
        query
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FilterGroup {
    None,
    Category,
    Brand,
    Condition,
    Price,
    Availability,
}

#[derive(Clone, Copy)]
enum Sort {
    Featured,
    Newest,
    PriceAsc,
    PriceDesc,
    NameAsc,
    NameDesc,
}

struct Filters {
    search: String,
    categories: Vec<String>,
    brands: Vec<String>,
    conditions: Vec<String>,
    prices: Vec<String>,
    availability: Option<String>,
    page: u64,
    per_page: u64,
    sort: Sort,
}

impl Filters {
    async fn new(query: &CatalogQuery) -> laravel::Result<Self> {
        let page = parse_positive(&query.page, "page")?;
        let per_page = match query.limit.as_deref() {
            Some(limit) => parse_positive(limit, "limit")?,
            None => parse_positive(&query.per_page, "per_page")?,
        };
        if per_page > MAX_PER_PAGE {
            return Err(laravel::abort_with(
                400,
                format!("The per_page field must not exceed {MAX_PER_PAGE}."),
            ));
        }

        let sort = match query.sort.trim() {
            "featured" => Sort::Featured,
            "newest" => Sort::Newest,
            "price_asc" => Sort::PriceAsc,
            "price_desc" => Sort::PriceDesc,
            "name_asc" => Sort::NameAsc,
            "name_desc" => Sort::NameDesc,
            _ => {
                return Err(laravel::abort_with(
                    400,
                    "The sort field contains an unsupported value.",
                ));
            }
        };

        let conditions = normalize_list(&query.condition);
        if !conditions.is_empty() {
            let known_conditions: Vec<ConditionRow> = db::table("conditions")
                .filter(col("slug").is_in(&conditions))
                .select(["id", "name", "slug"])
                .get()
                .await?;
            for condition in &conditions {
                if !known_conditions.iter().any(|row| row.slug == *condition) {
                    return Err(laravel::abort_with(
                        400,
                        "The condition field contains an unsupported value.",
                    ));
                }
            }
        }

        let prices = normalize_list(&query.price);
        for price in &prices {
            if !["under_5000", "5000_10000", "over_10000", "call_for_price"]
                .contains(&price.as_str())
            {
                return Err(laravel::abort_with(
                    400,
                    "The price field contains an unsupported value.",
                ));
            }
        }

        let availability = query
            .availability
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        if let Some(value) = availability.as_deref()
            && !["available", "unavailable"].contains(&value)
        {
            return Err(laravel::abort_with(
                400,
                "The availability field contains an unsupported value.",
            ));
        }

        Ok(Self {
            search: query.q.trim().to_owned(),
            categories: normalize_list(&query.category),
            brands: normalize_list(&query.brand),
            conditions,
            prices,
            availability,
            page,
            per_page,
            sort,
        })
    }
}

fn parse_positive(value: &str, field: &str) -> laravel::Result<u64> {
    let parsed = value.trim().parse::<u64>().map_err(|_| {
        laravel::abort_with(
            400,
            format!("The {field} field must be a positive integer."),
        )
    })?;
    if parsed == 0 {
        return Err(laravel::abort_with(
            400,
            format!("The {field} field must be a positive integer."),
        ));
    }
    Ok(parsed)
}

fn normalize_list(values: &[String]) -> Vec<String> {
    let mut normalized = Vec::new();
    for value in values {
        for part in value.split(',') {
            let part = part.trim();
            if !part.is_empty() && !normalized.iter().any(|item| item == part) {
                normalized.push(part.to_owned());
            }
        }
    }
    normalized
}

fn product_base() -> db::Builder {
    db::table("products as p")
        .join("categories as c", col("c.id").eq(col("p.category_id")))
        .join("brands as b", col("b.id").eq(col("p.brand_id")))
        .join("conditions as k", col("k.id").eq(col("p.condition_id")))
        .filter(col("p.status").eq("published"))
}

fn filtered_query(filters: &Filters, ignore: FilterGroup) -> db::Builder {
    let mut query = product_base();

    if !filters.search.is_empty() {
        query = query.filter(db::any([
            col("p.name").contains(&filters.search),
            col("p.sku").contains(&filters.search),
            col("p.short_description").contains(&filters.search),
            col("c.name").contains(&filters.search),
            col("b.name").contains(&filters.search),
        ]));
    }

    if ignore != FilterGroup::Category && !filters.categories.is_empty() {
        query = query.filter(col("c.slug").is_in(&filters.categories));
    }
    if ignore != FilterGroup::Brand && !filters.brands.is_empty() {
        query = query.filter(col("b.slug").is_in(&filters.brands));
    }
    if ignore != FilterGroup::Condition && !filters.conditions.is_empty() {
        query = query.filter(col("k.slug").is_in(&filters.conditions));
    }
    if ignore != FilterGroup::Price && !filters.prices.is_empty() {
        let mut price_conditions = Vec::new();
        for price in &filters.prices {
            match price.as_str() {
                "under_5000" => {
                    price_conditions.push(col("p.price_minor").lt(PRICE_UNDER_5000_MAX))
                }
                "5000_10000" => price_conditions.push(
                    col("p.price_minor").ge(PRICE_UNDER_5000_MAX)
                        & col("p.price_minor").le(PRICE_OVER_10000_MIN),
                ),
                "over_10000" => {
                    price_conditions.push(col("p.price_minor").gt(PRICE_OVER_10000_MIN))
                }
                "call_for_price" => {
                    price_conditions.push(col("p.price_type").eq("call_for_price"));
                }
                _ => {}
            }
        }
        query = query.filter(db::any(price_conditions));
    }
    if ignore != FilterGroup::Availability
        && let Some(availability) = filters.availability.as_deref()
    {
        query = query.filter(col("p.availability").eq(availability));
    }

    query
}

fn product_rows(query: db::Builder) -> db::Builder {
    query
        .left_join(
            "media_assets as category_media",
            col("category_media.id").eq(col("c.image_media_id"))
                & col("category_media.visibility").eq("public"),
        )
        .left_join(
            "media_assets as og_media",
            col("og_media.id").eq(col("p.og_image_media_id"))
                & col("og_media.visibility").eq("public"),
        )
        .select([
            "p.id",
            "p.sku",
            "p.slug",
            "p.name",
            "p.short_description",
            "p.description",
            "p.category_id",
            "c.name as category_name",
            "c.slug as category_slug",
            "c.subtitle as category_subtitle",
            "category_media.id as category_image_id",
            "category_media.public_url as category_image_url",
            "p.brand_id",
            "b.name as brand_name",
            "b.slug as brand_slug",
            "k.slug as condition_slug",
            "p.price_minor",
            "p.currency",
            "p.price_type",
            "p.stock_quantity",
            "p.stock_status",
            "p.availability",
            "p.featured",
            "p.specifications",
            "p.seo_title",
            "p.seo_description",
            "p.canonical_url",
            "p.og_title",
            "p.og_description",
            "og_media.id as og_image_id",
            "og_media.public_url as og_image_url",
            "p.published_at",
            "p.created_at",
            "p.updated_at",
        ])
}

fn sorted(query: db::Builder, sort: Sort) -> db::Builder {
    match sort {
        Sort::Featured => query
            .order_by(col("p.featured").desc())
            .order_by(col("p.created_at").desc())
            .order_by("p.id"),
        Sort::Newest => query.order_by(col("p.created_at").desc()).order_by("p.id"),
        Sort::PriceAsc => query
            .in_order_of("p.price_type", ["fixed", "call_for_price"])
            .order_by(col("p.price_minor"))
            .order_by("p.name")
            .order_by("p.id"),
        Sort::PriceDesc => query
            .in_order_of("p.price_type", ["fixed", "call_for_price"])
            .order_by(col("p.price_minor").desc())
            .order_by("p.name")
            .order_by("p.id"),
        Sort::NameAsc => query.order_by("p.name").order_by("p.id"),
        Sort::NameDesc => query.order_by(col("p.name").desc()).order_by("p.id"),
    }
}

#[derive(db::FromRow)]
struct ProductRow {
    id: i64,
    sku: String,
    slug: String,
    name: String,
    short_description: Option<String>,
    description: Option<String>,
    category_id: i64,
    category_name: String,
    category_slug: String,
    category_subtitle: Option<String>,
    category_image_id: Option<i64>,
    category_image_url: Option<String>,
    brand_id: i64,
    brand_name: String,
    brand_slug: String,
    condition_slug: String,
    price_minor: Option<i64>,
    currency: String,
    price_type: String,
    stock_quantity: i64,
    stock_status: String,
    availability: String,
    featured: bool,
    specifications: db::Json<BTreeMap<String, String>>,
    seo_title: Option<String>,
    seo_description: Option<String>,
    canonical_url: Option<String>,
    og_title: Option<String>,
    og_description: Option<String>,
    og_image_id: Option<i64>,
    og_image_url: Option<String>,
    published_at: Option<Timestamp>,
    created_at: Timestamp,
    updated_at: Timestamp,
}

#[derive(db::FromRow)]
struct CategoryRow {
    id: i64,
    name: String,
    slug: String,
    subtitle: Option<String>,
    image_id: Option<i64>,
    image_url: Option<String>,
}

#[derive(db::FromRow)]
struct BrandRow {
    id: i64,
    name: String,
    slug: String,
}

#[derive(db::FromRow)]
struct ConditionRow {
    id: i64,
    name: String,
    slug: String,
}

#[derive(db::FromRow)]
struct FacetRow {
    slug: String,
    count: u64,
}

#[derive(db::FromRow)]
struct IdCountRow {
    id: i64,
    count: u64,
}

#[derive(db::FromRow)]
struct PriceRow {
    price_minor: Option<i64>,
    price_type: String,
}

#[derive(db::FromRow, Clone)]
struct ImageRow {
    product_id: i64,
    id: i64,
    media_id: i64,
    public_url: Option<String>,
    position: i64,
    is_primary: bool,
    alt_text: Option<String>,
}

#[derive(db::FromRow)]
struct PageRow {
    id: i64,
    title: String,
    slug: String,
    body: Option<String>,
    seo_title: Option<String>,
    seo_description: Option<String>,
    created_at: Timestamp,
    updated_at: Timestamp,
}

pub async fn list_products(query: CatalogQuery) -> laravel::Result<CatalogListResponse> {
    let filters = Filters::new(&query).await?;
    let categories = category_rows().await?;
    let brands = brand_rows().await?;
    let conditions = condition_rows().await?;
    let category_counts = category_listing_counts().await?;

    let total = filtered_query(&filters, FilterGroup::None).count().await?;
    let rows: Vec<ProductRow> = sorted(
        product_rows(filtered_query(&filters, FilterGroup::None)),
        filters.sort,
    )
    .for_page(filters.page, filters.per_page)
    .get()
    .await?;

    let images = public_images(&rows.iter().map(|row| row.id).collect::<Vec<i64>>()).await?;
    let image_map = group_images(images);
    let data = rows
        .into_iter()
        .map(|row| product_response(row, &image_map, &category_counts))
        .collect();
    let facets = build_facets(&filters, &categories, &brands, &conditions).await?;
    let last_page = total.div_ceil(filters.per_page).max(1);

    Ok(CatalogListResponse {
        data,
        meta: PaginationMeta {
            page: filters.page,
            per_page: filters.per_page,
            total,
            last_page,
            has_more_pages: filters.page < last_page,
        },
        filters: facets,
    })
}

pub async fn get_product(slug: &str) -> laravel::Result<Option<ProductResponse>> {
    let row: Option<ProductRow> = product_rows(product_base().filter(col("p.slug").eq(slug)))
        .first()
        .await?;
    let Some(row) = row else {
        return Ok(None);
    };

    let images = public_images(&[row.id]).await?;
    let image_map = group_images(images);
    let category_counts = category_listing_counts().await?;
    Ok(Some(product_response(row, &image_map, &category_counts)))
}

pub async fn list_categories() -> laravel::Result<Vec<CategoryResponse>> {
    let counts = category_listing_counts().await?;
    Ok(category_rows()
        .await?
        .into_iter()
        .map(|row| CategoryResponse {
            id: row.id.to_string(),
            name: row.name,
            slug: row.slug,
            image: optional_media_url(row.image_id, row.image_url).unwrap_or_default(),
            listing_count: counts.get(&row.id).copied().unwrap_or(0),
            subtitle: row.subtitle,
        })
        .collect())
}

pub async fn list_brands() -> laravel::Result<Vec<BrandResponse>> {
    Ok(brand_rows()
        .await?
        .into_iter()
        .map(|row| BrandResponse {
            id: row.id.to_string(),
            name: row.name,
            slug: row.slug,
        })
        .collect())
}

pub async fn list_conditions() -> laravel::Result<Vec<ConditionResponse>> {
    Ok(condition_rows()
        .await?
        .into_iter()
        .map(|row| ConditionResponse {
            id: row.id.to_string(),
            name: row.name,
            slug: row.slug,
        })
        .collect())
}

pub async fn get_page(slug: &str) -> laravel::Result<Option<PageResponse>> {
    let row: Option<PageRow> = db::table("pages")
        .filter(col("slug").eq(slug))
        .filter(col("status").eq("published"))
        .first()
        .await?;
    let Some(row) = row else {
        return Ok(None);
    };

    Ok(Some(PageResponse {
        id: row.id.to_string(),
        title: row.title,
        slug: row.slug,
        body: row.body,
        seo: SeoResponse {
            title: row.seo_title,
            description: row.seo_description,
            canonical_url: None,
            og_title: None,
            og_description: None,
            og_image: None,
        },
        created_at: row.created_at,
        updated_at: row.updated_at,
    }))
}

async fn category_rows() -> laravel::Result<Vec<CategoryRow>> {
    db::table("categories as c")
        .left_join(
            "media_assets as m",
            col("m.id").eq(col("c.image_media_id")) & col("m.visibility").eq("public"),
        )
        .select([
            "c.id",
            "c.name",
            "c.slug",
            "c.subtitle",
            "m.id as image_id",
            "m.public_url as image_url",
        ])
        .order_by("c.name")
        .get()
        .await
}

async fn brand_rows() -> laravel::Result<Vec<BrandRow>> {
    db::table("brands").order_by("name").get().await
}

async fn condition_rows() -> laravel::Result<Vec<ConditionRow>> {
    db::table("conditions")
        .order_by("sort_order")
        .order_by("name")
        .get()
        .await
}

async fn category_listing_counts() -> laravel::Result<BTreeMap<i64, u64>> {
    let rows: Vec<IdCountRow> = db::table("products")
        .filter(col("status").eq("published"))
        .select([
            col("category_id").alias("id"),
            col("*").count().alias("count"),
        ])
        .group_by([col("category_id")])
        .get()
        .await?;
    Ok(rows.into_iter().map(|row| (row.id, row.count)).collect())
}

async fn public_images(product_ids: &[i64]) -> laravel::Result<Vec<ImageRow>> {
    if product_ids.is_empty() {
        return Ok(Vec::new());
    }

    db::table("product_images as pi")
        .join(
            "media_assets as m",
            col("m.id").eq(col("pi.media_asset_id")) & col("m.visibility").eq("public"),
        )
        .filter(col("pi.product_id").is_in(product_ids))
        .select([
            "pi.product_id",
            "pi.id",
            "m.id as media_id",
            "m.public_url",
            "pi.position",
            "pi.is_primary",
            "pi.alt_text",
        ])
        .order_by("pi.product_id")
        .order_by("pi.position")
        .order_by("pi.id")
        .get()
        .await
}

fn group_images(images: Vec<ImageRow>) -> BTreeMap<i64, Vec<ImageRow>> {
    let mut grouped = BTreeMap::new();
    for image in images {
        grouped
            .entry(image.product_id)
            .or_insert_with(Vec::new)
            .push(image);
    }
    grouped
}

async fn facet_counts(
    filters: &Filters,
    ignore: FilterGroup,
    column: &str,
) -> laravel::Result<BTreeMap<String, u64>> {
    let rows: Vec<FacetRow> = filtered_query(filters, ignore)
        .select((col(column).alias("slug"), col("*").count().alias("count")))
        .group_by([col(column)])
        .get()
        .await?;
    Ok(rows.into_iter().map(|row| (row.slug, row.count)).collect())
}

async fn price_facet_counts(filters: &Filters) -> laravel::Result<BTreeMap<String, u64>> {
    let rows: Vec<PriceRow> = filtered_query(filters, FilterGroup::Price)
        .select(["p.price_minor", "p.price_type"])
        .get()
        .await?;
    let mut counts = BTreeMap::new();
    for row in rows {
        let range = price_range(&row.price_type, row.price_minor);
        *counts.entry(range.to_owned()).or_insert(0) += 1;
    }
    Ok(counts)
}

fn price_range(price_type: &str, price_minor: Option<i64>) -> &'static str {
    if price_type == "call_for_price" || price_minor.is_none() {
        return "call_for_price";
    }
    let price = price_minor.expect("numeric price was checked");
    if price < PRICE_UNDER_5000_MAX {
        "under_5000"
    } else if price <= PRICE_OVER_10000_MIN {
        "5000_10000"
    } else {
        "over_10000"
    }
}

async fn build_facets(
    filters: &Filters,
    categories: &[CategoryRow],
    brands: &[BrandRow],
    conditions: &[ConditionRow],
) -> laravel::Result<FacetResponse> {
    let category_counts = facet_counts(filters, FilterGroup::Category, "c.slug").await?;
    let brand_counts = facet_counts(filters, FilterGroup::Brand, "b.slug").await?;
    let condition_counts = facet_counts(filters, FilterGroup::Condition, "k.slug").await?;
    let price_counts = price_facet_counts(filters).await?;
    let availability_counts =
        facet_counts(filters, FilterGroup::Availability, "p.availability").await?;

    let category_options = options_with_counts(
        categories
            .iter()
            .map(|row| (row.slug.clone(), row.name.clone())),
        &category_counts,
        &filters.categories,
    );
    let brand_options = options_with_counts(
        brands
            .iter()
            .map(|row| (row.slug.clone(), row.name.clone())),
        &brand_counts,
        &filters.brands,
    );
    let condition_options = options_with_counts(
        conditions
            .iter()
            .map(|row| (row.slug.clone(), row.name.clone())),
        &condition_counts,
        &filters.conditions,
    );
    let price_options = options_with_counts(
        [
            ("under_5000", "Under $5,000"),
            ("5000_10000", "$5,000–$10,000"),
            ("over_10000", "Over $10,000"),
            ("call_for_price", "Call for price"),
        ]
        .into_iter()
        .map(|(value, label)| (value.to_owned(), label.to_owned())),
        &price_counts,
        &filters.prices,
    );
    let selected_availability: Vec<String> = filters.availability.iter().cloned().collect();
    let availability_options = options_with_counts(
        [("available", "Available"), ("unavailable", "Unavailable")]
            .into_iter()
            .map(|(value, label)| (value.to_owned(), label.to_owned())),
        &availability_counts,
        &selected_availability,
    );

    Ok(FacetResponse {
        categories: category_options,
        brands: brand_options,
        conditions: condition_options,
        prices: price_options,
        availability: availability_options,
    })
}

fn options_with_counts(
    options: impl IntoIterator<Item = (String, String)>,
    counts: &BTreeMap<String, u64>,
    selected: &[String],
) -> Vec<FilterOption> {
    let mut result: Vec<FilterOption> = options
        .into_iter()
        .map(|(value, label)| FilterOption {
            count: counts.get(&value).copied().unwrap_or(0),
            selected: selected.iter().any(|item| item == &value),
            value,
            label,
        })
        .collect();

    for value in selected {
        if !result.iter().any(|option| option.value == *value) {
            result.push(FilterOption {
                value: value.clone(),
                label: value.clone(),
                count: 0,
                selected: true,
            });
        }
    }
    result
}

fn product_response(
    row: ProductRow,
    image_map: &BTreeMap<i64, Vec<ImageRow>>,
    category_counts: &BTreeMap<i64, u64>,
) -> ProductResponse {
    let images: Vec<ProductImageResponse> = image_map
        .get(&row.id)
        .into_iter()
        .flatten()
        .map(|image| ProductImageResponse {
            id: image.id.to_string(),
            url: media_url(image.media_id, image.public_url.clone()),
            alt_text: image.alt_text.clone().unwrap_or_else(|| row.name.clone()),
            position: image.position,
            is_primary: image.is_primary,
        })
        .collect();
    let primary = images
        .iter()
        .find(|image| image.is_primary)
        .or_else(|| images.first());
    let image = primary.map(|image| image.url.clone()).unwrap_or_default();
    let image_alt = primary
        .map(|image| image.alt_text.clone())
        .unwrap_or_else(|| row.name.clone());
    let category = CategoryResponse {
        id: row.category_id.to_string(),
        name: row.category_name.clone(),
        slug: row.category_slug.clone(),
        image: optional_media_url(row.category_image_id, row.category_image_url.clone())
            .unwrap_or_default(),
        listing_count: category_counts.get(&row.category_id).copied().unwrap_or(0),
        subtitle: row.category_subtitle.clone(),
    };
    let brand = BrandResponse {
        id: row.brand_id.to_string(),
        name: row.brand_name.clone(),
        slug: row.brand_slug.clone(),
    };
    let seo = SeoResponse {
        title: row.seo_title.clone(),
        description: row.seo_description.clone(),
        canonical_url: row.canonical_url.clone(),
        og_title: row.og_title.clone(),
        og_description: row.og_description.clone(),
        og_image: optional_media_url(row.og_image_id, row.og_image_url.clone()),
    };

    ProductResponse {
        id: row.id.to_string(),
        sku: row.sku,
        slug: row.slug,
        name: row.name,
        short_description: row.short_description,
        description: row.description,
        brand,
        category,
        condition: row.condition_slug,
        price: row.price_minor.map(|minor| minor as f64 / 100.0),
        price_minor: row.price_minor,
        price_type: row.price_type,
        currency: row.currency,
        stock_quantity: row.stock_quantity,
        stock_status: row.stock_status,
        availability: row.availability,
        featured: row.featured,
        image,
        image_alt,
        images,
        specifications: row.specifications.0,
        seo,
        created_at: row.created_at,
        updated_at: row.updated_at,
        published_at: row.published_at,
    }
}

fn media_url(id: i64, public_url: Option<String>) -> String {
    public_url.unwrap_or_else(|| format!("/media/{id}"))
}

fn optional_media_url(id: Option<i64>, public_url: Option<String>) -> Option<String> {
    id.map(|id| media_url(id, public_url))
}
