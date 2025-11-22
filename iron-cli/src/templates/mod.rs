//! Project templates

pub struct ProjectTemplate {
    pub cargo_toml: String,
    pub iron_toml: String,
    pub main_rs: String,
    pub index_route: String,
    pub gitignore: String,
    pub env_example: Option<String>,
    pub db_route: Option<String>,
    pub app_component: Option<String>,
}

impl ProjectTemplate {
    pub fn new(project_name: &str, with_db: bool) -> Self {
        // SSR is enabled by default for fullstack experience
        let with_ssr = true;

        Self {
            cargo_toml: Self::cargo_toml_template(project_name, with_db, with_ssr),
            iron_toml: Self::iron_toml_template(with_db, with_ssr),
            main_rs: Self::main_rs_template(with_db, with_ssr),
            index_route: Self::index_route_template(),
            gitignore: Self::gitignore_template(),
            env_example: if with_db { Some(Self::env_example_template()) } else { None },
            db_route: if with_db { Some(Self::db_route_template()) } else { None },
            app_component: if with_ssr { Some(Self::app_component_template()) } else { None },
        }
    }

    fn cargo_toml_template(name: &str, with_db: bool, with_ssr: bool) -> String {
        let db_deps = if with_db {
            "\nsqlx = { version = \"0.7\", features = [\"postgres\", \"runtime-tokio\", \"macros\"] }\n\
dotenvy = \"0.15\""
        } else {
            ""
        };

        let ssr_deps = if with_ssr {
            "\nleptos = { version = \"0.6\", features = [\"ssr\"] }\n\
leptos_axum = \"0.6\"\n\
leptos_router = \"0.6\""
        } else {
            ""
        };

        format!(
            "[package]\n\
name = \"{}\"\n\
version = \"0.1.0\"\n\
edition = \"2021\"\n\
\n\
[dependencies]\n\
axum = \"0.7\"\n\
tokio = {{ version = \"1\", features = [\"full\"] }}\n\
tower = \"0.5\"\n\
tower-http = {{ version = \"0.5\", features = [\"fs\"] }}\n\
serde = {{ version = \"1\", features = [\"derive\"] }}\n\
serde_json = \"1\"\n\
anyhow = \"1\"\n\
thiserror = \"1\"{}{}\n",
            name,
            db_deps,
            ssr_deps
        )
    }

    fn iron_toml_template(with_db: bool, with_ssr: bool) -> String {
        let db_config = if with_db {
            r#"
[database]
# Database connection URL (can use ${DATABASE_URL} from .env)
url = "${DATABASE_URL}"
# Connection pool settings
min_connections = 2
max_connections = 10
# Connection timeout in seconds
connect_timeout = 5
# Environment: development, production, test
environment = "development"
"#
        } else {
            ""
        };

        let ssr_config = if with_ssr {
            r#"
[ssr]
# SSR mode: "ssr", "csr", "ssg"
mode = "ssr"
# Site root for static assets
site_root = "target/site"
# Reload port for development
reload_port = 3001
"#
        } else {
            ""
        };

        format!(
            r#"[server]
host = "127.0.0.1"
port = 3000
{db_config}{ssr_config}
[frontend]
ssr = true
hydrate = true
"#
        )
    }

