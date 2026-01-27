// fdd-begin fdd-resource-group-feature-reference-management-algo-check-has-references:ph-2:inst-db-count-references
use sqlx::SqlitePool;

/// Check if a group has active references
// fdd-begin fdd-resource-group-feature-reference-management-algo-check-has-references:ph-2:inst-check-count
pub async fn check_group_has_references(db: &SqlitePool, group_id: &str) -> Result<bool, sqlx::Error> {
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM resource_group_references WHERE group_id = ?",
    )
    .bind(group_id)
    .fetch_one(db)
    .await?;

    // fdd-begin fdd-resource-group-feature-reference-management-algo-check-has-references:ph-2:inst-return-has-references
    // fdd-begin fdd-resource-group-feature-reference-management-algo-check-has-references:ph-2:inst-return-no-references
    Ok(count > 0)
    // fdd-end fdd-resource-group-feature-reference-management-algo-check-has-references:ph-2:inst-return-no-references
    // fdd-end fdd-resource-group-feature-reference-management-algo-check-has-references:ph-2:inst-return-has-references
}
// fdd-end fdd-resource-group-feature-reference-management-algo-check-has-references:ph-2:inst-check-count
// fdd-end fdd-resource-group-feature-reference-management-algo-check-has-references:ph-2:inst-db-count-references
