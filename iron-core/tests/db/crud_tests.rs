//! CRUD operation tests

use super::test_utils::*;

#[tokio::test]
async fn test_insert_single_user() {
    let mut db = TestDb::new().await;
    db.clean().await.unwrap();

    let user_id = insert_user(db.tx(), "john", "john@example.com")
        .await
        .expect("Failed to insert user");

    assert!(user_id > 0);

    let exists = user_exists(db.tx(), "john").await.unwrap();
    assert!(exists);
}

#[tokio::test]
async fn test_insert_multiple_users() {
    let mut db = TestDb::new().await;
    db.clean().await.unwrap();

    let id1 = insert_user(db.tx(), "user1", "user1@example.com").await.unwrap();
    let id2 = insert_user(db.tx(), "user2", "user2@example.com").await.unwrap();
    let id3 = insert_user(db.tx(), "user3", "user3@example.com").await.unwrap();

    assert_ne!(id1, id2);
    assert_ne!(id2, id3);

    let count = count_rows(db.tx(), "users").await.unwrap();
    assert_eq!(count, 3);
}

#[tokio::test]
async fn test_read_user_by_id() {
    let mut db = TestDb::new().await;
    db.clean().await.unwrap();

    let user_id = insert_user(db.tx(), "alice", "alice@example.com").await.unwrap();

    let user: TestUser = sqlx::query_as("SELECT * FROM users WHERE id = $1")
        .bind(user_id)
        .fetch_one(&mut **db.tx())
        .await
        .expect("Failed to fetch user");

    assert_eq!(user.id, user_id);
    assert_eq!(user.username, "alice");
    assert_eq!(user.email, "alice@example.com");
    assert!(user.is_active);
}

#[tokio::test]
async fn test_read_all_users() {
    let mut db = TestDb::new().await;
    db.seed().await.unwrap();

    let users: Vec<TestUser> = sqlx::query_as("SELECT * FROM users ORDER BY id")
        .fetch_all(&mut **db.tx())
        .await
        .expect("Failed to fetch users");

    assert_eq!(users.len(), 3);
    assert_eq!(users[0].username, "alice");
    assert_eq!(users[1].username, "bob");
    assert_eq!(users[2].username, "charlie");
}

#[tokio::test]
async fn test_update_user() {
    let mut db = TestDb::new().await;
    db.clean().await.unwrap();

    let user_id = insert_user(db.tx(), "john", "john@example.com").await.unwrap();

    // Update email
    sqlx::query("UPDATE users SET email = $1 WHERE id = $2")
        .bind("newemail@example.com")
        .bind(user_id)
        .execute(&mut **db.tx())
        .await
        .expect("Failed to update user");

    // Verify update
    let user: TestUser = sqlx::query_as("SELECT * FROM users WHERE id = $1")
        .bind(user_id)
        .fetch_one(&mut **db.tx())
        .await
        .unwrap();

    assert_eq!(user.email, "newemail@example.com");
}

#[tokio::test]
async fn test_delete_user() {
    let mut db = TestDb::new().await;
    db.clean().await.unwrap();

    let user_id = insert_user(db.tx(), "john", "john@example.com").await.unwrap();

    // Delete user
    let result = sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(user_id)
        .execute(&mut **db.tx())
        .await
        .expect("Failed to delete user");

    assert_eq!(result.rows_affected(), 1);

    // Verify deletion
    let exists = user_exists(db.tx(), "john").await.unwrap();
    assert!(!exists);
}

#[tokio::test]
async fn test_unique_constraint_violation() {
    let mut db = TestDb::new().await;
    db.clean().await.unwrap();

    insert_user(db.tx(), "john", "john@example.com").await.unwrap();

    // Try to insert duplicate username
    let result = insert_user(db.tx(), "john", "different@example.com").await;

    assert!(result.is_err(), "Should fail on duplicate username");
}

#[tokio::test]
async fn test_foreign_key_constraint() {
    let mut db = TestDb::new().await;
    db.clean().await.unwrap();

    let user_id = insert_user(db.tx(), "alice", "alice@example.com").await.unwrap();

    // Insert post with valid foreign key
    let post_id = insert_post(db.tx(), user_id, "Test Post", "Content", true)
        .await
        .expect("Failed to insert post");

    assert!(post_id > 0);

    // Try to insert post with invalid foreign key
    let result = insert_post(db.tx(), 99999, "Invalid Post", "Content", true).await;

    assert!(result.is_err(), "Should fail on invalid foreign key");
}

#[tokio::test]
async fn test_cascade_delete() {
    let mut db = TestDb::new().await;
    db.clean().await.unwrap();

    let user_id = insert_user(db.tx(), "alice", "alice@example.com").await.unwrap();
    let post_id = insert_post(db.tx(), user_id, "Post", "Content", true).await.unwrap();

    // Verify post exists
    let post_count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM posts WHERE id = $1")
        .bind(post_id)
        .fetch_one(&mut **db.tx())
        .await
        .unwrap();
    assert_eq!(post_count.0, 1);

    // Delete user (should cascade to posts)
    sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(user_id)
        .execute(&mut **db.tx())
        .await
        .unwrap();

    // Verify post is also deleted
    let post_count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM posts WHERE id = $1")
        .bind(post_id)
        .fetch_one(&mut **db.tx())
        .await
        .unwrap();
    assert_eq!(post_count.0, 0);
}

