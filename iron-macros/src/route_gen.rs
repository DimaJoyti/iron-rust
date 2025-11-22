//! Route discovery and code generation logic.

use proc_macro2::TokenStream;
use quote::quote;
use std::fs;
use std::path::Path;

/// Information about a discovered route.
#[derive(Debug, Clone)]
pub struct RouteInfo {
    /// HTTP path (e.g., "/", "/about", "/:id")
    pub path: String,
    /// HTTP method (GET, POST, etc.)
    pub method: String,
    /// Module path (e.g., "routes::index", "routes::blog::slug")
    pub module_path: String,
    /// Original file path for error reporting
    pub file_path: String,
}

/// Discovers all route files recursively from the given directory.
///
/// # Arguments
///
/// * `dir` - Directory to scan for route files
/// * `root` - Root routes directory (for calculating relative paths)
///
/// # Returns
///
/// Vector of discovered routes or error string.
pub fn discover_routes(dir: &Path, root: &Path) -> Result<Vec<RouteInfo>, String> {
    let mut routes = Vec::new();

    if !dir.exists() {
        return Err(format!("Routes directory not found: {}", dir.display()));
    }

    if !dir.is_dir() {
        return Err(format!("Not a directory: {}", dir.display()));
    }

    discover_routes_recursive(dir, root, &mut routes)?;

    // Sort routes by path for deterministic output
    routes.sort_by(|a, b| a.path.cmp(&b.path));

    Ok(routes)
}

/// Recursively discovers routes in directory tree.
fn discover_routes_recursive(
    dir: &Path,
    root: &Path,
    routes: &mut Vec<RouteInfo>,
) -> Result<(), String> {
    let entries = fs::read_dir(dir)
        .map_err(|e| format!("Failed to read directory {}: {}", dir.display(), e))?;

    for entry in entries {
        let entry = entry
            .map_err(|e| format!("Failed to read directory entry: {}", e))?;
        let path = entry.path();

        if path.is_dir() {
            // Recursively process subdirectories
            discover_routes_recursive(&path, root, routes)?;
        } else if path.extension().and_then(|s| s.to_str()) == Some("rs") {
            // Process .rs files
            if let Some(route_info) = parse_route_file(&path, root)? {
                routes.push(route_info);
            }
        }
    }

    Ok(())
}

/// Parses a route file and extracts route information.
///
/// Returns `None` for non-route files (e.g., mod.rs).
fn parse_route_file(file: &Path, root: &Path) -> Result<Option<RouteInfo>, String> {
    let file_name = file.file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| format!("Invalid file name: {}", file.display()))?;

    // Skip mod.rs files
    if file_name == "mod" {
        return Ok(None);
    }

    // Calculate relative path from root
    let rel_path = file.strip_prefix(root)
        .map_err(|_| format!("File is not under root: {}", file.display()))?;

    // Build HTTP path and module path
    let (http_path, module_path) = build_paths(rel_path, root)?;

    // Determine HTTP method from file content or default to GET
    let method = determine_http_method(file)?;

    Ok(Some(RouteInfo {
        path: http_path,
        method,
        module_path,
        file_path: file.display().to_string(),
    }))
}

/// Builds HTTP path and module path from file path.
///
/// # Path Transformations
///
/// - `index.rs` → `/`
/// - `about.rs` → `/about`
/// - `[id].rs` → `/:id`
/// - `blog/post.rs` → `/blog/post`
/// - `blog/[slug].rs` → `/blog/:slug`
fn build_paths(rel_path: &Path, _root: &Path) -> Result<(String, String), String> {
    let mut http_parts = Vec::new();
    let mut module_parts = vec!["routes".to_string()];

    let components: Vec<_> = rel_path.components().collect();

    for (i, component) in components.iter().enumerate() {
        let component_str = component.as_os_str().to_str()
            .ok_or_else(|| format!("Invalid path component: {:?}", component))?;

        let is_last = i == components.len() - 1;

        if is_last {
            // Handle file name
            let file_stem = component_str.strip_suffix(".rs")
                .ok_or_else(|| format!("Expected .rs file: {}", component_str))?;

            if file_stem == "index" {
                // index.rs maps to parent path or root
                if http_parts.is_empty() {
                    http_parts.push("".to_string());
                }
            } else {
                // Convert [param] to :param
                let http_segment = convert_dynamic_segment(file_stem);
                http_parts.push(http_segment.clone());

                // Module path uses sanitized name
                let module_segment = sanitize_module_name(file_stem);
                module_parts.push(module_segment);
            }
        } else {
            // Handle directory name
            let http_segment = convert_dynamic_segment(component_str);
            http_parts.push(http_segment.clone());

            let module_segment = sanitize_module_name(component_str);
            module_parts.push(module_segment);
        }
    }

    let http_path = if http_parts.is_empty() || http_parts == vec![""] {
        "/".to_string()
    } else {
        format!("/{}", http_parts.join("/"))
    };

    let module_path = module_parts.join("::");

    Ok((http_path, module_path))
}

