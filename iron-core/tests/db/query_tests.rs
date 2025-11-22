#![allow(warnings)]

//! Complex query tests

use super::test_utils::*;

#[tokio::test]
async fn test_join_users_and_posts() {
    let mut db = TestDb::new().await;
    db.clean().await.unwrap();

    let alice = insert_user(db.tx(), "alice", "alice@example.com").await.unwrap();
    let bob = insert_user(db.tx(), "bob", "bob@example.com").await.unwrap();

    insert_post(db.tx(), alice, "Alice Post 1", "Content", true).await.unwrap();
    insert_post(db.tx(), alice, "Alice Post 2", "Content", true).await.unwrap();
    insert_post(db.tx(), bob, "Bob Post", "Content", true).await.unwrap();

    // Join query
    let results: Vec<(String, String)> = sqlx::query_as(
        "SELECT u.username, p.title FROM users u
         INNER JOIN posts p ON u.id = p.user_id
         ORDER BY u.username, p.title"
    )
    .fetch_all(&mut **db.tx())
    .await
    .unwrap();

    assert_eq!(results.len(), 3);
    assert_eq!(results[0].0, "alice");
    assert_eq!(results[1].0, "alice");
    assert_eq!(results[2].0, "bob");
}

#[tokio::test]
async fn test_left_join_with_null() {
    let mut db = TestDb::new().await;
    db.clean().await.unwrap();

    let alice = insert_user(db.tx(), "alice", "alice@example.com").await.unwrap();
    let bob = insert_user(db.tx(), "bob", "bob@example.com").await.unwrap();

    // Only Alice has posts
    insert_post(db.tx(), alice, "Alice Post", "Content", true).await.unwrap();

    // Left join (should include Bob with NULL post)
    let results: Vec<(String, Option<String>)> = sqlx::query_as(
        "SELECT u.username, p.title FROM users u
         LEFT JOIN posts p ON u.id = p.user_id
         ORDER BY u.username"
    )
    .fetch_all(&mut **db.tx())
    .await
    .unwrap();

    assert_eq!(results.len(), 2);
    assert_eq!(results[0].0, "alice");
    assert!(results[0].1.is_some());
    assert_eq!(results[1].0, "bob");
    assert!(results[1].1.is_none());
}

#[tokio::test]
async fn test_aggregation_count_group_by() {
    let mut db = TestDb::new().await;
    db.clean().await.unwrap();

    let alice = insert_user(db.tx(), "alice", "alice@example.com").await.unwrap();
    let bob = insert_user(db.tx(), "bob", "bob@example.com").await.unwrap();

    insert_post(db.tx(), alice, "Post 1", "Content", true).await.unwrap();
    insert_post(db.tx(), alice, "Post 2", "Content", true).await.unwrap();
    insert_post(db.tx(), alice, "Post 3", "Content", true).await.unwrap();
    insert_post(db.tx(), bob, "Post 1", "Content", true).await.unwrap();

    // Count posts per user
    let results: Vec<(String, i64)> = sqlx::query_as(
        "SELECT u.username, COUNT(p.id) as post_count
         FROM users u
         LEFT JOIN posts p ON u.id = p.user_id
         GROUP BY u.username
         ORDER BY post_count DESC"
    )
    .fetch_all(&mut **db.tx())
    .await
    .unwrap();

    assert_eq!(results[0].0, "alice");
    assert_eq!(results[0].1, 3);
    assert_eq!(results[1].0, "bob");
    assert_eq!(results[1].1, 1);
}

#[tokio::test]
async fn test_having_clause() {
    let mut db = TestDb::new().await;
    db.clean().await.unwrap();

    let alice = insert_user(db.tx(), "alice", "alice@example.com").await.unwrap();
    let bob = insert_user(db.tx(), "bob", "bob@example.com").await.unwrap();
    let charlie = insert_user(db.tx(), "charlie", "charlie@example.com").await.unwrap();

    // Alice has 3 posts, Bob has 1, Charlie has 0
    for i in 1..=3 {
        insert_post(db.tx(), alice, &format!("Alice Post {}", i), "Content", true)
            .await
            .unwrap();
    }
    insert_post(db.tx(), bob, "Bob Post", "Content", true).await.unwrap();

    // Get users with more than 1 post
    let results: Vec<(String, i64)> = sqlx::query_as(
        "SELECT u.username, COUNT(p.id) as post_count
         FROM users u
         LEFT JOIN posts p ON u.id = p.user_id
         GROUP BY u.username
         HAVING COUNT(p.id) > 1
         ORDER BY post_count DESC"
    )
    .fetch_all(&mut **db.tx())
    .await
    .unwrap();

    assert_eq!(results.len(), 1);
    assert_eq!(results[0].0, "alice");
    assert_eq!(results[0].1, 3);
}

