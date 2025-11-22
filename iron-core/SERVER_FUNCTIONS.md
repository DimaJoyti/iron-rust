# Server Functions in Iron Framework

Type-safe server functions for seamless client-server communication with Leptos and SQLx.

## Overview

Server functions provide a type-safe way to call server-side code from client components, with automatic serialization, error handling, and context injection.

## Quick Start

### Basic Server Function

```rust
use iron_core::server_fn::prelude::*;

#[server(GetUser)]
pub async fn get_user(id: i64) -> Result<User, ServerFnError> {
    let pool = db_pool!()?;

    db_query! {
        sqlx::query_as!(User, "SELECT * FROM users WHERE id = $1", id)
            .fetch_one(&pool)
            .await
    }
}
```

### Using in Leptos Components

```rust
#[component]
fn UserProfile(id: i64) -> impl IntoView {
    let user = create_resource(
        move || id,
        |id| async move { get_user(id).await }
    );

    view! {
        <Suspense fallback=|| view! { <p>"Loading..."</p> }>
            {move || user.get().map(|result| match result {
                Ok(user) => view! { <div>{user.name}</div> },
                Err(e) => view! { <p class="error">{e.to_string()}</p> }
            })}
        </Suspense>
    }
}
```

## Core Concepts

### Server Context

Every server function has access to a `ServerContext` containing:

- **Database Pool**: `PgPool` for database queries
- **Request Metadata**: Request ID, IP, user agent, path, method
- **Session**: Optional authenticated user session

Access context in server functions:

```rust
#[server(MyFunction)]
pub async fn my_function() -> Result<(), ServerFnError> {
    let ctx = server_context!()?;
    let pool = ctx.pool();
    let session = ctx.session(); // Option<&Session>
    Ok(())
}
```

### Helper Macros

#### `server_context!()`

Extract server context or return error:

```rust
let ctx = server_context!()?;
```

#### `db_pool!()`

Get database pool directly:

```rust
let pool = db_pool!()?;
```

#### `require_auth!()`

Require authentication, return error if not authenticated:

```rust
#[server(SecureFunction)]
pub async fn secure_function() -> Result<(), ServerFnError> {
    let session = require_auth!()?;
    let user_id = session.user_id;
    // Only authenticated users reach here
    Ok(())
}
```

#### `validate!()`

Validate input and return error if validation fails:

```rust
validate!(email.contains('@'), "Invalid email format");
validate!(name.len() <= 100, "Name too long");
```

#### `db_query!()`

Execute database query with automatic error conversion:

```rust
db_query! {
    sqlx::query_as!(User, "SELECT * FROM users WHERE id = $1", id)
        .fetch_one(&pool)
        .await
}
```

#### `transaction!()`

Execute operations in a database transaction:

```rust
#[server(TransferFunds)]
pub async fn transfer_funds(from: i64, to: i64, amount: i64) -> Result<(), ServerFnError> {
    let pool = db_pool!()?;

    transaction!(pool, |tx| {
        sqlx::query!("UPDATE accounts SET balance = balance - $1 WHERE id = $2", amount, from)
            .execute(&mut *tx)
            .await?;

        sqlx::query!("UPDATE accounts SET balance = balance + $1 WHERE id = $2", amount, to)
            .execute(&mut *tx)
            .await?;

        Ok(())
    })
}
```

## Common Patterns

### 1. Simple Query

```rust
#[server(GetUsers)]
pub async fn get_users() -> Result<Vec<User>, ServerFnError> {
    let pool = db_pool!()?;

    db_query! {
        sqlx::query_as!(User, "SELECT * FROM users LIMIT 10")
            .fetch_all(&pool)
            .await
    }
}
```

### 2. Query with Parameters

```rust
#[server(SearchUsers)]
pub async fn search_users(query: String) -> Result<Vec<User>, ServerFnError> {
    validate!(!query.is_empty(), "Search query cannot be empty");
    validate!(query.len() <= 100, "Search query too long");

    let pool = db_pool!()?;
    let search_pattern = format!("%{}%", query);

    db_query! {
        sqlx::query_as!(
            User,
            "SELECT * FROM users WHERE name ILIKE $1 OR email ILIKE $1",
            search_pattern
        )
        .fetch_all(&pool)
        .await
    }
}
```