    fn main_rs_template(with_db: bool, with_ssr: bool) -> String {
        match (with_db, with_ssr) {
            // Database + SSR
            (true, true) => "use anyhow::Result;\n\
use std::net::SocketAddr;\n\
use sqlx::postgres::PgPoolOptions;\n\
use leptos::*;\n\
\n\
mod app;\n\
mod routes;\n\
\n\
#[tokio::main]\n\
async fn main() -> Result<()> {\n\
    // Load environment variables\n\
    dotenvy::dotenv().ok();\n\
\n\
    // Database setup\n\
    println!(\"🔌 Connecting to database...\");\n\
    let database_url = std::env::var(\"DATABASE_URL\")\n\
        .expect(\"DATABASE_URL must be set in .env file\");\n\
    let pool = PgPoolOptions::new()\n\
        .max_connections(10)\n\
        .connect(&database_url)\n\
        .await?;\n\
    println!(\"✅ Database connected\");\n\
\n\
    // Build Leptos SSR router\n\
    let leptos_options = LeptosOptions {\n\
        output_name: \"app\".to_string(),\n\
        site_root: \"target/site\".to_string(),\n\
        site_pkg_dir: \"pkg\".to_string(),\n\
        env: leptos_config::Env::DEV,\n\
        site_addr: \"127.0.0.1:3000\".parse()?,\n\
        reload_port: 3001,\n\
    };\n\
\n\
    let app = leptos_axum::generate_route_list(app::App)\n\
        .into_iter()\n\
        .fold(axum::Router::new(), |router, route| {\n\
            router.leptos_routes(&leptos_options, route, || view! { <app::App/> })\n\
        })\n\
        .with_state(pool);\n\
\n\
    // Start server\n\
    let addr: SocketAddr = \"127.0.0.1:3000\".parse()?;\n\
    println!(\"🦀 Iron server listening on http://{}\", addr);\n\
    let listener = tokio::net::TcpListener::bind(addr).await?;\n\
    axum::serve(listener, app).await?;\n\
\n\
    Ok(())\n\
}\n",
            // SSR only (no database)
            (false, true) => "use anyhow::Result;\n\
use std::net::SocketAddr;\n\
use leptos::*;\n\
\n\
mod app;\n\
mod routes;\n\
\n\
#[tokio::main]\n\
async fn main() -> Result<()> {\n\
    // Leptos SSR configuration\n\
    let leptos_options = LeptosOptions {\n\
        output_name: \"app\".to_string(),\n\
        site_root: \"target/site\".to_string(),\n\
        site_pkg_dir: \"pkg\".to_string(),\n\
        env: leptos_config::Env::DEV,\n\
        site_addr: \"127.0.0.1:3000\".parse()?,\n\
        reload_port: 3001,\n\
    };\n\
\n\
    // Build Leptos SSR router\n\
    let app = leptos_axum::generate_route_list(app::App)\n\
        .into_iter()\n\
        .fold(axum::Router::new(), |router, route| {\n\
            router.leptos_routes(&leptos_options, route, || view! { <app::App/> })\n\
        });\n\
\n\
    // Start server\n\
    let addr: SocketAddr = \"127.0.0.1:3000\".parse()?;\n\
    println!(\"🦀 Iron server listening on http://{}\", addr);\n\
    let listener = tokio::net::TcpListener::bind(addr).await?;\n\
    axum::serve(listener, app).await?;\n\
\n\
    Ok(())\n\
}\n",
            // Database only (no SSR)
            (true, false) => "use anyhow::Result;\n\
use std::net::SocketAddr;\n\
use sqlx::postgres::PgPoolOptions;\n\
\n\
mod routes;\n\
\n\
#[tokio::main]\n\
async fn main() -> Result<()> {\n\
    // Load environment variables\n\
    dotenvy::dotenv().ok();\n\
\n\
    // Database setup\n\
    println!(\"🔌 Connecting to database...\");\n\
    let database_url = std::env::var(\"DATABASE_URL\")\n\
        .expect(\"DATABASE_URL must be set in .env file\");\n\
    let pool = PgPoolOptions::new()\n\
        .max_connections(10)\n\
        .connect(&database_url)\n\
        .await?;\n\
    println!(\"✅ Database connected\");\n\
\n\
    // Build router\n\
    let app = routes::router(pool);\n\
\n\
    // Start server\n\
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));\n\
    println!(\"🦀 Iron server listening on http://{}\", addr);\n\
    let listener = tokio::net::TcpListener::bind(addr).await?;\n\
    axum::serve(listener, app).await?;\n\
\n\
    Ok(())\n\
}\n",
            // Basic Axum (no database, no SSR)
            (false, false) => "use anyhow::Result;\n\
use std::net::SocketAddr;\n\
\n\
mod routes;\n\
\n\
#[tokio::main]\n\
async fn main() -> Result<()> {\n\
    // Build router\n\
    let app = routes::router();\n\
\n\
    // Start server\n\
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));\n\
    println!(\"🦀 Iron server listening on http://{}\", addr);\n\
    let listener = tokio::net::TcpListener::bind(addr).await?;\n\
    axum::serve(listener, app).await?;\n\
\n\
    Ok(())\n\
}\n",
        }
            .to_string()
    }

