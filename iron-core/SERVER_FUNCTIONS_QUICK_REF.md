# Server Functions Quick Reference

## Setup

```rust
use iron_core::server_fn::prelude::*;
```

## Define Server Function

```rust
#[server(FunctionName)]
pub async fn function_name(param: Type) -> Result<ReturnType, ServerFnError> {
    // Implementation
    Ok(result)
}
```

## Macros

| Macro | Purpose | Example |
|-------|---------|---------|
| `server_context!()` | Get server context | `let ctx = server_context!()?;` |
| `db_pool!()` | Get database pool | `let pool = db_pool!()?;` |
| `require_auth!()` | Require authentication | `let session = require_auth!()?;` |
| `validate!()` | Validate input | `validate!(x > 0, "Must be positive");` |
| `db_query!()` | Execute query | `db_query! { query.fetch_one(&pool).await }` |
| `transaction!()` | Run transaction | `transaction!(pool, \|tx\| { ... })` |

## Context Access

```rust
#[server(MyFn)]
pub async fn my_fn() -> Result<(), ServerFnError> {
    let ctx = server_context!()?;

    // Database
    let pool = ctx.pool();

    // Request metadata
    let request_id = &ctx.request_meta.request_id;
    let client_ip = &ctx.request_meta.client_ip;

    // Authentication
    let is_auth = ctx.is_authenticated();
    let session = ctx.session();  // Option<&Session>
    let session = ctx.require_auth()?;  // Result<&Session>

    Ok(())
}
```

## Error Handling

```rust
// Create errors
ServerFnError::database("Connection failed")
ServerFnError::authentication("Login required")
ServerFnError::authorization("Permission denied")
ServerFnError::validation("Invalid input")
ServerFnError::not_found("Not found")
ServerFnError::internal("Internal error")

// With error codes
ServerFnError::validation("Invalid email")
    .with_code("invalid_email")
    .with_context(json!({"field": "email"}))
```

## Database Queries

```rust
// Simple query
let users = db_query! {
    sqlx::query_as!(User, "SELECT * FROM users")
        .fetch_all(&pool)
        .await
}?;

// With parameters
let user = db_query! {
    sqlx::query_as!(User, "SELECT * FROM users WHERE id = $1", id)
        .fetch_one(&pool)
        .await
}?;

// Optional result
let user = db_query! {
    sqlx::query_as!(User, "SELECT * FROM users WHERE id = $1", id)
        .fetch_optional(&pool)
        .await
}?;
```

## Validation

```rust
validate!(!email.is_empty(), "Email required");
validate!(email.contains('@'), "Invalid email");
validate!(email.len() <= 255, "Email too long");
validate!(age >= 0 && age <= 150, "Invalid age");
```

## Transactions

```rust
transaction!(pool, |tx| {
    db_query! {
        sqlx::query!("UPDATE accounts SET balance = balance - $1 WHERE id = $2", amount, from_id)
            .execute(&mut *tx)
            .await
    }?;

    db_query! {
        sqlx::query!("UPDATE accounts SET balance = balance + $1 WHERE id = $2", amount, to_id)
            .execute(&mut *tx)
            .await
    }?;

    Ok(())
})
```

## Authentication

```rust
// Public (no auth required)
#[server(PublicFn)]
pub async fn public_fn() -> Result<String, ServerFnError> {
    Ok("Public".to_string())
}

// Requires auth
#[server(SecureFn)]
pub async fn secure_fn() -> Result<String, ServerFnError> {
    let session = require_auth!()?;
    Ok(format!("User: {}", session.user_id))
}

// Optional auth
#[server(MaybeFn)]
pub async fn maybe_fn() -> Result<String, ServerFnError> {
    let ctx = server_context!()?;
    if let Some(session) = ctx.session() {
        Ok(format!("Auth: {}", session.user_id))
    } else {
        Ok("Public".to_string())
    }
}
```

## CRUD Pattern

