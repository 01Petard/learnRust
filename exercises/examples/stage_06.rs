#[allow(unused_variables)]
async fn transform(values: Vec<u32>, limit: usize) -> Option<Vec<u32>> {
    todo!("先完成实现再运行测试")
}

fn main() {}

#[tokio::test]
async fn contract() {
    assert_eq!(transform(vec![1, 2, 3], 2).await, Some(vec![2, 4, 6]));
    assert_eq!(transform(vec![], 1).await, Some(vec![]));
    assert_eq!(transform(vec![1], 0).await, None);
}
