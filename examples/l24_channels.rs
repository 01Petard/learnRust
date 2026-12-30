use std::{sync::mpsc, thread};
fn main() {
    let (tx, rx) = mpsc::sync_channel(2);
    let h = thread::spawn(move || {
        for n in 1..=5 {
            tx.send(n).expect("receiver exists");
        }
    });
    let total: i32 = rx.iter().sum();
    h.join().unwrap();
    assert_eq!(total, 15);
}
