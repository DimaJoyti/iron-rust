use axum::{extract::Path, response::Html};

pub async fn handler(Path(slug): Path<String>) -> Html<String> {
    Html(format!("<h1>Blog Post: {}</h1>", slug))
}
