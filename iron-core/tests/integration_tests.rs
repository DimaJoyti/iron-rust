//! Integration tests for Iron's file-based routing system

use axum::{
    body::Body,
    http::{Request, StatusCode},
    routing::get,
    Router,
};
use tower::ServiceExt;

mod test_utils;
use test_utils::*;

#[tokio::test]
async fn test_static_root_route() {
    let app = create_test_router();

    let response = app
        .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = read_body(response).await;
    assert!(body.contains("Home"));
}

#[tokio::test]
async fn test_static_nested_route() {
    let app = create_test_router();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/about")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = read_body(response).await;
    assert!(body.contains("About"));
}

#[tokio::test]
async fn test_dynamic_single_param() {
    let app = create_test_router();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/users/123")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = read_body(response).await;
    assert!(body.contains("User: 123"));
}

#[tokio::test]
async fn test_dynamic_nested_param() {
    let app = create_test_router();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/blog/my-awesome-post")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = read_body(response).await;
    assert!(body.contains("Blog Post: my-awesome-post"));
}

#[tokio::test]
async fn test_multiple_params() {
    let app = create_test_router();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/shop/electronics/456")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = read_body(response).await;
    assert!(body.contains("Product: 456 in electronics"));
}

#[tokio::test]
async fn test_404_not_found() {
    let app = create_test_router();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/nonexistent")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_param_with_special_chars() {
    let app = create_test_router();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/users/user-123")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = read_body(response).await;
    assert!(body.contains("User: user-123"));
}

#[tokio::test]
async fn test_param_with_url_encoding() {
    let app = create_test_router();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/blog/hello%20world")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = read_body(response).await;
    assert!(body.contains("hello world"));
}

#[cfg(test)]
mod route_priority_tests {
    use super::*;

    #[tokio::test]
    async fn test_static_over_dynamic() {
        // Static routes should match before dynamic ones
        let app = Router::new()
            .route("/users/me", get(|| async { "Static: me" }))
            .route("/users/:id", get(|| async { "Dynamic: :id" }));

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/users/me")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        let body = read_body(response).await;
        assert_eq!(body, "Static: me");
    }
}

#[cfg(test)]
mod error_handling_tests {
    use super::*;

    #[tokio::test]
    async fn test_trailing_slash_behavior() {
        let app = create_test_router();

        // Axum by default does NOT normalize trailing slashes
        // /about/ will NOT match /about route
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/about/")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        // Axum's default behavior is to 404 on non-matching trailing slashes
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_empty_param() {
        let app = create_test_router();

        // /users/ with no id should 404
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/users/")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }
}

#[cfg(test)]
mod http_method_tests {
    use super::*;
    use axum::http::Method;

    #[tokio::test]
    async fn test_get_method() {
        let app = create_test_router();

        let response = app
            .oneshot(
                Request::builder()
                    .method(Method::GET)
                    .uri("/about")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_post_not_allowed() {
        let app = create_test_router();

        let response = app
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/about")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
    }
}
