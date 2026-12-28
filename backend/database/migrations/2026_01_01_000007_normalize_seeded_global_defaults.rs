use laravel::db::Transaction;

/// Keep the original disabled Subscribe/social preview behavior in untouched
/// seed data. CMS-edited global documents are excluded by their version history.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "UPDATE global_content SET document = json_set(document, '$.cta_visible', json('true'), '$.social_visible', json('true')), updated_at = CURRENT_TIMESTAMP WHERE content_key = 'header' AND NOT EXISTS (SELECT 1 FROM content_versions cv WHERE cv.content_type = 'global_header' AND cv.content_id = global_content.content_key)",
    )
    .update()
    .await?;
    Ok(())
}
