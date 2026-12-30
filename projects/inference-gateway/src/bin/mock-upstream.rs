use axum::{
    Json, Router,
    http::header,
    response::{IntoResponse, Response},
    routing::post,
};
use serde_json::{Value, json};
use std::time::Duration;
async fn chat(Json(req): Json<Value>) -> Response {
    let model = req["model"].as_str().unwrap_or("mock").to_owned();
    if req["stream"] == true {
        let events = async_stream::stream! {
            for content in ["Hello", " from Rust", "!"] {
                let chunk = json!({"id":"mock-1","object":"chat.completion.chunk","created":0,"model":model,"choices":[{"index":0,"delta":{"content":content},"finish_reason":null}]});
                yield Ok::<_, std::convert::Infallible>(format!("data: {chunk}\n\n"));
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            let stop = json!({"id":"mock-1","object":"chat.completion.chunk","created":0,"model":model,"choices":[{"index":0,"delta":{},"finish_reason":"stop"}]});
            yield Ok(format!("data: {stop}\n\ndata: [DONE]\n\n"));
        };
        (
            [(header::CONTENT_TYPE, "text/event-stream")],
            axum::body::Body::from_stream(events),
        )
            .into_response()
    } else {
        Json(json!({"id":"mock-1","object":"chat.completion","created":0,"model":model,
            "choices":[{"index":0,"message":{"role":"assistant","content":"Hello from Rust!"},"finish_reason":"stop"}],
            "usage":{"prompt_tokens":1,"completion_tokens":3,"total_tokens":4}})).into_response()
    }
}
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3003").await?;
    eprintln!("mock upstream on 127.0.0.1:3003");
    axum::serve(
        listener,
        Router::new().route("/v1/chat/completions", post(chat)),
    )
    .await?;
    Ok(())
}
