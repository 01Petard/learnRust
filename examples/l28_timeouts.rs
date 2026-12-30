use std::time::Duration;
#[tokio::main]
async fn main() {
    let result = tokio::time::timeout(Duration::from_millis(1), std::future::pending::<()>()).await;
    assert!(result.is_err());
    let (tx, rx) = tokio::sync::oneshot::channel();
    tx.send("shutdown").unwrap();
    tokio::select! {
        value = rx => assert_eq!(value.unwrap(), "shutdown"),
        _ = std::future::pending::<()>() => unreachable!(),
    }
}
