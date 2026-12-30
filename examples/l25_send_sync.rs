use std::{
    sync::atomic::{AtomicUsize, Ordering},
    thread,
};
fn require_send_sync<T: Send + Sync>(_: &T) {}
fn main() {
    let count = AtomicUsize::new(0);
    require_send_sync(&count);
    thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                count.fetch_add(1, Ordering::Relaxed);
            });
        }
    });
    assert_eq!(count.load(Ordering::Relaxed), 4);
}
