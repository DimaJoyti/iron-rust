//! Server Functions Example (Stub)
//!
//! This is a documentation example showing server function patterns.
//! For a working example, see server_functions_api.rs

#![allow(dead_code)]

// Example data model
#[derive(Debug, Clone)]
pub struct User {
    id: i64,
    email: String,
    name: String,
}

#[derive(Debug, Clone)]
pub struct Post {
    id: i64,
    user_id: i64,
    title: String,
}

// Example 1: Basic server function
pub async fn get_server_time() -> Result<i64, iron_core::server_fn::ServerFnError> {
    Ok(std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64)
}

// Example 2: Server function with parameters
pub async fn get_user(_id: i64) -> Result<User, iron_core::server_fn::ServerFnError> {
    Ok(User {
        id: 1,
        email: "user@example.com".to_string(),
        name: "Example User".to_string(),
    })
}

// Example 3: Server function with validation
pub async fn create_user(email: String, name: String) -> Result<User, iron_core::server_fn::ServerFnError> {
    if !email.contains('@') {
        return Err(iron_core::server_fn::ServerFnError::validation("Invalid email"));
    }
    if email.is_empty() || name.is_empty() {
        return Err(iron_core::server_fn::ServerFnError::validation("Empty field"));
    }

    Ok(User {
        id: 2,
        email,
        name,
    })
}

// Example 4: Server function with list results
pub async fn get_user_posts(_user_id: i64, _limit: i64) -> Result<Vec<Post>, iron_core::server_fn::ServerFnError> {
    Ok(vec![
        Post {
            id: 1,
            user_id: 1,
            title: "First Post".to_string(),
        },
    ])
}

fn main() {
    println!("Server Functions Example");
    println!("========================");
    println!();
    println!("This is a stub example showing server function patterns.");
    println!("For a working example with database integration, see server_functions_api.rs");
    println!();
    println!("Patterns demonstrated:");
    println!("1. Basic server functions");
    println!("2. Server functions with parameters");
    println!("3. Input validation");
    println!("4. List results");
}