#[tokio::test]
async fn test_pagination() {
    let mut db = TestDb::new().await;
    db.clean().await.unwrap();

    // Insert 25 users
    for i in 1..=25 {
        insert_user(db.tx(), &format!("user{}", i), &format!("user{}@example.com", i))
            .await
            .unwrap();
    }

    // Page 1: first 10 users
    let page1: Vec<TestUser> = sqlx::query_as("SELECT * FROM users ORDER BY id LIMIT $1 OFFSET $2")
        .bind(10i64)
        .bind(0i64)
        .fetch_all(&mut **db.tx())
        .await
        .unwrap();

    assert_eq!(page1.len(), 10);
    assert_eq!(page1[0].username, "user1");

    // Page 2: next 10 users
    let page2: Vec<TestUser> = sqlx::query_as("SELECT * FROM users ORDER BY id LIMIT $1 OFFSET $2")
        .bind(10i64)
        .bind(10i64)
        .fetch_all(&mut **db.tx())
        .await
        .unwrap();

    assert_eq!(page2.len(), 10);
    assert_eq!(page2[0].username, "user11");

    // Page 3: remaining 5 users
    let page3: Vec<TestUser> = sqlx::query_as("SELECT * FROM users ORDER BY id LIMIT $1 OFFSET $2")
        .bind(10i64)
        .bind(20i64)
        .fetch_all(&mut **db.tx())
        .await
        .unwrap();

    assert_eq!(page3.len(), 5);
    assert_eq!(page3[0].username, "user21");
}

#[tokio::test]
async fn test_filtering_published_posts() {
    let mut db = TestDb::new().await;
    db.clean().await.unwrap();

    let user_id = insert_user(db.tx(), "author", "author@example.com").await.unwrap();

    insert_post(db.tx(), user_id, "Published 1", "Content", true).await.unwrap();
    insert_post(db.tx(), user_id, "Draft 1", "Content", false).await.unwrap();
    insert_post(db.tx(), user_id, "Published 2", "Content", true).await.unwrap();
    insert_post(db.tx(), user_id, "Draft 2", "Content", false).await.unwrap();

    // Filter published posts
    let published: Vec<TestPost> = sqlx::query_as(
        "SELECT * FROM posts WHERE published = true ORDER BY id"
    )
    .fetch_all(&mut **db.tx())
    .await
    .unwrap();

    assert_eq!(published.len(), 2);
    assert_eq!(published[0].title, "Published 1");
    assert_eq!(published[1].title, "Published 2");

    // Filter draft posts
    let drafts: Vec<TestPost> = sqlx::query_as(
        "SELECT * FROM posts WHERE published = false ORDER BY id"
    )
    .fetch_all(&mut **db.tx())
    .await
    .unwrap();

    assert_eq!(drafts.len(), 2);
    assert_eq!(drafts[0].title, "Draft 1");
}

#[tokio::test]
async fn test_search_by_username() {
    let mut db = TestDb::new().await;
    db.clean().await.unwrap();

    insert_user(db.tx(), "alice", "alice@example.com").await.unwrap();
    insert_user(db.tx(), "bob", "bob@example.com").await.unwrap();
    insert_user(db.tx(), "alice2", "alice2@example.com").await.unwrap();

    // Search for usernames starting with "alice"
    let results: Vec<TestUser> = sqlx::query_as(
        "SELECT * FROM users WHERE username LIKE $1 ORDER BY username"
    )
    .bind("alice%")
    .fetch_all(&mut **db.tx())
    .await
    .unwrap();

    assert_eq!(results.len(), 2);
    assert_eq!(results[0].username, "alice");
    assert_eq!(results[1].username, "alice2");
}

#[tokio::test]
async fn test_count_total_rows() {
    let mut db = TestDb::new().await;
    db.seed().await.unwrap();

    let total = count_rows(db.tx(), "users").await.unwrap();
    assert_eq!(total, 3);

    let post_count = count_rows(db.tx(), "posts").await.unwrap();
    assert!(post_count >= 0);
}

#[tokio::test]
async fn test_bulk_insert() {
    let mut db = TestDb::new().await;
    db.clean().await.unwrap();

    // Bulk insert using multi-row VALUES
    sqlx::query(
        "INSERT INTO users (username, email, password_hash) VALUES
         ('user1', 'user1@example.com', '$2b$12$hash1'),
         ('user2', 'user2@example.com', '$2b$12$hash2'),
         ('user3', 'user3@example.com', '$2b$12$hash3')"
    )
    .execute(&mut **db.tx())
    .await
    .expect("Bulk insert failed");

    let count = count_rows(db.tx(), "users").await.unwrap();
    assert_eq!(count, 3);
}