    fn index_route_template() -> String {
        "use axum::{response::Html, routing::get, Router};\n\
\n\
pub fn router() -> Router {\n\
    Router::new().route(\"/\", get(index))\n\
}\n\
\n\
async fn index() -> Html<&'static str> {\n\
    Html(r#\"<!DOCTYPE html>\n\
<html>\n\
<head>\n\
    <meta charset=\"utf-8\">\n\
    <title>Iron App</title>\n\
    <style>\n\
        body {\n\
            font-family: -apple-system, BlinkMacSystemFont, \"Segoe UI\", Roboto, sans-serif;\n\
            max-width: 800px;\n\
            margin: 0 auto;\n\
            padding: 2rem;\n\
            line-height: 1.6;\n\
        }\n\
        .hero {\n\
            text-align: center;\n\
            padding: 3rem 0;\n\
        }\n\
        .logo {\n\
            font-size: 4rem;\n\
            margin-bottom: 1rem;\n\
        }\n\
        h1 {\n\
            color: #333;\n\
            margin-bottom: 0.5rem;\n\
        }\n\
        p {\n\
            color: #666;\n\
            font-size: 1.1rem;\n\
        }\n\
        .links {\n\
            display: flex;\n\
            gap: 1rem;\n\
            justify-content: center;\n\
            margin-top: 2rem;\n\
        }\n\
        a {\n\
            padding: 0.75rem 1.5rem;\n\
            background: #333;\n\
            color: white;\n\
            text-decoration: none;\n\
            border-radius: 4px;\n\
            transition: background 0.2s;\n\
        }\n\
        a:hover {\n\
            background: #555;\n\
        }\n\
    </style>\n\
</head>\n\
<body>\n\
    <div class=\"hero\">\n\
        <div class=\"logo\">🦀</div>\n\
        <h1>Welcome to Iron</h1>\n\
        <p>Your fullstack Rust web application is ready!</p>\n\
        <div class=\"links\">\n\
            <a href=\"https://github.com/yourusername/iron\">Documentation</a>\n\
            <a href=\"/api\">API Routes</a>\n\
        </div>\n\
    </div>\n\
</body>\n\
</html>\"#)\n\
}\n"
            .to_string()
    }

    fn gitignore_template() -> String {
        let content = [
            "# Rust",
            "/target/",
            "**/*.rs.bk",
            "*.pdb",
            "",
            "# Iron",
            "/iron.toml.local",
            "",
            "# IDE",
            ".vscode/",
            ".idea/",
            "*.swp",
            "*.swo",
            "*~",
            "",
            "# OS",
            ".DS_Store",
            "Thumbs.db",
            "",
            "# Environment",
            ".env",
            ".env.local",
        ];
        content.join("\n") + "\n"
    }

    fn env_example_template() -> String {
        "# Database Configuration\n\
# PostgreSQL connection URL format:\n\
# postgresql://username:password@localhost:5432/database_name\n\
DATABASE_URL=postgresql://postgres:postgres@localhost:5432/iron_dev\n\
\n\
# Server Configuration\n\
PORT=3000\n\
HOST=127.0.0.1\n\
\n\
# Environment\n\
RUST_LOG=info\n"
            .to_string()
    }

    fn db_route_template() -> String {
        "use axum::{\n\
    extract::State,\n\
    response::Json,\n\
    routing::get,\n\
    Router,\n\
};\n\
use serde::{Deserialize, Serialize};\n\
use sqlx::PgPool;\n\
\n\
#[derive(Debug, Serialize, Deserialize)]\n\
struct HealthCheck {\n\
    status: String,\n\
    database: String,\n\
}\n\
\n\
pub fn router(pool: PgPool) -> Router {\n\
    Router::new()\n\
        .route(\"/\", get(index))\n\
        .route(\"/health\", get(health_check))\n\
        .with_state(pool)\n\
}\n\
\n\
async fn index() -> &'static str {\n\
    \"Welcome to Iron! Visit /health to check database connection.\"\n\
}\n\
\n\
async fn health_check(State(pool): State<PgPool>) -> Json<HealthCheck> {\n\
    // Test database connection\n\
    let db_status = match sqlx::query(\"SELECT 1\")\n\
        .fetch_one(&pool)\n\
        .await\n\
    {\n\
        Ok(_) => \"connected\".to_string(),\n\
        Err(e) => format!(\"error: {}\", e),\n\
    };\n\
\n\
    Json(HealthCheck {\n\
        status: \"ok\".to_string(),\n\
        database: db_status,\n\
    })\n\
}\n"
            .to_string()
    }

