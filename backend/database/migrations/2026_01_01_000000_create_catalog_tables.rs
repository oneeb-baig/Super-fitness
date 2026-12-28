use laravel::db::{col, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("media_assets", |table| {
            table.id();
            table.string("disk").default("local");
            table.string("path").unique();
            table.string("visibility").default("private");
            table.string("mime_type");
            table.string("public_url").nullable();
            table.big_integer("size_bytes");
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();

            table.check(
                "media_assets_visibility_check",
                col("visibility").is_in(["public", "private"]),
            );
            table.check("media_assets_size_check", col("size_bytes").ge(0));
            table.check(
                "media_assets_private_storage_check",
                col("visibility").eq("public")
                    | (col("visibility").eq("private")
                        & col("disk").eq("local")
                        & col("public_url").is_null()),
            );
        })
        .await?;

    tx.schema()
        .create("categories", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
            table.string("subtitle").nullable();
            table
                .foreign_id("image_media_id")
                .nullable()
                .references("media_assets")
                .null_on_delete();
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();

            table.index("slug");
        })
        .await?;

    tx.schema()
        .create("brands", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();

            table.index("slug");
        })
        .await?;

    tx.schema()
        .create("conditions", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
            table.integer("sort_order").default(0);
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();

            table.index("slug");
        })
        .await?;

    tx.query(
        "INSERT INTO conditions (name, slug, sort_order) VALUES ('New', 'new', 1), ('Demo', 'demo', 2), ('Used', 'used', 3), ('As-is', 'as-is', 4)",
    )
    .insert()
    .await?;

    tx.schema()
        .create("products", |table| {
            table.id();
            table.string("sku").unique();
            table.string("slug").unique();
            table.string("name");
            table.text("short_description").nullable();
            table.text("description").nullable();
            table.foreign_id("category_id").constrained().restrict_on_delete();
            table.foreign_id("brand_id").constrained().restrict_on_delete();
            table.foreign_id("condition_id").constrained().restrict_on_delete();
            table.big_integer("price_minor").nullable();
            table.string("currency").length(3).default("USD");
            table.string("price_type").default("fixed");
            table.integer("stock_quantity").default(0);
            table.string("stock_status").default("out_of_stock");
            table.string("availability").default("available");
            table.boolean("featured").default(false);
            table.json("specifications").default("{}");
            table.string("seo_title").nullable();
            table.text("seo_description").nullable();
            table.string("canonical_url").nullable();
            table.string("og_title").nullable();
            table.text("og_description").nullable();
            table
                .foreign_id("og_image_media_id")
                .nullable()
                .references("media_assets")
                .null_on_delete();
            table.string("status").default("draft");
            table.timestamp("published_at").nullable();
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();

            table.index(["status", "featured"]);
            table.index(["category_id", "status"]);
            table.index(["brand_id", "status"]);
            table.index(["condition_id", "status"]);
            table.index(["price_minor", "status"]);
            table.index("created_at");

            table.check("products_price_check", col("price_minor").ge(0));
            table.check("products_stock_check", col("stock_quantity").ge(0));
            table.check(
                "products_price_type_check",
                col("price_type").is_in(["fixed", "call_for_price"]),
            );
            table.check(
                "products_stock_status_check",
                col("stock_status").is_in(["in_stock", "low_stock", "out_of_stock"]),
            );
            table.check(
                "products_availability_check",
                col("availability").is_in(["available", "unavailable"]),
            );
            table.check(
                "products_status_check",
                col("status").is_in(["draft", "published", "unpublished"]),
            );
            table.check(
                "products_price_consistency_check",
                (col("price_type").eq("fixed") & col("price_minor").is_not_null())
                    | (col("price_type").eq("call_for_price") & col("price_minor").is_null()),
            );
        })
        .await?;

    tx.schema()
        .create("product_images", |table| {
            table.id();
            table.foreign_id("product_id").constrained().restrict_on_delete();
            table.foreign_id("media_asset_id").constrained().restrict_on_delete();
            table.integer("position").default(0);
            table.boolean("is_primary").default(false);
            table.string("alt_text").nullable();
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();

            table.unique(["product_id", "position"]);
            table.index("media_asset_id");
            table.check("product_images_position_check", col("position").ge(0));
        })
        .await?;

    Ok(())
}
