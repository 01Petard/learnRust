async fn transform(values: Vec<u32>, limit: usize) -> Option<Vec<u32>> {
    use futures_util::{StreamExt, stream};
    if limit == 0 {
        return None;
    }
    let items = stream::iter(values.into_iter().map(|n| async move {
        tokio::task::yield_now().await;
        n * 2
    }));
    Some(items.buffered(limit).collect().await)
}

#[tokio::main]
async fn main() {
    println!("{:?}", transform(vec![1, 2], 1).await);
}

#[tokio::test]
async fn contract() {
    assert_eq!(transform(vec![1, 2, 3], 2).await, Some(vec![2, 4, 6]));
    assert_eq!(transform(vec![], 1).await, Some(vec![]));
    assert_eq!(transform(vec![1], 0).await, None);
}
