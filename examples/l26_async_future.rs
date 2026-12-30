use std::time::Duration;
async fn job(v: u32) -> u32 {
    tokio::time::sleep(Duration::from_millis(10)).await;
    v * 2
}
#[tokio::main]
async fn main() {
    let (a, b) = tokio::join!(job(2), job(3));
    assert_eq!((a, b), (4, 6));
}
