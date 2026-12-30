use std::{hint::black_box, time::Instant};
fn main() {
    let nums: Vec<u64> = (0..100_000).collect();
    let start = Instant::now();
    let sum: u64 = black_box(&nums).iter().copied().sum();
    black_box(sum);
    println!("elapsed={:?}, sum={sum}", start.elapsed());
    assert_eq!(sum, 4_999_950_000);
}
