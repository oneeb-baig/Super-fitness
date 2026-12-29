use std::collections::BTreeMap;

use laravel::db::{self, col};
use laravel::model::__serde::Serialize;
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::view::View;

#[laravel::input]
#[validate(authenticated)]
pub struct OrderStatusInput {
    #[validate(required, one_of(["processing", "completed"]))]
    status: String,
}

#[derive(db::FromRow)]
struct OrderRow {
    id: i64,
    order_number: String,
    customer_name: String,
    email: String,
    phone: Option<String>,
    notes: Option<String>,
    status: String,
    payment_status: String,
    total_minor: i64,
    currency: String,
    created_at: laravel::time::Timestamp,
}

#[derive(db::FromRow)]
struct OrderStatusRow {
    status: String,
}

#[derive(db::FromRow)]
struct OrderItemRow {
    order_id: i64,
    sku: String,
    product_name: String,
    unit_price_minor: i64,
    quantity: i64,
    line_total_minor: i64,
}

#[derive(Serialize)]
#[serde(crate = "::laravel::model::__serde")]
struct OrderItemView {
    sku: String,
    product_name: String,
    quantity: i64,
    unit_price_display: String,
    line_total_display: String,
}

#[derive(Serialize)]
#[serde(crate = "::laravel::model::__serde")]
struct OrderView {
    id: i64,
    order_number: String,
    customer_name: String,
    email: String,
    phone: Option<String>,
    notes: Option<String>,
    status: String,
    payment_status: String,
    total_display: String,
    created_at: laravel::time::Timestamp,
    items: Vec<OrderItemView>,
}

/// Public order requests are reviewed here by authenticated administrators.
/// Status actions do not collect payment or expose refund behaviour.
pub async fn index() -> laravel::Result<View> {
    let rows: Vec<OrderRow> = db::table("orders")
        .select([
            "id",
            "order_number",
            "customer_name",
            "email",
            "phone",
            "notes",
            "status",
            "payment_status",
            "total_minor",
            "currency",
            "created_at",
        ])
        .order_by(col("created_at").desc())
        .order_by(col("id").desc())
        .get()
        .await?;

    let order_ids: Vec<i64> = rows.iter().map(|row| row.id).collect();
    let item_rows: Vec<OrderItemRow> = if order_ids.is_empty() {
        Vec::new()
    } else {
        db::table("order_items")
            .filter(col("order_id").is_in(order_ids))
            .select([
                "order_id",
                "sku",
                "product_name",
                "unit_price_minor",
                "quantity",
                "line_total_minor",
            ])
            .order_by("order_id")
            .order_by("id")
            .get()
            .await?
    };

    let mut items_by_order: BTreeMap<i64, Vec<OrderItemRow>> = BTreeMap::new();
    for item in item_rows {
        items_by_order.entry(item.order_id).or_default().push(item);
    }

    let orders = rows
        .into_iter()
        .map(|row| {
            let currency = row.currency.clone();
            let items = items_by_order
                .remove(&row.id)
                .unwrap_or_default()
                .into_iter()
                .map(|item| OrderItemView {
                    sku: item.sku,
                    product_name: item.product_name,
                    quantity: item.quantity,
                    unit_price_display: display_money(item.unit_price_minor, &currency),
                    line_total_display: display_money(item.line_total_minor, &currency),
                })
                .collect();
            OrderView {
                id: row.id,
                order_number: row.order_number,
                customer_name: row.customer_name,
                email: row.email,
                phone: row.phone,
                notes: row.notes,
                status: row.status,
                payment_status: row.payment_status,
                total_display: display_money(row.total_minor, &row.currency),
                created_at: row.created_at,
                items,
            }
        })
        .collect::<Vec<_>>();

    Ok(view(
        "admin.orders.index",
        data! { page => "orders", orders },
    ))
}

pub async fn update_status(
    Params(id): Params<i64>,
    Valid(form): Valid<OrderStatusInput>,
) -> laravel::Result<Redirect> {
    let order: Option<OrderStatusRow> = db::table("orders")
        .filter(col("id").eq(id))
        .select(["status"])
        .first()
        .await?;
    let order = order.or_abort(404)?;
    let allowed = matches!(
        (order.status.as_str(), form.status.as_str()),
        ("pending_review" | "confirmed", "processing") | ("processing", "completed")
    );
    if !allowed {
        invalid!(status => "This order status change is not allowed.");
    }

    db::table("orders")
        .filter(col("id").eq(id))
        .update(db::values! {
            status: form.status.clone(),
            updated_at: laravel::now(),
        })
        .await?;

    let message = if form.status == "processing" {
        "Order marked in process."
    } else {
        "Order marked completed."
    };
    Ok(Redirect::to("/admin/orders").with("status", message))
}

fn display_money(minor: i64, currency: &str) -> String {
    if minor == 0 {
        return "Price to confirm".to_owned();
    }
    format!("{currency} {:.2}", minor as f64 / 100.0)
}
