use axum::{extract::Path, response::Html};

pub async fn handler(Path((category, id)): Path<(String, String)>) -> Html<String> {
    Html(format!("<h1>Product: {} in {}</h1>", id, category))
}