#[tokio::test]
async fn test_subquery() {
    let mut db = TestDb::new().await;
    db.clean().await.unwrap();

    let alice = insert_user(db.tx(), "alice", "alice@example.com").await.unwrap();
    let bob = insert_user(db.tx(), "bob", "bob@example.com").await.unwrap();

    insert_post(db.tx(), alice, "Post 1", "Content", true).await.unwrap();
    insert_post(db.tx(), alice, "Post 2", "Content", true).await.unwrap();
    insert_post(db.tx(), bob, "Post 1", "Content", true).await.unwrap();

    // Find users who have posts
    let results: Vec<TestUser> = sqlx::query_as(
        "SELECT * FROM users WHERE id IN (SELECT DISTINCT user_id FROM posts)"
    )
    .fetch_all(&mut **db.tx())
    .await
    .unwrap();

    assert_eq!(results.len(), 2);
}

#[tokio::test]
async fn test_order_by_multiple_columns() {
    let mut db = TestDb::new().await;
    db.clean().await.unwrap();

    insert_user(db.tx(), "alice", "alice@example.com").await.unwrap();
    insert_user(db.tx(), "bob", "bob@example.com").await.unwrap();
    insert_user(db.tx(), "alice2", "alice2@example.com").await.unwrap();

    // Order by username ASC, then email DESC
    let results: Vec<TestUser> = sqlx::query_as(
        "SELECT * FROM users ORDER BY username ASC, email DESC"
    )
    .fetch_all(&mut **db.tx())
    .await
    .unwrap();

    assert_eq!(results[0].username, "alice");
    assert_eq!(results[1].username, "alice2");
    assert_eq!(results[2].username, "bob");
}

#[tokio::test]
async fn test_limit_offset_pagination() {
    let mut db = TestDb::new().await;
    db.clean().await.unwrap();

    // Insert 10 users
    for i in 1..=10 {
        insert_user(db.tx(), &format!("user{:02}", i), &format!("user{}@example.com", i))
            .await
            .unwrap();
    }

    // Get page 2 (offset 5, limit 3)
    let results: Vec<TestUser> = sqlx::query_as(
        "SELECT * FROM users ORDER BY username LIMIT $1 OFFSET $2"
    )
    .bind(3i64)
    .bind(5i64)
    .fetch_all(&mut **db.tx())
    .await
    .unwrap();

    assert_eq!(results.len(), 3);
    assert_eq!(results[0].username, "user06");
    assert_eq!(results[2].username, "user08");
}

#[tokio::test]
async fn test_where_in_clause() {
    let mut db = TestDb::new().await;
    db.clean().await.unwrap();

    insert_user(db.tx(), "alice", "alice@example.com").await.unwrap();
    insert_user(db.tx(), "bob", "bob@example.com").await.unwrap();
    insert_user(db.tx(), "charlie", "charlie@example.com").await.unwrap();
    insert_user(db.tx(), "david", "david@example.com").await.unwrap();

    // Find specific users
    let results: Vec<TestUser> = sqlx::query_as(
        "SELECT * FROM users WHERE username IN ($1, $2, $3) ORDER BY username"
    )
    .bind("alice")
    .bind("charlie")
    .bind("david")
    .fetch_all(&mut **db.tx())
    .await
    .unwrap();

    assert_eq!(results.len(), 3);
    assert_eq!(results[0].username, "alice");
    assert_eq!(results[1].username, "charlie");
    assert_eq!(results[2].username, "david");
}

#[tokio::test]
async fn test_like_pattern_matching() {
    let mut db = TestDb::new().await;
    db.clean().await.unwrap();

    insert_user(db.tx(), "alice", "alice@example.com").await.unwrap();
    insert_user(db.tx(), "alice123", "alice123@example.com").await.unwrap();
    insert_user(db.tx(), "bob", "bob@example.com").await.unwrap();
    insert_user(db.tx(), "alice_admin", "admin@example.com").await.unwrap();

    // Find usernames starting with "alice"
    let results: Vec<TestUser> = sqlx::query_as(
        "SELECT * FROM users WHERE username LIKE $1 ORDER BY username"
    )
    .bind("alice%")
    .fetch_all(&mut **db.tx())
    .await
    .unwrap();

    assert_eq!(results.len(), 3);
    assert!(results.iter().all(|u| u.username.starts_with("alice")));
}

