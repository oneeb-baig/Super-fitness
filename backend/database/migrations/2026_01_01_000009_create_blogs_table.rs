use laravel::db::{col, Transaction};

/// Adds the blog module without changing existing pages, catalog data, or RBAC.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("blogs", |table| {
            table.id();
            table.string("title");
            table.string("slug").unique();
            table.string("eyebrow").nullable();
            table.text("excerpt").nullable();
            table.text("body").nullable();
            table
                .foreign_id("image_media_id")
                .nullable()
                .references("media_assets")
                .null_on_delete();
            table.string("image_alt").nullable();
            table.string("status").default("draft");
            table.timestamp("published_at").nullable();
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();

            table.index("status");
            table.index("published_at");
            table.check(
                "blogs_status_check",
                col("status").is_in(["draft", "published", "unpublished"]),
            );
        })
        .await?;

    Ok(())
}
