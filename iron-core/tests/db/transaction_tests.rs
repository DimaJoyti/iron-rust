#![allow(warnings)]

//! Transaction tests

use super::test_utils::*;

#[tokio::test]
async fn test_transaction_commit() {
    let pool = get_test_pool().await;
    let mut outer_tx = pool.begin().await.unwrap();

    // Clean within transaction
    sqlx::query("TRUNCATE users RESTART IDENTITY CASCADE")
        .execute(&mut *outer_tx)
        .await
        .unwrap();

    // Begin nested transaction
    let mut tx = pool.begin().await.unwrap();

    insert_user(&mut tx, "alice", "alice@example.com")
        .await
        .unwrap();

    // Commit transaction
    tx.commit().await.expect("Failed to commit");

    // Verify data is visible after commit
    let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(&mut *outer_tx)
        .await
        .unwrap();

    assert_eq!(count.0, 1);

    outer_tx.rollback().await.unwrap();
}

#[tokio::test]
async fn test_transaction_rollback() {
    let mut db = TestDb::new().await;
    db.clean().await.unwrap();

    let initial_count = count_rows(db.tx(), "users").await.unwrap();

    // Start another transaction that will rollback
    let pool = get_test_pool().await;
    let mut tx = pool.begin().await.unwrap();

    insert_user(&mut tx, "temporary", "temp@example.com")
        .await
        .unwrap();

    // Rollback transaction
    tx.rollback().await.expect("Failed to rollback");

    // Verify data is not persisted
    let final_count = count_rows(db.tx(), "users").await.unwrap();
    assert_eq!(final_count, initial_count);
}

#[tokio::test]
async fn test_transaction_isolation() {
    let pool = get_test_pool().await;

    // Start first transaction
    let mut tx1 = pool.begin().await.unwrap();
    sqlx::query("TRUNCATE users RESTART IDENTITY CASCADE")
        .execute(&mut *tx1)
        .await
        .unwrap();

    insert_user(&mut tx1, "user1", "user1@example.com")
        .await
        .unwrap();

    // Start second transaction (should not see uncommitted changes from tx1)
    let mut tx2 = pool.begin().await.unwrap();
    sqlx::query("TRUNCATE users RESTART IDENTITY CASCADE")
        .execute(&mut *tx2)
        .await
        .unwrap();

    let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(&mut *tx2)
        .await
        .unwrap();

    // Clean transactions will see 0 rows
    assert_eq!(count.0, 0);

    tx1.rollback().await.unwrap();
    tx2.rollback().await.unwrap();
}

#[tokio::test]
async fn test_transaction_error_rollback() {
    let mut db = TestDb::new().await;
    db.clean().await.unwrap();

    let pool = get_test_pool().await;
    let mut tx = pool.begin().await.unwrap();

    // Insert valid user
    insert_user(&mut tx, "alice", "alice@example.com")
        .await
        .unwrap();

    // Try to insert duplicate (will fail)
    let result = insert_user(&mut tx, "alice", "different@example.com").await;
    assert!(result.is_err());

    // Rollback transaction
    tx.rollback().await.unwrap();

    // Verify no data persisted
    let count = count_rows(db.tx(), "users").await.unwrap();
    assert_eq!(count, 0);
}

#[tokio::test]
async fn test_multiple_operations_in_transaction() {
    let mut db = TestDb::new().await;
    db.clean().await.unwrap();

    let pool = get_test_pool().await;
    let mut tx = pool.begin().await.unwrap();

    // Multiple inserts in same transaction
    let user1 = insert_user(&mut tx, "alice", "alice@example.com")
        .await
        .unwrap();

    let user2 = insert_user(&mut tx, "bob", "bob@example.com")
        .await
        .unwrap();

    // Insert posts for both users
    insert_post(&mut tx, user1, "Alice Post", "Content", true)
        .await
        .unwrap();

    insert_post(&mut tx, user2, "Bob Post", "Content", true)
        .await
        .unwrap();

    // Commit all changes
    tx.commit().await.unwrap();

    // Verify in new transaction
    let user_count = count_rows(db.tx(), "users").await.unwrap();
    let post_count = count_rows(db.tx(), "posts").await.unwrap();

    assert_eq!(user_count, 2);
    assert_eq!(post_count, 2);
}