#[tokio::test]
async fn test_case_when_expression() {
    let mut db = TestDb::new().await;
    db.clean().await.unwrap();

    let user1 = insert_user(db.tx(), "user1", "user1@example.com").await.unwrap();
    let user2 = insert_user(db.tx(), "user2", "user2@example.com").await.unwrap();

    insert_post(db.tx(), user1, "Post 1", "Content", true).await.unwrap();
    insert_post(db.tx(), user2, "Post 2", "Content", false).await.unwrap();

    // Use CASE to categorize posts
    let results: Vec<(String, String)> = sqlx::query_as(
        "SELECT title,
         CASE WHEN published THEN 'Published' ELSE 'Draft' END as status
         FROM posts
         ORDER BY title"
    )
    .fetch_all(&mut **db.tx())
    .await
    .unwrap();

    assert_eq!(results[0].1, "Published");
    assert_eq!(results[1].1, "Draft");
}

#[tokio::test]
async fn test_distinct_values() {
    let mut db = TestDb::new().await;
    db.clean().await.unwrap();

    let alice = insert_user(db.tx(), "alice", "alice@example.com").await.unwrap();

    // Insert posts with duplicate titles
    insert_post(db.tx(), alice, "Duplicate", "Content 1", true).await.unwrap();
    insert_post(db.tx(), alice, "Duplicate", "Content 2", true).await.unwrap();
    insert_post(db.tx(), alice, "Unique", "Content 3", true).await.unwrap();

    // Get distinct titles
    let results: Vec<(String,)> = sqlx::query_as(
        "SELECT DISTINCT title FROM posts ORDER BY title"
    )
    .fetch_all(&mut **db.tx())
    .await
    .unwrap();

    assert_eq!(results.len(), 2);
    assert_eq!(results[0].0, "Duplicate");
    assert_eq!(results[1].0, "Unique");
}

#[tokio::test]
async fn test_full_text_search() {
    let mut db = TestDb::new().await;
    db.clean().await.unwrap();

    let user = insert_user(db.tx(), "author", "author@example.com").await.unwrap();

    insert_post(db.tx(), user, "Rust Programming", "Learn Rust language", true).await.unwrap();
    insert_post(db.tx(), user, "Python Guide", "Python tutorial content", true).await.unwrap();
    insert_post(db.tx(), user, "Rust Web Development", "Building web apps with Rust", true)
        .await
        .unwrap();

    // Search for posts containing "Rust"
    let results: Vec<TestPost> = sqlx::query_as(
        "SELECT * FROM posts WHERE title ILIKE $1 OR content ILIKE $1 ORDER BY title"
    )
    .bind("%rust%")
    .fetch_all(&mut **db.tx())
    .await
    .unwrap();

    assert_eq!(results.len(), 2);
    assert!(results[0].title.contains("Rust"));
    assert!(results[1].title.contains("Rust"));
}

#[tokio::test]
async fn test_between_clause() {
    let mut db = TestDb::new().await;
    db.clean().await.unwrap();

    // Insert users with sequential IDs
    for i in 1..=10 {
        insert_user(db.tx(), &format!("user{}", i), &format!("user{}@example.com", i))
            .await
            .unwrap();
    }

    // Get users with ID between 3 and 7
    let results: Vec<TestUser> = sqlx::query_as(
        "SELECT * FROM users WHERE id BETWEEN $1 AND $2 ORDER BY id"
    )
    .bind(3i64)
    .bind(7i64)
    .fetch_all(&mut **db.tx())
    .await
    .unwrap();

    assert!(results.len() >= 3 && results.len() <= 5);
    assert!(results.iter().all(|u| u.id >= 3 && u.id <= 7));
}

#[tokio::test]
async fn test_coalesce_function() {
    let mut db = TestDb::new().await;
    db.clean().await.unwrap();

    insert_user(db.tx(), "alice", "alice@example.com").await.unwrap();

    // Query with COALESCE
    let results: Vec<(String, String)> = sqlx::query_as(
        "SELECT username, COALESCE(NULLIF(email, ''), 'no-email@example.com') as email
         FROM users"
    )
    .fetch_all(&mut **db.tx())
    .await
    .unwrap();

    assert!(!results.is_empty());
    assert_eq!(results[0].1, "alice@example.com");
}
