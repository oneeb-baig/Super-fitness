use laravel::db::{col, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pages", |table| {
            table.id();
            table.string("title");
            table.string("slug").unique();
            table.text("body").nullable();
            table.string("status").default("draft");
            table.string("seo_title").nullable();
            table.text("seo_description").nullable();
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();

            table.index("status");
            table.check(
                "pages_status_check",
                col("status").is_in(["draft", "published", "unpublished"]),
            );
        })
        .await?;

    tx.schema()
        .create("website_settings", |table| {
            table.id();
            table.string("setting_key").unique();
            table.json("setting_value").default("{}");
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
        })
        .await?;

    tx.schema()
        .create("content_versions", |table| {
            table.id();
            table.string("content_type");
            table.string("content_id");
            table.integer("version").default(1);
            table.timestamp("created_at").use_current();

            table.index(["content_type", "content_id"]);
            table.check("content_versions_version_check", col("version").ge(1));
        })
        .await?;

    Ok(())
}
