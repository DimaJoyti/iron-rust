//! Example showing basic usage of the generate_routes! macro
//!
//! Run with: cargo run --example basic_usage

// Define a routes module
mod routes {
    pub mod index {
        use axum::{response::IntoResponse, http::StatusCode};

        pub async fn handler() -> impl IntoResponse {
            (StatusCode::OK, "Home page")
        }
    }

    pub mod about {
        use axum::{response::IntoResponse, http::StatusCode};

        pub async fn handler() -> impl IntoResponse {
            (StatusCode::OK, "About page")
        }
    }

    pub mod users {
        pub mod id {
            use axum::{response::IntoResponse, http::StatusCode, extract::Path};

            pub async fn handler(Path(id): Path<String>) -> impl IntoResponse {
                (StatusCode::OK, format!("User: {}", id))
            }
        }
    }

    pub mod blog {
        pub mod slug {
            use axum::{response::IntoResponse, http::StatusCode, extract::Path};

            pub async fn handler(Path(slug): Path<String>) -> impl IntoResponse {
                (StatusCode::OK, format!("Blog post: {}", slug))
            }
        }
    }
}

#[tokio::main]
async fn main() {
    // This macro would normally scan src/routes/ directory
    // For this example, we manually construct the router

    use axum::{Router, routing::get};

    let _app: Router = Router::new()
        .route("/", get(routes::index::handler))
        .route("/about", get(routes::about::handler))
        .route("/users/:id", get(routes::users::id::handler))
        .route("/blog/:slug", get(routes::blog::slug::handler));

    println!("✓ Router created with 4 routes:");
    println!("  GET /");
    println!("  GET /about");
    println!("  GET /users/:id");
    println!("  GET /blog/:slug");
    println!("\nThe generate_routes! macro would generate this automatically");
    println!("from your file structure:");
    println!("  src/routes/index.rs        → GET /");
    println!("  src/routes/about.rs        → GET /about");
    println!("  src/routes/users/[id].rs   → GET /users/:id");
    println!("  src/routes/blog/[slug].rs  → GET /blog/:slug");
}