### 3. Authenticated Query

```rust
#[server(GetMyProfile)]
pub async fn get_my_profile() -> Result<Profile, ServerFnError> {
    let session = require_auth!()?;
    let pool = db_pool!()?;

    db_query! {
        sqlx::query_as!(
            Profile,
            "SELECT * FROM profiles WHERE user_id = $1",
            session.user_id
        )
        .fetch_one(&pool)
        .await
    }
}
```

### 4. Create with Validation

```rust
#[server(CreatePost)]
pub async fn create_post(title: String, content: String) -> Result<Post, ServerFnError> {
    let session = require_auth!()?;

    // Validate inputs
    validate!(!title.is_empty(), "Title cannot be empty");
    validate!(title.len() <= 200, "Title too long");
    validate!(!content.is_empty(), "Content cannot be empty");

    let pool = db_pool!()?;

    db_query! {
        sqlx::query_as!(
            Post,
            r#"
            INSERT INTO posts (user_id, title, content, published)
            VALUES ($1, $2, $3, false)
            RETURNING *
            "#,
            session.user_id,
            title,
            content
        )
        .fetch_one(&pool)
        .await
    }
}
```

### 5. Update with Authorization

```rust
#[server(UpdatePost)]
pub async fn update_post(id: i64, title: String) -> Result<Post, ServerFnError> {
    let session = require_auth!()?;
    let pool = db_pool!()?;

    // Fetch post to check ownership
    let post = db_query! {
        sqlx::query_as!(Post, "SELECT * FROM posts WHERE id = $1", id)
            .fetch_one(&pool)
            .await
    }?;

    // Check ownership
    if post.user_id != session.user_id {
        return Err(ServerFnError::authorization("Not authorized to update this post"));
    }

    // Update
    db_query! {
        sqlx::query_as!(
            Post,
            "UPDATE posts SET title = $1 WHERE id = $2 RETURNING *",
            title,
            id
        )
        .fetch_one(&pool)
        .await
    }
}
```

### 6. Transaction Example

```rust
#[server(DeleteUserAccount)]
pub async fn delete_user_account() -> Result<(), ServerFnError> {
    let session = require_auth!()?;
    let pool = db_pool!()?;

    transaction!(pool, |tx| {
        // Delete user's posts
        db_query! {
            sqlx::query!("DELETE FROM posts WHERE user_id = $1", session.user_id)
                .execute(&mut *tx)
                .await
        }?;

        // Delete user's profile
        db_query! {
            sqlx::query!("DELETE FROM profiles WHERE user_id = $1", session.user_id)
                .execute(&mut *tx)
                .await
        }?;

        // Delete user
        db_query! {
            sqlx::query!("DELETE FROM users WHERE id = $1", session.user_id)
                .execute(&mut *tx)
                .await
        }?;

        Ok(())
    })
}
```

## Error Handling

### Error Types

Server functions use `ServerFnError` with different kinds:

- `Database`: Database operation failed
- `Authentication`: Authentication required or failed
- `Authorization`: Permission denied
- `Validation`: Invalid input
- `NotFound`: Resource not found
- `Internal`: Internal server error

### Creating Errors

```rust
// Using builder pattern
ServerFnError::validation("Invalid email")
    .with_code("invalid_email");

// Different error kinds
ServerFnError::database("Connection failed");
ServerFnError::authentication("Login required");
ServerFnError::authorization("Permission denied");
ServerFnError::not_found("User not found");
ServerFnError::internal("Something went wrong");
```

### Handling Errors in Components

```rust
#[component]
fn MyComponent() -> impl IntoView {
    let data = create_resource(
        || (),
        |_| async move { my_server_fn().await }
    );

    view! {
        <Suspense fallback=|| view! { <p>"Loading..."</p> }>
            {move || data.get().map(|result| match result {
                Ok(value) => view! { <div>{value}</div> }.into_view(),
                Err(e) => match e.kind {
                    ErrorKind::Authentication => view! { <LoginPrompt/> }.into_view(),
                    ErrorKind::NotFound => view! { <NotFoundPage/> }.into_view(),
                    _ => view! { <ErrorMessage error=e/> }.into_view(),
                }
            })}
        </Suspense>
    }
}
```

