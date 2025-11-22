//! Server Functions Integration Example
//!
//! Full example showing server functions with Leptos components,
//! hydration, and database integration.

#![allow(private_interfaces, dead_code)]

use axum::{routing::get, Router};
use iron_core::{
    db::{create_pool, DbConfig},
    server_fn::{prelude::*, AppState, ServerFnError},
    ssr::hydration::{HydrationBuilder, HydrationMetadata},
};
use leptos::*;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use std::sync::Arc;
use tower_http::services::ServeDir;

// Models
#[derive(Debug, Clone, Serialize, Deserialize, FromRow, PartialEq)]
struct User {
    id: i64,
    email: String,
    name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
struct Post {
    id: i64,
    user_id: i64,
    title: String,
    content: String,
    published: bool,
}

// Server Functions
pub async fn get_users() -> Result<Vec<User>, ServerFnError> {
    let pool = db_pool!()?;

    sqlx::query_as::<_, User>("SELECT id, email, name FROM users LIMIT 10")
        .fetch_all(&pool)
        .await
        .map_err(|e| ServerFnError::database(&e.to_string()))
}

pub async fn get_user(id: i64) -> Result<User, ServerFnError> {
    let pool = db_pool!()?;

    sqlx::query_as::<_, User>("SELECT id, email, name FROM users WHERE id = $1")
        .bind(id)
        .fetch_one(&pool)
        .await
        .map_err(|e| ServerFnError::database(&e.to_string()))
}

pub async fn create_post(title: String, content: String) -> Result<Post, ServerFnError> {
    let session = require_auth!()?;

    validate!(!title.is_empty(), "Title cannot be empty");
    validate!(title.len() <= 200, "Title too long");
    validate!(!content.is_empty(), "Content cannot be empty");

    let pool = db_pool!()?;

    sqlx::query_as::<_, Post>(
        r#"
        INSERT INTO posts (user_id, title, content, published)
        VALUES ($1, $2, $3, false)
        RETURNING id, user_id, title, content, published
        "#
    )
    .bind(session.user_id)
    .bind(&title)
    .bind(&content)
    .fetch_one(&pool)
    .await
    .map_err(|e| ServerFnError::database(&e.to_string()))
}

// Leptos Components
#[component]
fn UserList() -> impl IntoView {
    let users = create_resource(
        || (),
        |_| async move { get_users().await.unwrap_or_default() },
    );

    view! {
        <div class="user-list">
            <h2>"Users"</h2>
            <Suspense fallback=|| view! { <p>"Loading users..."</p> }>
                {move || {
                    users.get().map(|users| {
                        view! {
                            <ul>
                                {users
                                    .into_iter()
                                    .map(|user| {
                                        view! {
                                            <li key={user.id}>
                                                {user.name} " (" {user.email} ")"
                                            </li>
                                        }
                                    })
                                    .collect::<Vec<_>>()}
                            </ul>
                        }
                    })
                }}
            </Suspense>
        </div>
    }
}

#[component]
fn UserProfile(id: i64) -> impl IntoView {
    let user = create_resource(
        move || id,
        |id| async move { get_user(id).await },
    );

    view! {
        <div class="user-profile">
            <Suspense fallback=|| view! { <p>"Loading profile..."</p> }>
                {move || {
                    user.get()
                        .map(|result| match result {
                            Ok(user) => {
                                view! {
                                    <div>
                                        <h2>{user.name}</h2>
                                        <p>"Email: " {user.email}</p>
                                    </div>
                                }
                                    .into_view()
                            }
                            Err(e) => {
                                view! { <p class="error">"Error: " {e.to_string()}</p> }.into_view()
                            }
                        })
                }}
            </Suspense>
        </div>
    }
}

#[component]
fn CreatePostForm() -> impl IntoView {
    let (title, set_title) = create_signal(String::new());
    let (content, set_content) = create_signal(String::new());
    let (error, set_error) = create_signal(None::<String>);
    let (success, set_success) = create_signal(false);

    let submit_post = create_action(|input: &(String, String)| {
        let (title, content) = input.clone();
        async move { create_post(title, content).await }
    });

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        set_error.set(None);
        set_success.set(false);

        submit_post.dispatch((title.get(), content.get()));
    };

