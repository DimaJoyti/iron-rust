//! Unit tests for route path parsing and discovery

use std::path::PathBuf;

/// Mock route parser for testing (since route_parser is private)
fn parse_route_path(file_path: &str) -> String {
    let path = PathBuf::from(file_path);
    let mut parts = Vec::new();

    for component in path.components() {
        let part = component.as_os_str().to_str().unwrap();

        if part == "routes" {
            continue;
        }

        if part == "index.rs" {
            continue;
        }

        if part.ends_with(".rs") {
            let name = &part[..part.len() - 3];
            if name == "index" {
                continue;
            }

            if name.starts_with('[') && name.ends_with(']') {
                let param_name = &name[1..name.len() - 1];
                parts.push(format!(":{}", param_name));
            } else {
                parts.push(name.to_string());
            }
        } else if part.starts_with('[') && part.ends_with(']') {
            let param_name = &part[1..part.len() - 1];
            parts.push(format!(":{}", param_name));
        } else {
            parts.push(part.to_string());
        }
    }

    if parts.is_empty() {
        "/".to_string()
    } else {
        format!("/{}", parts.join("/"))
    }
}

#[cfg(test)]
mod route_parsing_tests {
    use super::*;

    #[test]
    fn test_root_index() {
        let result = parse_route_path("routes/index.rs");
        assert_eq!(result, "/");
    }

    #[test]
    fn test_static_route() {
        let result = parse_route_path("routes/about.rs");
        assert_eq!(result, "/about");
    }

    #[test]
    fn test_nested_static() {
        let result = parse_route_path("routes/api/health.rs");
        assert_eq!(result, "/api/health");
    }

    #[test]
    fn test_single_param() {
        let result = parse_route_path("routes/users/[id].rs");
        assert_eq!(result, "/users/:id");
    }

    #[test]
    fn test_nested_param() {
        let result = parse_route_path("routes/blog/[slug].rs");
        assert_eq!(result, "/blog/:slug");
    }

    #[test]
    fn test_multiple_params() {
        let result = parse_route_path("routes/shop/[category]/[id].rs");
        assert_eq!(result, "/shop/:category/:id");
    }

    #[test]
    fn test_param_with_index() {
        let result = parse_route_path("routes/posts/[year]/[month]/index.rs");
        assert_eq!(result, "/posts/:year/:month");
    }

    #[test]
    fn test_deeply_nested() {
        let result = parse_route_path("routes/api/v1/users/[id]/posts.rs");
        assert_eq!(result, "/api/v1/users/:id/posts");
    }
}

#[cfg(test)]
mod edge_case_tests {
    use super::*;

    #[test]
    fn test_special_chars_in_name() {
        let result = parse_route_path("routes/api-v1/user_posts.rs");
        assert_eq!(result, "/api-v1/user_posts");
    }

    #[test]
    fn test_numeric_in_path() {
        let result = parse_route_path("routes/api/v2/endpoint.rs");
        assert_eq!(result, "/api/v2/endpoint");
    }

    #[test]
    fn test_mixed_static_and_params() {
        let result = parse_route_path("routes/users/[id]/settings.rs");
        assert_eq!(result, "/users/:id/settings");
    }

    #[test]
    fn test_three_params() {
        let result = parse_route_path("routes/[org]/[repo]/[branch]/file.rs");
        assert_eq!(result, "/:org/:repo/:branch/file");
    }
}

#[cfg(test)]
mod param_extraction_tests {
    fn extract_params(file_path: &str) -> Vec<String> {
        let path = std::path::PathBuf::from(file_path);
        let mut params = Vec::new();

        for component in path.components() {
            let part = component.as_os_str().to_str().unwrap();

            if part.starts_with('[') && part.ends_with(']') {
                let param_name = &part[1..part.len() - 1];
                params.push(param_name.to_string());
            } else if part.ends_with(".rs") {
                let name = &part[..part.len() - 3];
                if name.starts_with('[') && name.ends_with(']') {
                    let param_name = &name[1..name.len() - 1];
                    params.push(param_name.to_string());
                }
            }
        }

        params
    }

    #[test]
    fn test_no_params() {
        let params = extract_params("routes/about.rs");
        assert!(params.is_empty());
    }

    #[test]
    fn test_single_param() {
        let params = extract_params("routes/users/[id].rs");
        assert_eq!(params, vec!["id"]);
    }

    #[test]
    fn test_multiple_params() {
        let params = extract_params("routes/shop/[category]/[id].rs");
        assert_eq!(params, vec!["category", "id"]);
    }

    #[test]
    fn test_param_names() {
        let params = extract_params("routes/posts/[year]/[month]/[day].rs");
        assert_eq!(params, vec!["year", "month", "day"]);
    }
}