/// Converts `[param]` syntax to `:param` for Axum routes.
fn convert_dynamic_segment(segment: &str) -> String {
    if segment.starts_with('[') && segment.ends_with(']') {
        let param_name = &segment[1..segment.len() - 1];
        format!(":{}", param_name)
    } else {
        segment.to_string()
    }
}

/// Sanitizes file/directory names for valid Rust module names.
///
/// Converts `[param]` to `param` and handles invalid characters.
fn sanitize_module_name(name: &str) -> String {
    if name.starts_with('[') && name.ends_with(']') {
        // Remove brackets for dynamic segments
        name[1..name.len() - 1].to_string()
    } else {
        // Replace hyphens with underscores
        name.replace('-', "_")
    }
}

/// Determines HTTP method from file content.
///
/// Looks for method annotations or defaults to GET.
fn determine_http_method(file: &Path) -> Result<String, String> {
    let content = fs::read_to_string(file)
        .map_err(|e| format!("Failed to read file {}: {}", file.display(), e))?;

    // Look for method annotations like #[method(POST)]
    // For now, default to GET
    // TODO: Parse file for method annotations

    // Check for common patterns in handler signature
    if content.contains("pub async fn post") || content.contains("async fn post") {
        Ok("POST".to_string())
    } else if content.contains("pub async fn put") || content.contains("async fn put") {
        Ok("PUT".to_string())
    } else if content.contains("pub async fn delete") || content.contains("async fn delete") {
        Ok("DELETE".to_string())
    } else if content.contains("pub async fn patch") || content.contains("async fn patch") {
        Ok("PATCH".to_string())
    } else {
        Ok("GET".to_string())
    }
}

/// Generates Axum router code from discovered routes.
pub fn generate_router_code(routes: &[RouteInfo]) -> TokenStream {
    if routes.is_empty() {
        return quote! {
            {
                use axum::Router;
                Router::new()
            }
        };
    }

    let route_registrations = routes.iter().map(|route| {
        let path = &route.path;
        let module_path = syn::parse_str::<syn::Path>(&route.module_path)
            .expect("Invalid module path");

        let method_fn = match route.method.as_str() {
            "GET" => quote! { get },
            "POST" => quote! { post },
            "PUT" => quote! { put },
            "DELETE" => quote! { delete },
            "PATCH" => quote! { patch },
            _ => quote! { get },
        };

        quote! {
            .route(#path, axum::routing::#method_fn(#module_path::handler))
        }
    });

    quote! {
        {
            use axum::Router;
            Router::new()
                #(#route_registrations)*
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_convert_dynamic_segment() {
        assert_eq!(convert_dynamic_segment("index"), "index");
        assert_eq!(convert_dynamic_segment("[id]"), ":id");
        assert_eq!(convert_dynamic_segment("[slug]"), ":slug");
    }

    #[test]
    fn test_sanitize_module_name() {
        assert_eq!(sanitize_module_name("index"), "index");
        assert_eq!(sanitize_module_name("[id]"), "id");
        assert_eq!(sanitize_module_name("user-profile"), "user_profile");
    }

    #[test]
    fn test_build_paths_index() {
        let root = Path::new("routes");
        let rel = Path::new("index.rs");

        let (http, module) = build_paths(rel, root).unwrap();
        assert_eq!(http, "/");
        assert_eq!(module, "routes");
    }

    #[test]
    fn test_build_paths_simple() {
        let root = Path::new("routes");
        let rel = Path::new("about.rs");

        let (http, module) = build_paths(rel, root).unwrap();
        assert_eq!(http, "/about");
        assert_eq!(module, "routes::about");
    }

    #[test]
    fn test_build_paths_dynamic() {
        let root = Path::new("routes");
        let rel = Path::new("[id].rs");

        let (http, module) = build_paths(rel, root).unwrap();
        assert_eq!(http, "/:id");
        assert_eq!(module, "routes::id");
    }

    #[test]
    fn test_build_paths_nested() {
        let root = Path::new("routes");
        let rel = Path::new("blog/[slug].rs");

        let (http, module) = build_paths(rel, root).unwrap();
        assert_eq!(http, "/blog/:slug");
        assert_eq!(module, "routes::blog::slug");
    }
}