    create_effect(move |_| {
        if let Some(result) = submit_post.value().get() {
            match result {
                Ok(_) => {
                    set_success.set(true);
                    set_title.set(String::new());
                    set_content.set(String::new());
                }
                Err(e) => {
                    set_error.set(Some(e.message));
                }
            }
        }
    });

    view! {
        <div class="create-post-form">
            <h2>"Create New Post"</h2>
            <form on:submit=on_submit>
                <div>
                    <label>"Title:"</label>
                    <input
                        type="text"
                        prop:value=move || title.get()
                        on:input=move |ev| set_title.set(event_target_value(&ev))
                    />
                </div>
                <div>
                    <label>"Content:"</label>
                    <textarea
                        prop:value=move || content.get()
                        on:input=move |ev| set_content.set(event_target_value(&ev))
                    />
                </div>
                <button type="submit" disabled=move || submit_post.pending().get()>
                    {move || if submit_post.pending().get() { "Creating..." } else { "Create Post" }}
                </button>
                {move || {
                    error
                        .get()
                        .map(|e| view! { <p class="error">{e}</p> })
                }}
                {move || {
                    if success.get() {
                        Some(view! { <p class="success">"Post created successfully!"</p> })
                    } else {
                        None
                    }
                }}
            </form>
        </div>
    }
}

#[component]
fn App() -> impl IntoView {
    view! {
        <div class="app">
            <h1>"Iron Framework Server Functions Demo"</h1>
            <UserList/>
            <CreatePostForm/>
            <UserProfile id=1/>
        </div>
    }
}

// Server setup with hydration
async fn render_app() -> String {
    // Create hydration data
    let hydration = HydrationBuilder::new()
        .with_metadata(HydrationMetadata {
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs() as i64,
            version: "1.0.0".to_string(),
            partial: false,
        })
        .add_state("app_name", &"Iron Framework Demo")
        .unwrap()
        .build();

    let hydration_script = hydration.to_inline_script().unwrap();

    // Render app
    let app_html = leptos::ssr::render_to_string(|| view! { <App/> }).to_string();

    format!(
        r#"
<!DOCTYPE html>
<html>
<head>
    <meta charset="utf-8"/>
    <title>Iron Framework - Server Functions Demo</title>
    <style>
        body {{
            font-family: system-ui, -apple-system, sans-serif;
            max-width: 1200px;
            margin: 0 auto;
            padding: 2rem;
        }}
        .error {{ color: #dc2626; }}
        .success {{ color: #16a34a; }}
        form {{ display: flex; flex-direction: column; gap: 1rem; max-width: 500px; }}
        input, textarea {{ padding: 0.5rem; border: 1px solid #d1d5db; border-radius: 0.375rem; }}
        button {{ padding: 0.5rem 1rem; background: #2563eb; color: white; border: none; border-radius: 0.375rem; cursor: pointer; }}
        button:disabled {{ opacity: 0.5; cursor: not-allowed; }}
    </style>
</head>
<body>
    {app_html}
    {hydration_script}
    <script type="module">
        console.log('Hydration data:', window.__IRON_HYDRATION__);
    </script>
</body>
</html>
"#
    )
}

async fn app_handler() -> axum::response::Html<String> {
    axum::response::Html(render_app().await)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("Server Functions Integration Example");
    println!("=====================================");

    // Load environment
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgresql://localhost/iron_dev".to_string());

    // Create database pool
    let config = DbConfig {
        url: database_url,
        ..Default::default()
    };
    let pool = create_pool(&config).await?;

    // Create server context with pool
    let context = ServerContext::new(pool.clone());
    let app_state = AppState::with_context(context);

    // Build router
    let app = Router::new()
        .route("/", get(app_handler))
        .nest_service("/assets", ServeDir::new("assets"))
        .with_state(app_state);

    // Provide server context to Leptos
    provide_context(Arc::new(ServerContext::new(pool)));

    println!("Starting server on http://localhost:3000");
    println!("Visit http://localhost:3000 to see the demo");

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app).await?;

    Ok(())
}
