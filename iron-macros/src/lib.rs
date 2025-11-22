//! Iron Macros - Procedural macros for the Iron web framework
//!
//! Provides compile-time route generation from filesystem structure.

use proc_macro::TokenStream;
use std::path::PathBuf;
use syn::{parse_macro_input, LitStr};

mod route_gen;

use route_gen::{RouteInfo, discover_routes, generate_router_code};

/// Generates Axum routes from filesystem structure at compile time.
///
/// # Usage
///
/// ```rust,ignore
/// use iron_macros::generate_routes;
/// use axum::Router;
///
/// let app = generate_routes!("src/routes");
/// ```
///
/// # File Naming Conventions
///
/// - `index.rs` → `/`
/// - `about.rs` → `/about`
/// - `[id].rs` → `/:id` (dynamic parameter)
/// - `blog/[slug].rs` → `/blog/:slug`
///
/// # Handler Requirements
///
/// Each route file must export a handler function:
///
/// ```rust,ignore
/// use axum::{response::IntoResponse, http::StatusCode};
///
/// pub async fn handler() -> impl IntoResponse {
///     (StatusCode::OK, "Hello, world!")
/// }
/// ```
#[proc_macro]
pub fn generate_routes(input: TokenStream) -> TokenStream {
    let routes_path = if input.is_empty() {
        "src/routes".to_string()
    } else {
        let path_lit = parse_macro_input!(input as LitStr);
        path_lit.value()
    };

    // Get manifest directory (crate root)
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR")
        .expect("CARGO_MANIFEST_DIR not set");

    let full_path = PathBuf::from(&manifest_dir).join(&routes_path);

    // Discover routes from filesystem
    let routes = match discover_routes(&full_path, &full_path) {
        Ok(routes) => routes,
        Err(e) => {
            return syn::Error::new(
                proc_macro2::Span::call_site(),
                format!("Failed to discover routes: {}", e)
            )
            .to_compile_error()
            .into();
        }
    };

    // Validate routes for conflicts
    if let Err(e) = validate_routes(&routes) {
        return syn::Error::new(
            proc_macro2::Span::call_site(),
            format!("Route validation failed: {}", e)
        )
        .to_compile_error()
        .into();
    }

    // Generate router code
    let router_code = generate_router_code(&routes);

    router_code.into()
}

/// Validates discovered routes for conflicts and errors.
fn validate_routes(routes: &[RouteInfo]) -> Result<(), String> {
    use std::collections::HashMap;

    let mut path_methods: HashMap<String, Vec<&str>> = HashMap::new();

    for route in routes {
        let key = format!("{}:{}", route.path, route.method);

        if path_methods.contains_key(&key) {
            return Err(format!(
                "Route conflict: {} {} is defined multiple times",
                route.method, route.path
            ));
        }

        path_methods
            .entry(key)
            .or_insert_with(Vec::new)
            .push(&route.file_path);
    }

    Ok(())
}

/// Marks a handler function as a route (attribute macro for future use).
///
/// Currently passes through without modification.
/// Future enhancements will add route metadata extraction.
#[proc_macro_attribute]
pub fn route(_attr: TokenStream, item: TokenStream) -> TokenStream {
    // Pass through for now, will add route metadata later
    item
}