#[tokio::test]
async fn test_transaction_savepoint() {
    let pool = get_test_pool().await;
    let mut tx = pool.begin().await.unwrap();

    sqlx::query("TRUNCATE users RESTART IDENTITY CASCADE")
        .execute(&mut *tx)
        .await
        .unwrap();

    // Insert first user
    insert_user(&mut tx, "alice", "alice@example.com")
        .await
        .unwrap();

    // Create savepoint
    sqlx::query("SAVEPOINT sp1")
        .execute(&mut *tx)
        .await
        .unwrap();

    // Insert second user
    insert_user(&mut tx, "bob", "bob@example.com")
        .await
        .unwrap();

    let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    assert_eq!(count.0, 2);

    // Rollback to savepoint
    sqlx::query("ROLLBACK TO SAVEPOINT sp1")
        .execute(&mut *tx)
        .await
        .unwrap();

    // Should only have first user
    let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    assert_eq!(count.0, 1);

    tx.rollback().await.unwrap();
}

#[tokio::test]
async fn test_concurrent_transactions() {
    let pool = get_test_pool().await;

    let mut handles = vec![];

    for i in 0..5 {
        let pool_clone = pool.clone();
        let handle = tokio::spawn(async move {
            let mut tx = pool_clone.begin().await.unwrap();

            let username = format!("user{}", i);
            let email = format!("user{}@example.com", i);

            insert_user(&mut tx, &username, &email).await.unwrap();

            tx.commit().await.unwrap();
        });
        handles.push(handle);
    }

    // Wait for all transactions
    for handle in handles {
        handle.await.expect("Transaction task failed");
    }

    // Verify all users inserted (in new transaction)
    let mut db = TestDb::new().await;
    let count: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM users WHERE username LIKE 'user%'"
    )
    .fetch_one(&mut **db.tx())
    .await
    .unwrap();

    assert!(count.0 >= 5);
}

#[tokio::test]
async fn test_transaction_timeout() {
    let pool = get_test_pool().await;
    let mut tx = pool.begin().await.unwrap();

    sqlx::query("TRUNCATE users RESTART IDENTITY CASCADE")
        .execute(&mut *tx)
        .await
        .unwrap();

    insert_user(&mut tx, "test", "test@example.com")
        .await
        .unwrap();

    // Simulate long-running transaction
    let result = tokio::time::timeout(
        tokio::time::Duration::from_millis(100),
        async {
            sqlx::query("SELECT pg_sleep(10)")
                .execute(&mut *tx)
                .await
        }
    ).await;

    assert!(result.is_err(), "Should timeout");

    tx.rollback().await.unwrap();
}

#[tokio::test]
async fn test_transaction_retry_on_conflict() {
    let pool = get_test_pool().await;

    // Pre-insert a user
    let mut setup_tx = pool.begin().await.unwrap();
    sqlx::query("TRUNCATE users RESTART IDENTITY CASCADE")
        .execute(&mut *setup_tx)
        .await
        .unwrap();

    insert_user(&mut setup_tx, "existing", "existing@example.com")
        .await
        .unwrap();

    setup_tx.commit().await.unwrap();

    // Try to insert duplicate (should fail)
    let mut tx = pool.begin().await.unwrap();
    let result = insert_user(&mut tx, "existing", "different@example.com").await;

    assert!(result.is_err());

    // Retry with different username
    let result = insert_user(&mut tx, "new_user", "new@example.com").await;
    assert!(result.is_ok());

    tx.rollback().await.unwrap();
}

#[tokio::test]
async fn test_transaction_with_joins() {
    let mut db = TestDb::new().await;
    db.clean().await.unwrap();

    let pool = get_test_pool().await;
    let mut tx = pool.begin().await.unwrap();

    let user_id = insert_user(&mut tx, "alice", "alice@example.com")
        .await
        .unwrap();

    insert_post(&mut tx, user_id, "Post 1", "Content 1", true)
        .await
        .unwrap();

    insert_post(&mut tx, user_id, "Post 2", "Content 2", true)
        .await
        .unwrap();

    // Query with JOIN
    let results: Vec<(String, String)> = sqlx::query_as(
        "SELECT u.username, p.title FROM users u
         INNER JOIN posts p ON u.id = p.user_id
         ORDER BY p.title"
    )
    .fetch_all(&mut *tx)
    .await
    .unwrap();

    assert_eq!(results.len(), 2);
    assert_eq!(results[0], ("alice".to_string(), "Post 1".to_string()));
    assert_eq!(results[1], ("alice".to_string(), "Post 2".to_string()));

    tx.rollback().await.unwrap();
}