## Hydration

### Server-Side Hydration

Embed state in HTML for client hydration:

```rust
use iron_core::ssr::{HydrationBuilder, HydrationMetadata};

let hydration = HydrationBuilder::new()
    .with_metadata(HydrationMetadata {
        timestamp: current_timestamp(),
        version: "1.0.0".to_string(),
        partial: false,
    })
    .add_state("initial_users", &users)?
    .add_state("config", &app_config)?
    .build();

let script = hydration.to_inline_script()?;
// Embed script in HTML
```

### Client-Side Rehydration

```rust
// In client code
if let Some(hydration) = window.__IRON_HYDRATION__ {
    let initial_users: Vec<User> = hydration.state.get("initial_users")?;
    // Use pre-loaded data
}
```

### Selective Hydration

Hydrate specific components with priority:

```rust
let hydration = HydrationBuilder::new()
    .add_state("critical_data", &data)?
    .add_marker("#app-header", "critical_data", 10)
    .add_marker("#user-profile", "user_data", 5)
    .build();
```

## Server Setup

### Configure Application State

```rust
use iron_core::server_fn::{AppState, ServerContext};
use iron_core::db::create_pool;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let pool = create_pool(&database_url).await?;
    let context = ServerContext::new(pool);
    let app_state = AppState::with_context(context);

    let app = Router::new()
        .route("/", get(handler))
        .with_state(app_state);

    // Provide context for Leptos
    provide_context(app_state.context.clone());

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app).await?;

    Ok(())
}
```

## Best Practices

1. **Always Validate Input**: Use `validate!()` macro for input validation
2. **Use Transactions**: Wrap multi-step operations in transactions
3. **Handle Errors**: Provide meaningful error messages with error codes
4. **Require Auth**: Use `require_auth!()` for protected endpoints
5. **Limit Results**: Always limit query results to prevent large responses
6. **Type Safety**: Let Rust's type system prevent errors at compile time
7. **Hydration**: Preload critical data for better perceived performance

## Examples

See `examples/server_functions.rs` for comprehensive examples of:
- Basic server functions
- Database queries
- Authentication
- Validation
- Transactions
- Error handling
- Batch operations

See `examples/server_functions_integration.rs` for full integration with:
- Leptos components
- Hydration
- Forms
- Real-time updates

## API Reference

### Prelude

```rust
use iron_core::server_fn::prelude::*;
```

Includes:
- `ServerContext`, `Session`, `RequestMeta`
- `ServerFnError`, `ServerFnResult`, `ErrorKind`
- `server` attribute macro
- Helper macros: `server_context!`, `db_pool!`, `require_auth!`, `validate!`, `db_query!`, `transaction!`
- Database types: `DbError`, `DbResult`, `PgPool`, `Repository`

## Architecture

```
┌─────────────────────────────────────────┐
│         Leptos Component                │
│  create_resource(|| get_user(1).await)  │
└─────────────────┬───────────────────────┘
                  │
                  │ HTTP Request (JSON)
                  ▼
┌─────────────────────────────────────────┐
│         Server Function Handler          │
│    #[server(GetUser)]                   │
│    pub async fn get_user(id: i64)       │
└─────────────────┬───────────────────────┘
                  │
                  │ Extract Context
                  ▼
┌─────────────────────────────────────────┐
│         Server Context                   │
│  - PgPool (database)                    │
│  - Session (auth)                       │
│  - RequestMeta                          │
└─────────────────┬───────────────────────┘
                  │
                  │ Query Database
                  ▼
┌─────────────────────────────────────────┐
│         PostgreSQL Database              │
│  SQLx compile-time verified queries     │
└─────────────────┬───────────────────────┘
                  │
                  │ Serialize Result
                  ▼
┌─────────────────────────────────────────┐
│         HTTP Response (JSON)             │
│    Ok(User { ... })                     │
└─────────────────────────────────────────┘
```
