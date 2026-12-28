use laravel::db::{col, Transaction};

/// Foundation only: these tables intentionally contain no seed orders, customers,
/// roles, or permissions. Existing `users.is_admin` remains the authorization flag.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("role").default("customer");
            table.string("account_status").default("active");
        })
        .await?;

    tx.schema()
        .create("roles", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
            table.text("description").nullable();
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
        })
        .await?;

    tx.schema()
        .create("permissions", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
        })
        .await?;

    tx.schema()
        .create("role_permissions", |table| {
            table.foreign_id("role_id").constrained().cascade_on_delete();
            table
                .foreign_id("permission_id")
                .constrained()
                .cascade_on_delete();
            table.primary(["role_id", "permission_id"]);
        })
        .await?;

    tx.schema()
        .create("user_roles", |table| {
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("role_id").constrained().cascade_on_delete();
            table.primary(["user_id", "role_id"]);
        })
        .await?;

    tx.schema()
        .create("orders", |table| {
            table.id();
            table.string("order_number").unique();
            table.string("customer_name");
            table.string("email");
            table.string("phone").nullable();
            table.string("fulfilment_method");
            table.string("shipping_address_line1").nullable();
            table.string("shipping_address_line2").nullable();
            table.string("shipping_city").nullable();
            table.string("shipping_region").nullable();
            table.string("shipping_postal_code").nullable();
            table.string("shipping_country").nullable();
            table.text("notes").nullable();
            table.string("status").default("pending_review");
            table.string("payment_status").default("pending");
            table.big_integer("subtotal_minor").default(0);
            table.big_integer("shipping_minor").default(0);
            table.big_integer("tax_minor").default(0);
            table.big_integer("total_minor").default(0);
            table.string("currency").length(3).default("USD");
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();

            table.index("status");
            table.index("payment_status");
            table.check("orders_status_check", col("status").is_in([
                "pending_review", "confirmed", "processing", "shipped", "completed", "cancelled"
            ]));
            table.check("orders_payment_status_check", col("payment_status").is_in([
                "pending", "confirmed", "paid", "refunded", "cancelled"
            ]));
            table.check("orders_money_check", col("subtotal_minor").ge(0)
                & col("shipping_minor").ge(0) & col("tax_minor").ge(0) & col("total_minor").ge(0));
        })
        .await?;

    tx.schema()
        .create("order_items", |table| {
            table.id();
            table
                .foreign_id("order_id")
                .constrained()
                .cascade_on_delete();
            // Product deletion is restricted by the existing catalog. A nullable product
            // reference also permits historical orders if that policy is changed later.
            table
                .foreign_id("product_id")
                .nullable()
                .references("products")
                .null_on_delete();
            table.string("sku");
            table.string("product_name");
            table.big_integer("unit_price_minor");
            table.integer("quantity");
            table.big_integer("line_total_minor");
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();

            table.check("order_items_quantity_check", col("quantity").gt(0));
            table.check("order_items_money_check", col("unit_price_minor").ge(0)
                & col("line_total_minor").ge(0));
        })
        .await?;

    Ok(())
}