    fn app_component_template() -> String {
        "use leptos::*;\n\
use leptos_router::*;\n\
\n\
#[component]\n\
pub fn App() -> impl IntoView {\n\
    view! {\n\
        <Router>\n\
            <main class=\"min-h-screen bg-gray-50\">\n\
                <nav class=\"bg-white shadow-sm\">\n\
                    <div class=\"max-w-7xl mx-auto px-4 sm:px-6 lg:px-8\">\n\
                        <div class=\"flex justify-between h-16\">\n\
                            <div class=\"flex\">\n\
                                <div class=\"flex-shrink-0 flex items-center\">\n\
                                    <h1 class=\"text-xl font-bold text-gray-900\">\"🦀 Iron\"</h1>\n\
                                </div>\n\
                                <div class=\"hidden sm:ml-6 sm:flex sm:space-x-8\">\n\
                                    <A href=\"/\" class=\"border-b-2 border-transparent hover:border-gray-300 inline-flex items-center px-1 pt-1 text-sm font-medium text-gray-900\">\n\
                                        \"Home\"\n\
                                    </A>\n\
                                    <A href=\"/about\" class=\"border-b-2 border-transparent hover:border-gray-300 inline-flex items-center px-1 pt-1 text-sm font-medium text-gray-500\">\n\
                                        \"About\"\n\
                                    </A>\n\
                                </div>\n\
                            </div>\n\
                        </div>\n\
                    </div>\n\
                </nav>\n\
\n\
                <Routes>\n\
                    <Route path=\"/\" view=Home/>\n\
                    <Route path=\"/about\" view=About/>\n\
                </Routes>\n\
            </main>\n\
        </Router>\n\
    }\n\
}\n\
\n\
#[component]\n\
fn Home() -> impl IntoView {\n\
    let (count, set_count) = create_signal(0);\n\
\n\
    view! {\n\
        <div class=\"max-w-7xl mx-auto py-6 sm:px-6 lg:px-8\">\n\
            <div class=\"px-4 py-6 sm:px-0\">\n\
                <div class=\"bg-white shadow sm:rounded-lg\">\n\
                    <div class=\"px-4 py-5 sm:p-6\">\n\
                        <h2 class=\"text-3xl font-bold text-gray-900 mb-4\">\"Welcome to Iron\"</h2>\n\
                        <p class=\"text-lg text-gray-600 mb-6\">\n\
                            \"Your fullstack Rust web application is ready!\"\n\
                        </p>\n\
\n\
                        <div class=\"mt-8\">\n\
                            <button\n\
                                on:click=move |_| set_count.update(|n| *n + 1)\n\
                                class=\"inline-flex items-center px-4 py-2 border border-transparent text-sm font-medium rounded-md shadow-sm text-white bg-indigo-600 hover:bg-indigo-700 focus:outline-none focus:ring-2 focus:ring-offset-2 focus:ring-indigo-500\"\n\
                            >\n\
                                \"Count: \" {count}\n\
                            </button>\n\
                        </div>\n\
                    </div>\n\
                </div>\n\
            </div>\n\
        </div>\n\
    }\n\
}\n\
\n\
#[component]\n\
fn About() -> impl IntoView {\n\
    view! {\n\
        <div class=\"max-w-7xl mx-auto py-6 sm:px-6 lg:px-8\">\n\
            <div class=\"px-4 py-6 sm:px-0\">\n\
                <div class=\"bg-white shadow sm:rounded-lg\">\n\
                    <div class=\"px-4 py-5 sm:p-6\">\n\
                        <h2 class=\"text-3xl font-bold text-gray-900 mb-4\">\"About Iron\"</h2>\n\
                        <p class=\"text-lg text-gray-600\">\n\
                            \"Iron combines the developer experience of modern JavaScript frameworks \"\n\
                            \"with the performance and type safety of Rust.\"\n\
                        </p>\n\
\n\
                        <div class=\"mt-6\">\n\
                            <h3 class=\"text-xl font-semibold text-gray-900 mb-2\">\"Features:\"</h3>\n\
                            <ul class=\"list-disc list-inside text-gray-600 space-y-2\">\n\
                                <li>\"File-based routing\"</li>\n\
                                <li>\"Server-side rendering with Leptos\"</li>\n\
                                <li>\"Type-safe database queries with SQLx\"</li>\n\
                                <li>\"Built-in development server\"</li>\n\
                            </ul>\n\
                        </div>\n\
                    </div>\n\
                </div>\n\
            </div>\n\
        </div>\n\
    }\n\
}\n"
            .to_string()
    }
}
