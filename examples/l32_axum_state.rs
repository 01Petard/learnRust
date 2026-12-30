use axum::{
    Json, Router,
    body::Body,
    extract::State,
    http::{Request, StatusCode},
    routing::post,
};
use serde::Deserialize;
use tower::ServiceExt;
#[derive(Clone)]
struct AppState {
    max_len: usize,
}
#[derive(Deserialize)]
struct Req {
    name: String,
}
async fn create(State(s): State<AppState>, Json(req): Json<Req>) -> Result<StatusCode, StatusCode> {
    if req.name.trim().is_empty() || req.name.chars().count() > s.max_len {
        return Err(StatusCode::BAD_REQUEST);
    }
    Ok(StatusCode::CREATED)
}
#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/models", post(create))
        .with_state(AppState { max_len: 20 });
    let request = Request::builder()
        .method("POST")
        .uri("/models")
        .header("content-type", "application/json")
        .body(Body::from(r#"{"name":""}"#))
        .unwrap();
    assert_eq!(
        app.oneshot(request).await.unwrap().status(),
        StatusCode::BAD_REQUEST
    );
}
