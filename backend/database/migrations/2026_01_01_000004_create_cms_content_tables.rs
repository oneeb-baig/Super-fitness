use laravel::db::{col, Transaction};

/// Adds structured, versioned CMS content without replacing the legacy pages table.
/// `pages.body` remains available for old, non-registered pages; registered pages use
/// `page_sections.content` as their canonical typed JSON document.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("pages", |table| {
            table.string("template_id").default("default");
            table.integer("schema_version").default(1);
            table.timestamp("published_at").nullable();
        })
        .await?;

    tx.schema()
        .alter("content_versions", |table| {
            table.json("payload").nullable();
        })
        .await?;

    tx.schema()
        .create("page_templates", |table| {
            table.id();
            table.string("template_id").unique();
            table.string("name");
            table.string("slug").unique();
            table.json("supported_section_types").default("[]");
            table.json("content_schema").default("{}");
            table.integer("schema_version").default(1);
            table.string("status").default("active");
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();

            table.check(
                "page_templates_status_check",
                col("status").is_in(["active", "disabled"]),
            );
            table.check("page_templates_schema_version_check", col("schema_version").ge(1));
        })
        .await?;

    tx.schema()
        .create("page_sections", |table| {
            table.id();
            table
                .foreign_id("page_id")
                .constrained()
                .cascade_on_delete();
            table.string("section_key");
            table.string("section_type");
            table.integer("position").default(0);
            table.boolean("enabled").default(true);
            table.json("content").default("{}");
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();

            table.unique(["page_id", "section_key"]);
            table.index(["page_id", "position"]);
            table.check("page_sections_position_check", col("position").ge(0));
        })
        .await?;

    tx.schema()
        .create("global_content", |table| {
            table.id();
            table.string("content_key").unique();
            table.json("document").default("{}");
            table.string("status").default("draft");
            table.integer("schema_version").default(1);
            table.timestamp("published_at").nullable();
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();

            table.index("status");
            table.check(
                "global_content_status_check",
                col("status").is_in(["draft", "published", "unpublished"]),
            );
            table.check("global_content_schema_version_check", col("schema_version").ge(1));
        })
        .await?;

    Ok(())
}
