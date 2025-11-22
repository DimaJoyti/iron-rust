# Iron Framework - Quick Start Guide

**Get from zero to production-ready Rust web app in 5 minutes**

---

## Installation

```bash
# Clone and build
git clone https://github.com/yourusername/iron-rust
cd iron-rust
cargo build --release

# Add to PATH
export PATH="$PWD/target/release:$PATH"

# Verify installation
iron --version
```

---

## Create Your First App

### Basic App (No Database)

```bash
# Create project
iron new my-app --no-db

# Start development server
cd my-app
iron dev

# Visit http://localhost:3000
# Edit files and see changes in <2s!
```

### Full-Stack App (With Database)

```bash
# Create project with database
iron new my-app

# Setup environment
cd my-app
cp .env.example .env

# Edit .env with your database URL
# DATABASE_URL=postgresql://user:pass@localhost/my_app_dev

# Create database and run migrations
createdb my_app_dev
sqlx migrate run

# Start development server
iron dev
```

---

## Project Structure

```
my-app/
├── src/
│   ├── main.rs          # Entry point + SSR setup
│   ├── app.rs           # Root Leptos component
│   └── routes/          # File-based routes
│       ├── index.rs     # / (homepage)
│       ├── about.rs     # /about
│       └── users/
│           ├── [id].rs  # /users/:id (dynamic)
│           └── mod.rs   # /users (list)
├── migrations/          # Database migrations (SQLx)
├── static/             # Static assets
├── Cargo.toml          # Dependencies
├── iron.toml           # Framework config
└── .env                # Environment variables
```

---

## File-Based Routing

### Static Routes

**File**: `src/routes/about.rs`
```rust
use axum::{response::Html, routing::get, Router};

pub fn router() -> Router {
    Router::new().route("/", get(about_handler))
}

async fn about_handler() -> Html<&'static str> {
    Html("<h1>About Page</h1>")
}
```

**URL**: `/about`

### Dynamic Routes

**File**: `src/routes/users/[id].rs`
```rust
use axum::{
    extract::Path,
    response::Html,
    routing::get,
    Router,
};

pub fn router() -> Router {
    Router::new().route("/", get(user_handler))
}

async fn user_handler(Path(id): Path<String>) -> Html<String> {
    Html(format!("<h1>User: {}</h1>", id))
}
```

**URL**: `/users/123` → `id = "123"`

### Nested Routes

**File**: `src/routes/blog/posts/[slug].rs`

**URL**: `/blog/posts/hello-world`

---

## Database Integration

### Configuration

**File**: `.env`
```env
DATABASE_URL=postgresql://localhost/my_app_dev
```

**File**: `iron.toml`
```toml
[database]
url = "${DATABASE_URL}"
min_connections = 2
max_connections = 10
```

### Repository Pattern

```rust
use iron_core::db::{PgPool, Repository, DbError};
use sqlx::FromRow;

#[derive(FromRow)]
struct User {
    id: i64,
    email: String,
    name: String,
}

struct UserRepository {
    pool: PgPool,
}

impl UserRepository {
    async fn find_by_email(&self, email: &str) -> Result<Option<User>, DbError> {
        sqlx::query_as::<_, User>(
            "SELECT id, email, name FROM users WHERE email = $1"
        )
        .bind(email)
        .fetch_optional(&self.pool)
        .await
        .map_err(DbError::from)
    }

    async fn create(&self, email: &str, name: &str) -> Result<User, DbError> {
        sqlx::query_as::<_, User>(
            "INSERT INTO users (email, name) VALUES ($1, $2) RETURNING *"
        )
        .bind(email)
        .bind(name)
        .fetch_one(&self.pool)
        .await
        .map_err(DbError::from)
    }
}
```

### Migrations

```bash
# Create migration
sqlx migrate add create_users_table

# Edit migrations/xxx_create_users_table.sql
CREATE TABLE users (
    id BIGSERIAL PRIMARY KEY,
    email VARCHAR(255) UNIQUE NOT NULL,
    name VARCHAR(255) NOT NULL,
    created_at TIMESTAMPTZ DEFAULT NOW()
);

# Run migrations
sqlx migrate run
```

---

## Leptos SSR Components

### Basic Component

