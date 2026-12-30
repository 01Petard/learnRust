fn try_slot(
    semaphore: std::sync::Arc<tokio::sync::Semaphore>,
) -> Option<tokio::sync::OwnedSemaphorePermit> {
    semaphore.try_acquire_owned().ok()
}

fn main() {
    let sem = std::sync::Arc::new(tokio::sync::Semaphore::new(1));
    assert!(try_slot(sem).is_some());
}

#[test]
fn contract() {
    let limit = std::sync::Arc::new(tokio::sync::Semaphore::new(1));
    let slot = try_slot(limit.clone()).expect("first slot");
    assert!(try_slot(limit.clone()).is_none());
    drop(slot);
    assert!(try_slot(limit).is_some());
}
