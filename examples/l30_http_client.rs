use axum::{Router, routing::get};
use std::time::Duration;
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    let server = tokio::spawn(async move {
        axum::serve(
            listener,
            Router::new().route("/health", get(|| async { "ok" })),
        )
        .await
        .unwrap();
    });
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(2))
        .build()?;
    let body = client
        .get(format!("http://{address}/health"))
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    assert_eq!(body, "ok");
    server.abort();
    Ok(())
}
