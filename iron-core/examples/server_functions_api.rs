//! Server Functions API Reference
//!
//! Complete API surface showing all available types, traits, and functions.

#![allow(dead_code)]

use iron_core::server_fn::prelude::*;
use iron_core::server_fn::ServerFnError;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

// ============================================================================
// TYPES
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
struct User {
    id: i64,
    email: String,
    name: String,
}

// ============================================================================
// ERROR HANDLING
// ============================================================================

fn error_examples() {
    // Create errors with different kinds
    let _db_err = ServerFnError::database("Connection failed");
    let _auth_err = ServerFnError::authentication("Login required");
    let _authz_err = ServerFnError::authorization("Permission denied");
    let _val_err = ServerFnError::validation("Invalid email");
    let _not_found = ServerFnError::not_found("User not found");
    let _internal = ServerFnError::internal("Something went wrong");

    // Add error codes and context
    let _err_with_code = ServerFnError::validation("Invalid email")
        .with_code("invalid_email")
        .with_context(serde_json::json!({
            "field": "email",
            "value": "invalid",
        }));

    // Error kinds
    let _kinds = [
        ErrorKind::Database,
        ErrorKind::Authentication,
        ErrorKind::Authorization,
        ErrorKind::Validation,
        ErrorKind::NotFound,
        ErrorKind::External,
        ErrorKind::RateLimit,
        ErrorKind::Internal,
        ErrorKind::Serialization,
    ];
}

// ============================================================================
// CONTEXT ACCESS
// ============================================================================

/// Example of accessing server context in a handler function
async fn context_examples() -> Result<(), ServerFnError> {
    // Get full server context
    let ctx = server_context!()?;

    // Access database pool
    let _pool = ctx.pool();
    let _pool2 = db_pool!()?;

    // Access request metadata
    let meta = &ctx.request_meta;
    let _request_id = &meta.request_id;
    let _client_ip = &meta.client_ip;
    let _user_agent = &meta.user_agent;
    let _path = &meta.path;
    let _method = &meta.method;

    // Check authentication
    let _is_auth = ctx.is_authenticated();

    // Get optional session
    let _session_opt = ctx.session();

    // Require authentication
    let _session = ctx.require_auth()?;
    let _session2 = require_auth!()?;

    Ok(())
}

// ============================================================================
// VALIDATION
// ============================================================================

/// Example validation patterns
async fn validation_examples(
    email: String,
    name: String,
    age: i32,
) -> Result<(), ServerFnError> {
    // Basic validation
    validate!(!email.is_empty(), "Email cannot be empty");
    validate!(email.contains('@'), "Invalid email format");
    validate!(email.len() <= 255, "Email too long");

    validate!(!name.is_empty(), "Name cannot be empty");
    validate!(name.len() <= 100, "Name too long");

    validate!(age >= 0, "Age must be positive");
    validate!(age <= 150, "Age must be realistic");

    Ok(())
}

// ============================================================================
// DATABASE QUERIES
// ============================================================================

/// Example database queries
async fn query_examples() -> Result<Vec<User>, ServerFnError> {
    let pool = db_pool!()?;

    // Simple query - runtime query (compile-time verification requires DATABASE_URL)
    let users: Vec<User> = sqlx::query_as::<_, User>("SELECT id, email, name FROM users LIMIT 10")
        .fetch_all(&pool)
        .await
        .map_err(|e| ServerFnError::database(&e.to_string()))?;

    // Query with parameters
    let _user: User = sqlx::query_as::<_, User>("SELECT id, email, name FROM users WHERE id = $1")
        .bind(1i64)
        .fetch_one(&pool)
        .await
        .map_err(|e| ServerFnError::database(&e.to_string()))?;

    // Query with optional result
    let _user_opt: Option<User> = sqlx::query_as::<_, User>("SELECT id, email, name FROM users WHERE email = $1")
        .bind("test@example.com")
        .fetch_optional(&pool)
        .await
        .map_err(|e| ServerFnError::database(&e.to_string()))?;

    Ok(users)
}

// ============================================================================
// TRANSACTIONS
// ============================================================================

