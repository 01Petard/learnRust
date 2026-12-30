use std::sync::Arc;
use tokio::{sync::Semaphore, task::JoinSet};
#[tokio::main]
async fn main() {
    let sem = Arc::new(Semaphore::new(2));
    let mut tasks = JoinSet::new();
    for n in 0..5 {
        let permit = sem.clone().acquire_owned().await.unwrap();
        tasks.spawn(async move {
            let _permit = permit;
            n * 2
        });
    }
    let mut results = Vec::new();
    while let Some(result) = tasks.join_next().await {
        results.push(result.unwrap());
    }
    results.sort_unstable();
    assert_eq!(results, vec![0, 2, 4, 6, 8]);
}
