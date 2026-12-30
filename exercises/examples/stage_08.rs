#[allow(unused_variables)]
fn try_slot(
    semaphore: std::sync::Arc<tokio::sync::Semaphore>,
) -> Option<tokio::sync::OwnedSemaphorePermit> {
    todo!("先完成实现再运行测试")
}

fn main() {}

#[test]
fn contract() {
    let limit = std::sync::Arc::new(tokio::sync::Semaphore::new(1));
    let slot = try_slot(limit.clone()).expect("first slot");
    assert!(try_slot(limit.clone()).is_none());
    drop(slot);
    assert!(try_slot(limit).is_some());
}