/// Example transaction patterns
pub async fn transaction_examples(user_id: i64) -> Result<(), ServerFnError> {
    let pool = db_pool!()?;

    // Basic transaction
    let mut tx = pool.begin()
        .await
        .map_err(|e| ServerFnError::database(&e.to_string()))?;

    sqlx::query("UPDATE users SET active = true WHERE id = $1")
        .bind(user_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| ServerFnError::database(&e.to_string()))?;

    sqlx::query("INSERT INTO audit_log (user_id, action) VALUES ($1, $2)")
        .bind(user_id)
        .bind("activated")
        .execute(&mut *tx)
        .await
        .map_err(|e| ServerFnError::database(&e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ServerFnError::database(&e.to_string()))?;

    // Transaction with return value
    let mut tx = pool.begin()
        .await
        .map_err(|e| ServerFnError::database(&e.to_string()))?;

    let count: i64 = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM users")
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| ServerFnError::database(&e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ServerFnError::database(&e.to_string()))?;

    let _count = count;
    Ok(())
}

// ============================================================================
// AUTHENTICATION PATTERNS
// ============================================================================

/// Public endpoint example
async fn public_endpoint() -> Result<String, ServerFnError> {
    // No authentication required
    Ok("Public data".to_string())
}

/// Authenticated endpoint example
async fn authenticated_endpoint() -> Result<String, ServerFnError> {
    // Require authentication
    let session = require_auth!()?;
    Ok(format!("Hello user {}", session.user_id))
}

/// Conditional authentication example
async fn conditional_auth() -> Result<String, ServerFnError> {
    // Optional authentication
    let ctx = server_context!()?;

    if let Some(session) = ctx.session() {
        Ok(format!("Authenticated as {}", session.user_id))
    } else {
        Ok("Public access".to_string())
    }
}

// ============================================================================
// CRUD OPERATIONS
// ============================================================================

/// Example: Create user
async fn create_user(email: String, name: String) -> Result<User, ServerFnError> {
    validate!(email.contains('@'), "Invalid email");
    validate!(!name.is_empty(), "Name required");

    let pool = db_pool!()?;

    sqlx::query_as::<_, User>(
        "INSERT INTO users (email, name) VALUES ($1, $2) RETURNING id, email, name"
    )
    .bind(email)
    .bind(name)
    .fetch_one(&pool)
    .await
    .map_err(|e| ServerFnError::database(&e.to_string()))
}

/// Example: Read user
async fn read_user(id: i64) -> Result<User, ServerFnError> {
    let pool = db_pool!()?;

    sqlx::query_as::<_, User>("SELECT id, email, name FROM users WHERE id = $1")
        .bind(id)
        .fetch_one(&pool)
        .await
        .map_err(|e| ServerFnError::database(&e.to_string()))
}

/// Example: Update user
async fn update_user(id: i64, name: String) -> Result<User, ServerFnError> {
    validate!(!name.is_empty(), "Name required");

    let session = require_auth!()?;
    let pool = db_pool!()?;

    // Check ownership
    let user = read_user(id).await?;
    if user.id != session.user_id {
        return Err(ServerFnError::authorization("Not authorized"));
    }

    sqlx::query_as::<_, User>(
        "UPDATE users SET name = $1 WHERE id = $2 RETURNING id, email, name"
    )
    .bind(name)
    .bind(id)
    .fetch_one(&pool)
    .await
    .map_err(|e| ServerFnError::database(&e.to_string()))
}

/// Example: Delete user
async fn delete_user(id: i64) -> Result<(), ServerFnError> {
    let session = require_auth!()?;

    // Only delete own account
    if id != session.user_id {
        return Err(ServerFnError::authorization("Can only delete own account"));
    }

    let pool = db_pool!()?;

    let mut tx = pool.begin()
        .await
        .map_err(|e| ServerFnError::database(&e.to_string()))?;

    // Delete related records
    sqlx::query("DELETE FROM user_sessions WHERE user_id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(|e| ServerFnError::database(&e.to_string()))?;

    // Delete user
    sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(|e| ServerFnError::database(&e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ServerFnError::database(&e.to_string()))
}

// ============================================================================
// LIST AND PAGINATION
// ============================================================================

/// Example: List users with pagination
async fn list_users(limit: i64, offset: i64) -> Result<Vec<User>, ServerFnError> {
    validate!(limit > 0, "Limit must be positive");
    validate!(limit <= 100, "Limit cannot exceed 100");
    validate!(offset >= 0, "Offset must be non-negative");

    let pool = db_pool!()?;

    sqlx::query_as::<_, User>(
        "SELECT id, email, name FROM users ORDER BY id LIMIT $1 OFFSET $2"
    )
    .bind(limit)
    .bind(offset)
    .fetch_all(&pool)
    .await
    .map_err(|e| ServerFnError::database(&e.to_string()))
}

/// Example: Search users
async fn search_users(query: String) -> Result<Vec<User>, ServerFnError> {
    validate!(!query.is_empty(), "Search query required");
    validate!(query.len() <= 100, "Query too long");

    let pool = db_pool!()?;
    let pattern = format!("%{}%", query);

    sqlx::query_as::<_, User>(
        "SELECT id, email, name FROM users WHERE name ILIKE $1 OR email ILIKE $1 LIMIT 50"
    )
    .bind(pattern)
    .fetch_all(&pool)
    .await
    .map_err(|e| ServerFnError::database(&e.to_string()))
}

// ============================================================================
// COMPLEX OPERATIONS
// ============================================================================

/// Example: Bulk update
async fn bulk_update(user_ids: Vec<i64>, active: bool) -> Result<i64, ServerFnError> {
    validate!(!user_ids.is_empty(), "User IDs required");
    validate!(user_ids.len() <= 1000, "Too many user IDs");

    let pool = db_pool!()?;

    let result = sqlx::query(
        "UPDATE users SET active = $1 WHERE id = ANY($2)"
    )
    .bind(active)
    .bind(&user_ids)
    .execute(&pool)
    .await
    .map_err(|e| ServerFnError::database(&e.to_string()))?;

    Ok(result.rows_affected() as i64)
}

/// Example: Conditional update
async fn conditional_update(
    id: i64,
    name: Option<String>,
    email: Option<String>,
) -> Result<User, ServerFnError> {
    // Validate at least one field provided
    if name.is_none() && email.is_none() {
        return Err(ServerFnError::validation("At least one field required"));
    }

    // Validate fields if provided
    if let Some(ref n) = name {
        validate!(!n.is_empty(), "Name cannot be empty");
    }
    if let Some(ref e) = email {
        validate!(e.contains('@'), "Invalid email");
    }

    let pool = db_pool!()?;

    // Build dynamic query based on which fields are provided
    match (name, email) {
        (Some(n), Some(e)) => {
            sqlx::query_as::<_, User>(
                "UPDATE users SET name = $1, email = $2 WHERE id = $3 RETURNING id, email, name"
            )
            .bind(n)
            .bind(e)
            .bind(id)
            .fetch_one(&pool)
            .await
            .map_err(|e| ServerFnError::database(&e.to_string()))
        }
        (Some(n), None) => {
            sqlx::query_as::<_, User>(
                "UPDATE users SET name = $1 WHERE id = $2 RETURNING id, email, name"
            )
            .bind(n)
            .bind(id)
            .fetch_one(&pool)
            .await
            .map_err(|e| ServerFnError::database(&e.to_string()))
        }
        (None, Some(e)) => {
            sqlx::query_as::<_, User>(
                "UPDATE users SET email = $1 WHERE id = $2 RETURNING id, email, name"
            )
            .bind(e)
            .bind(id)
            .fetch_one(&pool)
            .await
            .map_err(|e| ServerFnError::database(&e.to_string()))
        }
        (None, None) => unreachable!(),
    }
}

fn main() {
    println!("Server Functions API Reference");
    println!("===============================");
    println!();
    println!("This file demonstrates the complete API surface of the");
    println!("Iron framework server functions system.");
    println!();
    println!("Categories:");
    println!("  - Error Handling");
    println!("  - Context Access");
    println!("  - Validation");
    println!("  - Database Queries");
    println!("  - Transactions");
    println!("  - Authentication Patterns");
    println!("  - CRUD Operations");
    println!("  - List and Pagination");
    println!("  - Complex Operations");
    println!();
    println!("See the source code for detailed examples of each pattern.");
}
