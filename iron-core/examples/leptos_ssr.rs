//! Leptos SSR Example
//!
//! Demonstrates Iron SSR capabilities:
//! - Basic SSR with Leptos components
//! - Server functions
//! - Database integration
//! - Routing with leptos_router

use iron_core::db::{create_pool, DbConfig};
use iron_core::ssr::{create_ssr_router, SsrConfig, SsrState};
use leptos::*;
use leptos_router::*;
#[allow(unused_imports)]
use sqlx::PgPool;

// ============================================================================
// Components
// ============================================================================

/// Root application component
#[component]
fn App() -> impl IntoView {
    view! {
        <Router>
            <nav class="navbar">
                <h1>"Iron Framework"</h1>
                <div class="nav-links">
                    <A href="/">"Home"</A>
                    <A href="/about">"About"</A>
                    <A href="/users">"Users"</A>
                </div>
            </nav>

            <main class="container">
                <Routes>
                    <Route path="/" view=Home/>
                    <Route path="/about" view=About/>
                    <Route path="/users" view=Users/>
                    <Route path="/*any" view=NotFound/>
                </Routes>
            </main>

            <footer class="footer">
                <p>"Built with Iron & Leptos"</p>
            </footer>
        </Router>
    }
}

/// Home page component
#[component]
fn Home() -> impl IntoView {
    let (count, set_count) = create_signal(0);

    view! {
        <div class="page">
            <h1>"Welcome to Iron"</h1>
            <p>"A fullstack Rust web framework with Next.js-like DX"</p>

            <div class="card">
                <h2>"Interactive Counter"</h2>
                <p>"Current count: " {count}</p>
                <button on:click=move |_| set_count.update(|n| *n += 1)>
                    "Increment"
                </button>
                <button on:click=move |_| set_count.update(|n| *n -= 1)>
                    "Decrement"
                </button>
            </div>

            <div class="features">
                <FeatureCard
                    title="Server-Side Rendering"
                    description="Fast initial page loads with SSR + hydration"
                />
                <FeatureCard
                    title="Type-Safe APIs"
                    description="End-to-end type safety with Rust"
                />
                <FeatureCard
                    title="File-Based Routing"
                    description="Next.js-style routing with proc macros"
                />
            </div>
        </div>
    }
}

/// Feature card component
#[component]
fn FeatureCard(title: &'static str, description: &'static str) -> impl IntoView {
    view! {
        <div class="feature-card">
            <h3>{title}</h3>
            <p>{description}</p>
        </div>
    }
}

/// About page component
#[component]
fn About() -> impl IntoView {
    view! {
        <div class="page">
            <h1>"About Iron"</h1>
            <p>"Iron is a fullstack Rust web framework that combines:"</p>
            <ul>
                <li>"Axum for the server"</li>
                <li>"Leptos for reactive UI"</li>
                <li>"SQLx for database access"</li>
                <li>"File-based routing"</li>
            </ul>
            <p>"Get the best of both Rust and modern web development."</p>
        </div>
    }
}

/// Users page with server function
#[component]
fn Users() -> impl IntoView {
    // Server function to fetch users
    let users = create_resource(
        || (),
        |_| async move {
            // In production, call server function
            // For demo, return mock data
            vec![
                User {
                    id: 1,
                    name: "Alice".to_string(),
                    email: "alice@example.com".to_string(),
                },
                User {
                    id: 2,
                    name: "Bob".to_string(),
                    email: "bob@example.com".to_string(),
                },
                User {
                    id: 3,
                    name: "Charlie".to_string(),
                    email: "charlie@example.com".to_string(),
                },
            ]
        },
    );

    view! {
        <div class="page">
            <h1>"Users"</h1>
            <Suspense fallback=move || view! { <p>"Loading users..."</p> }>
                {move || {
                    users
                        .get()
                        .map(|users| {
                            view! {
                                <div class="users-list">
                                    {users
                                        .into_iter()
                                        .map(|user| {
                                            view! { <UserCard user=user/> }
                                        })
                                        .collect_view()}
                                </div>
                            }
                        })
                }}

            </Suspense>
        </div>
    }
}

/// User card component
#[component]
fn UserCard(user: User) -> impl IntoView {
    view! {
        <div class="user-card">
            <h3>{user.name}</h3>
            <p>{user.email}</p>
        </div>
    }
}

/// 404 page
#[component]
fn NotFound() -> impl IntoView {
    view! {
        <div class="page">
            <h1>"404"</h1>
            <p>"Page not found"</p>
            <A href="/">"Go home"</A>
        </div>
    }
}

// ============================================================================
// Data Models
// ============================================================================

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct User {
    id: i32,
    name: String,
    email: String,
}

// ============================================================================
// Server Functions (for database integration)
// ============================================================================

