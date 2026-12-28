use laravel::db;
use laravel::model::__serde::Serialize;
use laravel::prelude::*;
use laravel::view::View;

#[derive(db::FromRow, Serialize)]
#[serde(crate = "::laravel::model::__serde")]
struct OrderRow {
    id: i64,
    order_number: String,
    customer_name: String,
    email: String,
    status: String,
    payment_status: String,
    total_minor: i64,
    created_at: laravel::time::Timestamp,
}

/// Read-only foundation for the future checkout/order phase. No sample orders are
/// inserted and no payment or fulfilment action is exposed here.
pub async fn index() -> laravel::Result<View> {
    let orders: Vec<OrderRow> = db::table("orders")
        .select([
            "id",
            "order_number",
            "customer_name",
            "email",
            "status",
            "payment_status",
            "total_minor",
            "created_at",
        ])
        .order_by("created_at")
        .get()
        .await?;
    Ok(view(
        "admin.orders.index",
        data! { page => "orders", orders },
    ))
}