**File**: `src/app.rs`
```rust
use leptos::*;

#[component]
pub fn App() -> impl IntoView {
    let (count, set_count) = create_signal(0);

    view! {
        <div>
            <h1>"Counter: " {count}</h1>
            <button on:click=move |_| set_count.update(|n| *n += 1)>
                "Increment"
            </button>
        </div>
    }
}
```

### Server Functions

```rust
use leptos::*;
use iron_core::server_fn::prelude::*;

#[server]
pub async fn get_user(id: i64) -> Result<User, ServerFnError> {
    let pool = db_pool()?;
    let user = sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE id = $1"
    )
    .bind(id)
    .fetch_one(&pool)
    .await?;

    Ok(user)
}

#[component]
pub fn UserProfile(id: i64) -> impl IntoView {
    let user = create_resource(
        move || id,
        |id| async move { get_user(id).await }
    );

    view! {
        <Suspense fallback=|| view! { <p>"Loading..."</p> }>
            {move || user.get().map(|result| match result {
                Ok(user) => view! { <h1>{user.name}</h1> }.into_view(),
                Err(e) => view! { <p>"Error: " {e.to_string()}</p> }.into_view(),
            })}
        </Suspense>
    }
}
```

### Authenticated Server Functions

```rust
#[server]
pub async fn update_profile(name: String) -> Result<(), ServerFnError> {
    let ctx = server_context()?;
    let session = ctx.require_auth()?; // Returns error if not authenticated

    let pool = db_pool()?;
    sqlx::query("UPDATE users SET name = $1 WHERE id = $2")
        .bind(&name)
        .bind(session.user_id)
        .execute(&pool)
        .await?;

    Ok(())
}
```

---

## Development Workflow

### Hot Reload

**Automatic** - Just save your files!

```bash
# Start dev server
iron dev

# Edit any file:
# - src/**/*.rs
# - Cargo.toml
# - iron.toml

# Browser auto-reloads in <2s
```

### Error Overlay

When compilation fails:
- ✅ Syntax-highlighted error display
- ✅ File location and line number
- ✅ Code snippet with context
- ✅ Stack trace for runtime errors
- ✅ Keyboard shortcuts (ESC to close, R to reload)

### Performance

- File change detection: <50ms
- WebSocket notification: <10ms
- Rebuild + reload: <2s total
- No manual refresh needed!

---

## Configuration

### iron.toml

```toml
[server]
host = "127.0.0.1"
port = 3000

[database]
url = "${DATABASE_URL}"
min_connections = 2
max_connections = 10
connect_timeout = 5

[hot_reload]
enabled = true
websocket_port = 3001
debounce_ms = 300
watch_paths = ["src", "Cargo.toml"]
ignore_patterns = ["target", ".git", "*.swp"]

[leptos]
env = "DEV"
site_addr = "127.0.0.1:3000"
reload_port = 3001
```

### Environment Variables

**File**: `.env`
```env
# Database
DATABASE_URL=postgresql://localhost/my_app_dev

# Server
HOST=127.0.0.1
PORT=3000

# Logging
RUST_LOG=info

# Leptos (development)
LEPTOS_OUTPUT_NAME=my_app
LEPTOS_SITE_ROOT=target/site
LEPTOS_SITE_PKG_DIR=pkg
LEPTOS_SITE_ADDR=127.0.0.1:3000
LEPTOS_RELOAD_PORT=3001
```

---

## Testing

### Run All Tests

```bash
# All tests
cargo test

# Specific features
cargo test --features hot-reload

# With output
cargo test -- --nocapture

# Single test
cargo test test_name
```

### Write Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_user_repository() {
        let pool = PgPool::connect("postgresql://localhost/test").await.unwrap();
        let repo = UserRepository { pool };

        let user = repo.create("test@example.com", "Test User").await.unwrap();
        assert_eq!(user.email, "test@example.com");

        let found = repo.find_by_email("test@example.com").await.unwrap();
        assert!(found.is_some());
    }
}
```

---

## Common Patterns

### Database Connection in Routes

```rust
use axum::{extract::State, response::Json};
use iron_core::db::PgPool;

async fn list_users(
    State(pool): State<PgPool>
) -> Json<Vec<User>> {
    let users = sqlx::query_as::<_, User>("SELECT * FROM users")
        .fetch_all(&pool)
        .await
        .unwrap();

    Json(users)
}
```

### Error Handling

```rust
use iron_core::db::DbError;

