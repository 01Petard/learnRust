use std::{
    sync::{Arc, Mutex},
    thread,
};
fn main() {
    let count = Arc::new(Mutex::new(0_u32));
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let count = Arc::clone(&count);
            thread::spawn(move || {
                for _ in 0..1000 {
                    *count.lock().expect("worker lock") += 1;
                }
            })
        })
        .collect();
    for h in handles {
        h.join().expect("worker panic");
    }
    assert_eq!(*count.lock().unwrap(), 4000);
}