/// Server function to fetch users from database
///
/// Example of Iron + Leptos + SQLx integration
/// Note: Commented out to avoid complex server function setup in example
/*
#[server(GetUsers, "/api")]
async fn get_users() -> Result<Vec<User>, ServerFnError> {
    use leptos_axum::extract;

    // Extract database pool from server state
    // In production, this would be injected via context
    let pool = extract::<PgPool>().await.map_err(|e| {
        ServerFnError::ServerError(format!("Database not available: {}", e))
    })?;

    // Query users from database
    let rows = sqlx::query("SELECT id, name, email FROM users ORDER BY id LIMIT 100")
        .fetch_all(&pool)
        .await
        .map_err(|e| ServerFnError::ServerError(format!("Database query failed: {}", e)))?;

    let users = rows
        .into_iter()
        .map(|row| User {
            id: row.try_get("id").unwrap(),
            name: row.try_get("name").unwrap(),
            email: row.try_get("email").unwrap(),
        })
        .collect();

    Ok(users)
}
*/

/// Server function to create a new user
/// Note: Commented out to avoid complex server function setup in example
/*
#[server(CreateUser, "/api")]
async fn create_user(name: String, email: String) -> Result<User, ServerFnError> {
    use leptos_axum::extract;

    let pool = extract::<PgPool>().await.map_err(|e| {
        ServerFnError::ServerError(format!("Database not available: {}", e))
    })?;

    let row = sqlx::query("INSERT INTO users (name, email) VALUES ($1, $2) RETURNING id, name, email")
        .bind(&name)
        .bind(&email)
        .fetch_one(&pool)
        .await
        .map_err(|e| ServerFnError::ServerError(format!("Failed to create user: {}", e)))?;

    let user = User {
        id: row.try_get("id").unwrap(),
        name: row.try_get("name").unwrap(),
        email: row.try_get("email").unwrap(),
    };

    Ok(user)
}
*/

// ============================================================================
// Server Setup
// ============================================================================

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🦀 Iron Leptos SSR Example");

    // Load environment variables
    dotenvy::dotenv().ok();

    // Configure SSR
    let ssr_config = SsrConfig::development();

    // Optional: Setup database
    let db_pool = if let Ok(db_url) = std::env::var("DATABASE_URL") {
        println!("📦 Connecting to database...");
        let config = DbConfig {
            url: db_url,
            max_connections: 5,
            min_connections: 1,
            connect_timeout: 30,
            idle_timeout: 600,
            max_lifetime: 1800,
            log_statements: false,
        };
        Some(create_pool(&config).await?)
    } else {
        println!("⚠️  No DATABASE_URL found, running without database");
        None
    };

    // Create SSR state
    let state = if let Some(pool) = db_pool {
        SsrState::with_db(ssr_config, pool)
    } else {
        SsrState::new(ssr_config)
    };

    // Create SSR router
    let app = create_ssr_router(state, App);

    // Start server
    let addr = "127.0.0.1:3000";
    println!("🚀 Server running on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

// ============================================================================
// CSS Styles (would normally be in separate file)
// ============================================================================

/// Example inline styles for demo
/// In production, use external CSS or styling library
#[allow(dead_code)]
const STYLES: &str = r#"
* {
    margin: 0;
    padding: 0;
    box-sizing: border-box;
}

body {
    font-family: system-ui, -apple-system, sans-serif;
    line-height: 1.6;
    color: #333;
}

.navbar {
    background: #2c3e50;
    color: white;
    padding: 1rem 2rem;
    display: flex;
    justify-content: space-between;
    align-items: center;
}

.nav-links {
    display: flex;
    gap: 1rem;
}

.nav-links a {
    color: white;
    text-decoration: none;
    padding: 0.5rem 1rem;
    border-radius: 4px;
}

.nav-links a:hover {
    background: rgba(255, 255, 255, 0.1);
}

.container {
    max-width: 1200px;
    margin: 0 auto;
    padding: 2rem;
    min-height: calc(100vh - 200px);
}

.page {
    animation: fadeIn 0.3s ease-in;
}

@keyframes fadeIn {
    from { opacity: 0; }
    to { opacity: 1; }
}

.card {
    background: white;
    border: 1px solid #ddd;
    border-radius: 8px;
    padding: 1.5rem;
    margin: 1rem 0;
}

.card button {
    background: #3498db;
    color: white;
    border: none;
    padding: 0.5rem 1rem;
    margin: 0.5rem;
    border-radius: 4px;
    cursor: pointer;
}

.card button:hover {
    background: #2980b9;
}

.features {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(250px, 1fr));
    gap: 1rem;
    margin: 2rem 0;
}

.feature-card {
    background: #f8f9fa;
    padding: 1.5rem;
    border-radius: 8px;
    border-left: 4px solid #3498db;
}

.users-list {
    display: grid;
    gap: 1rem;
}

.user-card {
    background: white;
    border: 1px solid #ddd;
    padding: 1rem;
    border-radius: 4px;
}

.footer {
    background: #2c3e50;
    color: white;
    text-align: center;
    padding: 2rem;
    margin-top: 4rem;
}
"#;
