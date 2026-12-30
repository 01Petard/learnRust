use axum::{Json, Router, body::Body, extract::Path, http::Request, routing::get};
use serde_json::{Value, json};
use tower::ServiceExt;
async fn model(Path(id): Path<u32>) -> Json<Value> {
    Json(json!({"id": id}))
}
#[tokio::main]
async fn main() {
    let app = Router::new().route("/models/{id}", get(model));
    let response = app
        .oneshot(
            Request::builder()
                .uri("/models/7")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
}
