use app::models::User;
use laravel::db::{self, col, values};
use laravel::hash;
use laravel::testing::prelude::*;

#[derive(db::FromRow)]
struct StoredOrder {
    id: i64,
    email: String,
    total_minor: i64,
    status: String,
    phone: Option<String>,
}

#[derive(db::FromRow)]
struct StoredItem {
    product_id: i64,
    sku: String,
    unit_price_minor: i64,
    quantity: i64,
    line_total_minor: i64,
}

async fn seed_product(
    slug: &str,
    status: &str,
    availability: &str,
    price_type: &str,
) -> laravel::Result<i64> {
    let category_id = db::table("categories")
        .insert_get_id(
            values! {
                name: "Strength",
                slug: format!("category-{slug}"),
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await?;
    let brand_id = db::table("brands")
        .insert_get_id(
            values! {
                name: "Technogym",
                slug: format!("brand-{slug}"),
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await?;
    let condition_id = db::table("conditions")
        .insert_get_id(
            values! {
                name: "New",
                slug: format!("condition-{slug}"),
                sort_order: 10,
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await?;
    let price_minor = if price_type == "fixed" {
        Some(125_000_i64)
    } else {
        None
    };
    let published_at = (status == "published").then(laravel::now);

    db::table("products")
        .insert_get_id(
            values! {
                sku: format!("SKU-{slug}"),
                slug: slug.to_owned(),
                name: format!("Product {slug}"),
                category_id: category_id,
                brand_id: brand_id,
                condition_id: condition_id,
                price_minor: price_minor,
                price_type: price_type.to_owned(),
                currency: "USD",
                stock_quantity: 4,
                stock_status: "in_stock",
                availability: availability.to_owned(),
                status: status.to_owned(),
                published_at: published_at,
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await
}

async fn make_admin(app: &Application) -> laravel::Result<User> {
    let password = app
        .scope(async || hash::make("secret-password").await)
        .await?;
    let id = db::table("users")
        .insert_get_id(
            values! {
                name: "Order Admin",
                email: "orders-admin@example.com",
                is_admin: true,
                password: password,
                created_at: laravel::now(),
                updated_at: laravel::now(),
            },
            "id",
        )
        .await?;
    User::find_or_fail(id).await
}

#[laravel::test]
async fn order_requests_store_database_snapshots_and_render_in_cms(
    app: Application,
) -> laravel::Result<()> {
    let product_id = seed_product("published-order", "published", "available", "fixed").await?;
    let response = app
        .post("/api/v1/orders")
        .json(json!({
            "product_id": product_id,
            "customer_name": "Jane Customer",
            "email": "JANE@EXAMPLE.COM",
            "phone": "202 555 0147",
            "phone_country_code": "+1",
            "notes": "Please call before delivery.",
            "quantity": 2,
            "price_minor": 1
        }))
        .await;
    response
        .assert_ok()
        .assert_json_path("status", "pending_review")
        .assert_json_path("productName", "Product published-order")
        .assert_json_path("quantity", 2)
        .assert_json_path("totalMinor", 250_000)
        .assert_json_path("currency", "USD");
    let body = response.json();
    let order_number = body["orderNumber"]
        .as_str()
        .expect("order number")
        .to_owned();

    let order: StoredOrder = db::table("orders")
        .filter(col("order_number").eq(&order_number))
        .first()
        .await?
        .expect("stored order");
    assert_eq!(order.email, "jane@example.com");
    assert_eq!(order.total_minor, 250_000);
    assert_eq!(order.status, "pending_review");
    assert_eq!(order.phone, Some("+12025550147".to_owned()));
    let item: StoredItem = db::table("order_items")
        .filter(col("order_id").eq(order.id))
        .first()
        .await?
        .expect("stored order item");
    assert_eq!(item.product_id, product_id);
    assert_eq!(item.sku, "SKU-published-order");
    assert_eq!(item.unit_price_minor, 125_000);
    assert_eq!(item.quantity, 2);
    assert_eq!(item.line_total_minor, 250_000);

    let admin = make_admin(&app).await?;
    app.get("/admin/orders")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Jane Customer")
        .assert_see("jane@example.com")
        .assert_see("+12025550147")
        .assert_see("Please call before delivery.")
        .assert_see("Product published-order")
        .assert_see("SKU-published-order")
        .assert_see("USD 2500.00")
        .assert_see("Not collected");
    app.get("/admin/orders").await.assert_redirect();
    Ok(())
}

#[laravel::test]
async fn order_requests_reject_invalid_unpublished_and_spam_input(
    app: Application,
) -> laravel::Result<()> {
    let published_id = seed_product("valid-order", "published", "available", "fixed").await?;
    let draft_id = seed_product("draft-order", "draft", "available", "fixed").await?;
    let unavailable_id =
        seed_product("unavailable-order", "published", "unavailable", "fixed").await?;

    app.post("/api/v1/orders")
        .json(json!({ "product_id": published_id }))
        .await
        .assert_unprocessable();
    for product_id in [draft_id, unavailable_id] {
        app.post("/api/v1/orders")
            .json(json!({
                "product_id": product_id,
                "customer_name": "Jane Customer",
                "email": "jane@example.com",
                "phone": "2025550147"
            }))
            .await
            .assert_unprocessable();
    }
    app.post("/api/v1/orders")
        .json(json!({
            "product_id": published_id,
            "customer_name": "Jane Customer",
            "email": "jane@example.com",
                "phone": "2025550147",
            "quantity": 0
        }))
        .await
        .assert_unprocessable();
    app.post("/api/v1/orders")
        .json(json!({
            "product_id": published_id,
            "customer_name": "Jane Customer",
            "email": "jane@example.com",
                "phone": "2025550147",
            "website": "https://spam.example"
        }))
        .await
        .assert_unprocessable();

    assert_eq!(db::table("orders").count().await?, 0);
    assert_eq!(db::table("order_items").count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn order_requests_validate_phone_country_code_and_national_number(
    app: Application,
) -> laravel::Result<()> {
    let product_id = seed_product("phone-order", "published", "available", "fixed").await?;

    app.post("/api/v1/orders")
        .json(json!({
            "product_id": product_id,
            "customer_name": "Jane Customer",
            "email": "jane@example.com"
        }))
        .await
        .assert_unprocessable();

    for (country_code, phone) in [
        ("+1", "123456789"),
        ("+1", "202 555 014"),
        ("+1", "202-ABC-0147"),
        ("+0", "2025550147"),
        ("+1", "+1 202 555 0147"),
    ] {
        app.post("/api/v1/orders")
            .json(json!({
                "product_id": product_id,
                "customer_name": "Jane Customer",
                "email": "jane@example.com",
                "phone_country_code": country_code,
                "phone": phone
            }))
            .await
            .assert_unprocessable();
    }
    assert_eq!(db::table("orders").count().await?, 0);

    let response = app
        .post("/api/v1/orders")
        .json(json!({
            "product_id": product_id,
            "customer_name": "Jane Customer",
            "email": "jane@example.com",
            "phone_country_code": "+44",
            "phone": "20 7946 0958"
        }))
        .await;
    response
        .assert_ok()
        .assert_json_path("status", "pending_review");
    assert_eq!(db::table("orders").count().await?, 1);
    assert_eq!(db::table("order_items").count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn call_for_price_requests_use_a_slug_and_remain_unpriced(
    app: Application,
) -> laravel::Result<()> {
    seed_product("call-order", "published", "available", "call_for_price").await?;
    let response = app
        .post("/api/v1/orders")
        .json(json!({
            "product_slug": "call-order",
            "name": "Call Customer",
            "email": "call@example.com",
            "phone": "+1 202 555 0147"
        }))
        .await;
    response
        .assert_ok()
        .assert_json_path("status", "pending_review")
        .assert_json_path("totalMinor", 0)
        .assert_json_path("productName", "Product call-order");
    assert_eq!(db::table("orders").count().await?, 1);
    assert_eq!(db::table("order_items").count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn order_status_actions_enforce_workflow_and_csrf(app: Application) -> laravel::Result<()> {
    let product_id = seed_product("status-order", "published", "available", "fixed").await?;
    let response = app
        .post("/api/v1/orders")
        .json(json!({
            "product_id": product_id,
            "customer_name": "Status Customer",
            "email": "status@example.com",
            "phone": "202 555 0147",
            "phone_country_code": "+1"
        }))
        .await;
    response.assert_ok();
    let order_number = response.json()["orderNumber"]
        .as_str()
        .expect("order number")
        .to_owned();
    let order: StoredOrder = db::table("orders")
        .filter(col("order_number").eq(&order_number))
        .first()
        .await?
        .expect("stored order");
    let admin = make_admin(&app).await?;
    let path = format!("/admin/orders/{}/status", order.id);

    app.get("/admin/orders")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("In process");

    app.post(&path)
        .acting_as(&admin)
        .header("sec-fetch-site", "cross-site")
        .form(json!({ "status": "processing" }))
        .await
        .assert_forbidden();
    app.post(&path)
        .acting_as(&admin)
        .form(json!({ "status": "completed" }))
        .await
        .assert_invalid(&["status"]);
    app.post(&path)
        .acting_as(&admin)
        .form(json!({ "status": "cancelled" }))
        .await
        .assert_invalid(&["status"]);

    app.post(&path)
        .acting_as(&admin)
        .form(json!({ "status": "processing" }))
        .await
        .assert_redirect_to("/admin/orders");
    let processing: StoredOrder = db::table("orders")
        .filter(col("id").eq(order.id))
        .first()
        .await?
        .expect("processing order");
    assert_eq!(processing.status, "processing");
    app.get("/admin/orders")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Completed");

    app.post(&path)
        .acting_as(&admin)
        .form(json!({ "status": "completed" }))
        .await
        .assert_redirect_to("/admin/orders");
    let completed: StoredOrder = db::table("orders")
        .filter(col("id").eq(order.id))
        .first()
        .await?
        .expect("completed order");
    assert_eq!(completed.status, "completed");
    app.get("/admin/orders")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("No action");
    Ok(())
}