```rust
// Create
#[server(CreateUser)]
pub async fn create_user(email: String, name: String) -> Result<User, ServerFnError> {
    validate!(email.contains('@'), "Invalid email");
    let pool = db_pool!()?;
    db_query! {
        sqlx::query_as!(User, "INSERT INTO users (email, name) VALUES ($1, $2) RETURNING *", email, name)
            .fetch_one(&pool).await
    }
}

// Read
#[server(GetUser)]
pub async fn get_user(id: i64) -> Result<User, ServerFnError> {
    let pool = db_pool!()?;
    db_query! {
        sqlx::query_as!(User, "SELECT * FROM users WHERE id = $1", id)
            .fetch_one(&pool).await
    }
}

// Update
#[server(UpdateUser)]
pub async fn update_user(id: i64, name: String) -> Result<User, ServerFnError> {
    let session = require_auth!()?;
    validate!(session.user_id == id, "Not authorized");
    let pool = db_pool!()?;
    db_query! {
        sqlx::query_as!(User, "UPDATE users SET name = $1 WHERE id = $2 RETURNING *", name, id)
            .fetch_one(&pool).await
    }
}

// Delete
#[server(DeleteUser)]
pub async fn delete_user(id: i64) -> Result<(), ServerFnError> {
    let session = require_auth!()?;
    validate!(session.user_id == id, "Not authorized");
    let pool = db_pool!()?;
    db_query! {
        sqlx::query!("DELETE FROM users WHERE id = $1", id)
            .execute(&pool).await
    }?;
    Ok(())
}
```

## Leptos Integration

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
                Ok(user) => view! {
                    <div>
                        <h2>{user.name}</h2>
                        <p>{user.email}</p>
                    </div>
                }.into_view(),
                Err(e) => view! {
                    <p class="error">{e.to_string()}</p>
                }.into_view()
            })}
        </Suspense>
    }
}
```

## Forms

```rust
#[component]
fn CreateForm() -> impl IntoView {
    let (name, set_name) = create_signal(String::new());
    let (error, set_error) = create_signal(None::<String>);

    let submit = create_action(|input: &String| {
        let name = input.clone();
        async move { create_user("email@example.com".to_string(), name).await }
    });

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        submit.dispatch(name.get());
    };

    create_effect(move |_| {
        if let Some(result) = submit.value().get() {
            match result {
                Ok(_) => set_name.set(String::new()),
                Err(e) => set_error.set(Some(e.message)),
            }
        }
    });

    view! {
        <form on:submit=on_submit>
            <input
                type="text"
                prop:value=move || name.get()
                on:input=move |ev| set_name.set(event_target_value(&ev))
            />
            <button type="submit">"Create"</button>
            {move || error.get().map(|e| view! { <p class="error">{e}</p> })}
        </form>
    }
}
```

## Hydration

```rust
use iron_core::ssr::{HydrationBuilder, HydrationMetadata};

let hydration = HydrationBuilder::new()
    .with_metadata(HydrationMetadata {
        timestamp: current_timestamp(),
        version: "1.0.0".to_string(),
        partial: false,
    })
    .add_state("users", &users)?
    .add_state("config", &config)?
    .build();

let script = hydration.to_inline_script()?;
// Embed in HTML: {script}
```

## Server Setup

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

    provide_context(app_state.context.clone());

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app).await?;

    Ok(())
}
```

## Common Patterns

### List with Pagination

```rust
#[server(ListUsers)]
pub async fn list_users(limit: i64, offset: i64) -> Result<Vec<User>, ServerFnError> {
    validate!(limit > 0 && limit <= 100, "Invalid limit");
    validate!(offset >= 0, "Invalid offset");
    let pool = db_pool!()?;
    db_query! {
        sqlx::query_as!(User, "SELECT * FROM users LIMIT $1 OFFSET $2", limit, offset)
            .fetch_all(&pool).await
    }
}
```

### Search

```rust
#[server(SearchUsers)]
pub async fn search_users(query: String) -> Result<Vec<User>, ServerFnError> {
    validate!(!query.is_empty() && query.len() <= 100, "Invalid query");
    let pool = db_pool!()?;
    let pattern = format!("%{}%", query);
    db_query! {
        sqlx::query_as!(User, "SELECT * FROM users WHERE name ILIKE $1", pattern)
            .fetch_all(&pool).await
    }
}
```

### Bulk Operations

```rust
#[server(BulkUpdate)]
pub async fn bulk_update(ids: Vec<i64>, active: bool) -> Result<i64, ServerFnError> {
    validate!(!ids.is_empty() && ids.len() <= 1000, "Invalid IDs");
    let pool = db_pool!()?;
    let result = db_query! {
        sqlx::query!("UPDATE users SET active = $1 WHERE id = ANY($2)", active, &ids)
            .execute(&pool).await
    }?;
    Ok(result.rows_affected() as i64)
}
```

## Error Kinds

```rust
match error.kind {
    ErrorKind::Database => /* Database error */,
    ErrorKind::Authentication => /* Show login */,
    ErrorKind::Authorization => /* Permission denied */,
    ErrorKind::Validation => /* Show validation errors */,
    ErrorKind::NotFound => /* Show 404 */,
    ErrorKind::Internal => /* Show generic error */,
    _ => /* Other errors */,
}
```
