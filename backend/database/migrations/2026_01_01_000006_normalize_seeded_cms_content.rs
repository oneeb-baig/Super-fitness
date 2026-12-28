use laravel::db::Transaction;

/// Replace display-only mock totals with placeholders in untouched seed rows.
/// Pages with content_versions have been edited through the CMS and are excluded.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "UPDATE page_sections SET content = REPLACE(content, '549 listings on the floor', '{count} listings on the floor'), updated_at = CURRENT_TIMESTAMP WHERE section_key = 'quick_actions' AND content LIKE '%549 listings on the floor%' AND NOT EXISTS (SELECT 1 FROM content_versions cv WHERE cv.content_type = 'page' AND cv.content_id = CAST(page_sections.page_id AS TEXT))",
    )
    .update()
    .await?;

    tx.query(
        "UPDATE page_sections SET content = REPLACE(content, 'Stock list / Updated daily', 'Stock list / {count} listings / Updated daily'), updated_at = CURRENT_TIMESTAMP WHERE section_key = 'inventory_header' AND content LIKE '%Stock list / Updated daily%' AND NOT EXISTS (SELECT 1 FROM content_versions cv WHERE cv.content_type = 'page' AND cv.content_id = CAST(page_sections.page_id AS TEXT))",
    )
    .update()
    .await?;

    Ok(())
}
