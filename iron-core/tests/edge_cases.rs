//! Edge case tests for Iron routing system

use axum::{
    body::Body,
    http::{Request, StatusCode},
    routing::get,
    Router,
};
use tower::ServiceExt;

mod test_utils;
use test_utils::*;

#[cfg(test)]
mod special_characters {
    use super::*;

    #[tokio::test]
    async fn test_route_with_hyphen() {
        let app = Router::new().route("/api-v1/users", get(|| async { "API V1 Users" }));

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api-v1/users")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_route_with_underscore() {
        let app = Router::new().route("/user_posts", get(|| async { "User Posts" }));

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/user_posts")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_param_with_dots() {
        use axum::extract::Path;

        let app = Router::new().route(
            "/files/:filename",
            get(|Path(filename): Path<String>| async move { format!("File: {}", filename) }),
        );

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/files/document.pdf")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        let body = read_body(response).await;
        assert!(body.contains("document.pdf"));
    }

    #[tokio::test]
    async fn test_unicode_in_param() {
        use axum::extract::Path;

        let app = Router::new().route(
            "/users/:name",
            get(|Path(name): Path<String>| async move { format!("User: {}", name) }),
        );

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/users/%E4%B8%AD%E6%96%87") // Chinese characters URL-encoded
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }
}

#[cfg(test)]
mod deeply_nested_routes {
    use super::*;

    #[tokio::test]
    async fn test_five_levels_deep() {
        let app = Router::new().route(
            "/a/b/c/d/e",
            get(|| async { "5 levels deep" }),
        );

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/a/b/c/d/e")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_params_at_each_level() {
        use axum::extract::Path;

        let app = Router::new().route(
            "/:a/:b/:c",
            get(|Path((a, b, c)): Path<(String, String, String)>| async move {
                format!("{}/{}/{}", a, b, c)
            }),
        );

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/1/2/3")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        let body = read_body(response).await;
        assert_eq!(body, "1/2/3");
    }
}

#[cfg(test)]
mod route_conflicts {
    use super::*;

    #[tokio::test]
    async fn test_exact_vs_param_priority() {
        use axum::extract::Path;

        // Static route should be checked before dynamic
        let app = Router::new()
            .route("/users/new", get(|| async { "Create User Form" }))
            .route(
                "/users/:id",
                get(|Path(id): Path<String>| async move { format!("User ID: {}", id) }),
            );

        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/users/new")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        let body = read_body(response).await;
        assert_eq!(body, "Create User Form");

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/users/123")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        let body = read_body(response).await;
        assert_eq!(body, "User ID: 123");
    }

    #[tokio::test]
    async fn test_multiple_similar_routes() {
        use axum::extract::Path;

        let app = Router::new()
            .route("/posts", get(|| async { "All Posts" }))
            .route(
                "/posts/:id",
                get(|Path(id): Path<String>| async move { format!("Post: {}", id) }),
            )
            .route(
                "/posts/:id/comments",
                get(|Path(id): Path<String>| async move { format!("Comments for: {}", id) }),
            );

        let response = TestRequest::get("/posts").send(app.clone()).await;
        response.assert_contains("All Posts").await;

        let response = TestRequest::get("/posts/123").send(app.clone()).await;
        response.assert_contains("Post: 123").await;

        let response = TestRequest::get("/posts/123/comments")
            .send(app)
            .await;
        response.assert_contains("Comments for: 123").await;
    }
}

#[cfg(test)]
mod boundary_conditions {
    use super::*;

    #[tokio::test]
    async fn test_very_long_param() {
        use axum::extract::Path;

        let app = Router::new().route(
            "/items/:id",
            get(|Path(id): Path<String>| async move { format!("Item: {}", id) }),
        );

        let long_id = "a".repeat(1000);
        let uri = format!("/items/{}", long_id);

        let response = app
            .oneshot(Request::builder().uri(&uri).body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_empty_route_segment() {
        let app = create_test_router();

        // Double slash should be handled gracefully
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/users//123")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        // Should either normalize or 404, but not panic
        assert!(
            response.status() == StatusCode::NOT_FOUND
                || response.status() == StatusCode::OK
        );
    }

    #[tokio::test]
    async fn test_numeric_param() {
        use axum::extract::Path;

        let app = Router::new().route(
            "/api/:version/users",
            get(|Path(version): Path<u32>| async move { format!("API v{}", version) }),
        );

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/1/users")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }
}

#[cfg(test)]
mod query_params_and_fragments {
    use super::*;

    #[tokio::test]
    async fn test_route_with_query_params() {
        let app = Router::new().route("/search", get(|| async { "Search Results" }));

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/search?q=rust&page=1")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_param_with_query_string() {
        use axum::extract::Path;

        let app = Router::new().route(
            "/users/:id",
            get(|Path(id): Path<String>| async move { format!("User: {}", id) }),
        );

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/users/123?details=true")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        let body = read_body(response).await;
        assert!(body.contains("User: 123"));
    }
}

#[cfg(test)]
mod case_sensitivity {
    use super::*;

    #[tokio::test]
    async fn test_route_case_sensitivity() {
        let app = Router::new().route("/About", get(|| async { "About Page" }));

        // Exact case should work
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/About")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);

        // Different case should 404
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/about")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }
}

#[cfg(test)]
mod concurrent_requests {
    use super::*;
    use futures::future::join_all;

    #[tokio::test]
    async fn test_multiple_concurrent_requests() {
        let app = create_test_router();

        let handles: Vec<_> = (0..10)
            .map(|i| {
                let app = app.clone();
                tokio::spawn(async move {
                    let uri = format!("/users/{}", i);
                    app.oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
                        .await
                        .unwrap()
                })
            })
            .collect();

        let results = join_all(handles).await;

        for result in results {
            let response = result.unwrap();
            assert_eq!(response.status(), StatusCode::OK);
        }
    }
}
