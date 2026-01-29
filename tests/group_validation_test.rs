use sqlx::SqlitePool;
use resource_group::groups::validation::{
    validate_type_compatibility, check_hierarchy_depth, check_hierarchy_width, detect_cycle
};

async fn setup_test_db() -> SqlitePool {
    let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
    sqlx::migrate!("./migrations").run(&pool).await.unwrap();
    pool
}

async fn create_test_type(pool: &SqlitePool, code: &str, allowed_parents: Vec<&str>) {
    let allowed_parents_json = serde_json::to_string(&allowed_parents).unwrap();
    sqlx::query(
        "INSERT INTO resource_group_types (code, allowed_parent_types, owner_id, owner_type, created_at, updated_at) VALUES (?, ?, 'app-123', 'application', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
    )
    .bind(code)
    .bind(allowed_parents_json)
    .execute(pool)
    .await
    .unwrap();
}

async fn create_test_group(pool: &SqlitePool, id: &str, type_code: &str, parent_id: Option<&str>) {
    sqlx::query(
        "INSERT INTO resource_groups (id, type_code, name, parent_id, created_at, updated_at) VALUES (?, ?, 'Test Group', ?, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
    )
    .bind(id)
    .bind(type_code)
    .bind(parent_id)
    .execute(pool)
    .await
    .unwrap();

    // Insert into closure table (simplified for test)
    sqlx::query(
        "INSERT INTO closure_table (ancestor_id, descendant_id, depth) VALUES (?, ?, 0)"
    )
    .bind(id)
    .bind(id)
    .execute(pool)
    .await
    .unwrap();

    if let Some(pid) = parent_id {
         sqlx::query(
            "INSERT INTO closure_table (ancestor_id, descendant_id, depth) VALUES (?, ?, 1)"
        )
        .bind(pid)
        .bind(id)
        .execute(pool)
        .await
        .unwrap();
    }
}

#[tokio::test]
async fn test_validate_type_compatibility_success() {
    let pool = setup_test_db().await;
    create_test_type(&pool, "org", vec![]).await;
    create_test_type(&pool, "dept", vec!["org"]).await;

    let result = validate_type_compatibility(&pool, "dept", "org").await;
    assert!(result.is_ok());
    assert!(result.unwrap());
}

#[tokio::test]
async fn test_validate_type_compatibility_failure() {
    let pool = setup_test_db().await;
    create_test_type(&pool, "org", vec![]).await;
    create_test_type(&pool, "dept", vec!["org"]).await;

    // "org" cannot be child of "dept" (not in allowed list)
    let result = validate_type_compatibility(&pool, "org", "dept").await;
    assert!(result.is_ok());
    assert!(!result.unwrap());
}

#[tokio::test]
async fn test_validate_type_compatibility_not_found() {
    let pool = setup_test_db().await;
    // Type "unknown" does not exist
    let result = validate_type_compatibility(&pool, "unknown", "org").await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_check_hierarchy_depth_success() {
    let pool = setup_test_db().await;
    create_test_type(&pool, "org", vec![]).await;
    create_test_group(&pool, "root", "org", None).await;

    // Depth of root is 0 (in closure table logic for max_depth check, it checks parent depth)
    // If parent is root (depth 0), new child will be depth 1.
    // check_hierarchy_depth checks if adding a child to parent_id exceeds max_depth.
    
    let result = check_hierarchy_depth(&pool, Some("root"), 5).await;
    assert!(result.is_ok());
    assert!(result.unwrap());
}

#[tokio::test]
async fn test_check_hierarchy_depth_failure() {
    let pool = setup_test_db().await;
    create_test_type(&pool, "org", vec![]).await;
    create_test_group(&pool, "root", "org", None).await;
    
    // Manually update depth to simulate deep hierarchy
    // We update the self-ref depth, which is what the query looks for?
    // "SELECT MAX(depth) FROM closure_table WHERE descendant_id = ?"
    // If we want root to appear as depth 5, we need an ancestor at depth 5.
    // Or we just update the self-ref depth to 5 (which is invalid state but works for test).
    sqlx::query("UPDATE closure_table SET depth = 5 WHERE descendant_id = 'root'")
        .execute(&pool).await.unwrap();

    // If current depth is 5, new depth will be 6. If max is 5, it should fail.
    let result = check_hierarchy_depth(&pool, Some("root"), 5).await;
    assert!(result.is_ok());
    assert!(!result.unwrap());
}

#[tokio::test]
async fn test_check_hierarchy_width_success() {
    let pool = setup_test_db().await;
    create_test_type(&pool, "org", vec![]).await;
    create_test_group(&pool, "root", "org", None).await;

    // Root has 0 children. Adding 1. New width = 1. Max width = 5. OK.
    let result = check_hierarchy_width(&pool, Some("root"), Some(5)).await;
    assert!(result.is_ok());
    assert!(result.unwrap());
}

#[tokio::test]
async fn test_check_hierarchy_width_failure() {
    let pool = setup_test_db().await;
    create_test_type(&pool, "org", vec![]).await;
    create_test_group(&pool, "root", "org", None).await;
    
    // Add 5 children to root
    for i in 0..5 {
        create_test_group(&pool, &format!("child{}", i), "org", Some("root")).await;
    }

    // Root has 5 children. Adding 1. New width = 6. Max width = 5. Fail.
    let result = check_hierarchy_width(&pool, Some("root"), Some(5)).await;
    assert!(result.is_ok());
    assert!(!result.unwrap());
}

#[tokio::test]
async fn test_detect_cycle_success() {
    let pool = setup_test_db().await;
    create_test_type(&pool, "org", vec![]).await;
    create_test_group(&pool, "root", "org", None).await;
    create_test_group(&pool, "child", "org", Some("root")).await;
    create_test_group(&pool, "other", "org", None).await;

    // Moving "child" to "other" - no cycle (other is not descendant of child)
    let result = detect_cycle(&pool, "child", "other").await;
    assert!(result.is_ok());
    assert!(!result.unwrap());
}

#[tokio::test]
async fn test_detect_cycle_failure() {
    let pool = setup_test_db().await;
    create_test_type(&pool, "org", vec![]).await;
    create_test_group(&pool, "root", "org", None).await;
    create_test_group(&pool, "child", "org", Some("root")).await;

    // Moving "root" to "child" - cycle! (child is descendant of root)
    // We need to ensure closure table has the path root->child
    // create_test_group already inserts root->child (depth 1)
    
    let result = detect_cycle(&pool, "root", "child").await;
    assert!(result.is_ok());
    assert!(result.unwrap());
}