async fn get_user(id: i64, pool: PgPool) -> Result<User, DbError> {
    sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1")
        .bind(id)
        .fetch_optional(&pool)
        .await?
        .ok_or_else(|| DbError::NotFound(format!("User {} not found", id)))
}
```

### Pagination

```rust
use iron_core::db::{PaginationParams, PaginatedResponse};

async fn list_users_paginated(
    params: PaginationParams
) -> Result<PaginatedResponse<User>, DbError> {
    let offset = (params.page - 1) * params.per_page;

    let users = sqlx::query_as::<_, User>(
        "SELECT * FROM users LIMIT $1 OFFSET $2"
    )
    .bind(params.per_page as i64)
    .bind(offset as i64)
    .fetch_all(&pool)
    .await?;

    let total = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM users")
        .fetch_one(&pool)
        .await?;

    Ok(PaginatedResponse::new(users, params, total as usize))
}
```

---

## CLI Commands

### Create Project

```bash
# With database
iron new my-app

# Without database
iron new my-app --no-db

# Custom options (future)
iron new my-app --template=api-only
```

### Development

```bash
# Start dev server
iron dev

# Custom port
iron dev --port 8080

# Disable hot reload
iron dev --no-reload
```

### Build

```bash
# Development build
cargo build

# Release build
cargo build --release

# Iron build command (Phase 6)
iron build
iron build --release
```

---

## Production Deployment (Phase 6 - Coming Soon)

### Current Manual Process

```bash
# Build for production
cargo build --release

# Run binary
./target/release/my-app

# With environment
DATABASE_URL=postgresql://... ./target/release/my-app
```

### Coming Soon

```bash
# Optimized build
iron build --release

# Docker deployment
iron deploy --docker

# Platform-specific
iron deploy --platform=fly
iron deploy --platform=railway
```

---

## Troubleshooting

### Hot Reload Not Working

```bash
# Check hot reload is enabled in iron.toml
[hot_reload]
enabled = true

# Check WebSocket port is not in use
lsof -i :3001

# Restart dev server
iron dev
```

### Database Connection Errors

```bash
# Verify DATABASE_URL is correct
echo $DATABASE_URL

# Test connection
psql $DATABASE_URL

# Check pool configuration
[database]
max_connections = 10  # Reduce if needed
```

### Build Errors

```bash
# Clean build
cargo clean
cargo build

# Update dependencies
cargo update

# Check Rust version
rustc --version  # Should be 1.70+
```

---

## Best Practices

### Project Organization

```
src/
├── routes/          # All routes
├── components/      # Reusable Leptos components
├── models/          # Database models
├── repositories/    # Database access layer
├── services/        # Business logic
└── utils/           # Helper functions
```

### Security

```rust
// Always validate user input
#[server]
pub async fn create_user(email: String) -> Result<User, ServerFnError> {
    validate_email(&email)?;  // Validate first!

    let ctx = server_context()?;
    ctx.require_auth()?;  // Authenticate

    // Then proceed...
}
```

### Performance

```rust
// Use connection pooling (automatic with Iron)
let pool = PgPool::connect_lazy(&db_url)?;

// Batch database queries
let users = sqlx::query_as::<_, User>(
    "SELECT * FROM users WHERE id = ANY($1)"
)
.bind(&ids)
.fetch_all(&pool)
.await?;

// Cache expensive computations
#[component]
fn ExpensiveComponent() -> impl IntoView {
    let data = create_memo(move |_| expensive_calculation());
    // ...
}
```

---

## Resources

**Documentation**:
- Architecture: `docs/HOT_RELOAD_ARCHITECTURE.md`
- Database Guide: `docs/DATABASE_QUICK_START.md`
- SSR Guide: `docs/QUICKREF_SSR.md`
- Full Status: `docs/PROJECT_STATUS.md`

**Examples**:
- `iron-core/examples/` - Runnable examples
- Test suites for patterns and best practices

**Community**:
- GitHub Issues: Report bugs and request features
- Discussions: Ask questions and share projects

---

## What's Next?

1. ✅ **You're Ready!** - Start building your app
2. 📚 **Read Docs** - Dive deeper into specific features
3. 🧪 **Write Tests** - Follow TDD practices
4. 🚀 **Deploy** - Phase 6 deployment guides coming soon

**Happy coding with Iron! 🦀**
