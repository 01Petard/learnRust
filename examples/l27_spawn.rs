#[tokio::main]
async fn main() {
    let name = String::from("worker");
    let handle = tokio::spawn(async move { format!("{name}-done") });
    assert_eq!(handle.await.unwrap(), "worker-done");
    let pending = tokio::spawn(std::future::pending::<()>());
    pending.abort();
    assert!(pending.await.unwrap_err().is_cancelled());
}
