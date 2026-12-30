fn parallel_count(workers: usize, rounds: usize) -> usize {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let total = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                for _ in 0..rounds {
                    total.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    total.load(Ordering::Relaxed)
}

fn main() {
    println!("{}", parallel_count(2, 100));
}

#[test]
fn contract() {
    assert_eq!(parallel_count(4, 1000), 4000);
    assert_eq!(parallel_count(0, 5), 0);
    assert_eq!(parallel_count(2, 0), 0);
}
