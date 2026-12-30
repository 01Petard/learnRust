#[derive(Debug)]
enum Job {
    Queued,
    Running { worker: u32 },
    Done(u64),
    Failed(String),
}
fn describe(job: &Job) -> String {
    match job {
        Job::Queued => "queued".into(),
        Job::Running { worker } => format!("worker={worker}"),
        Job::Done(ms) => format!("done in {ms}ms"),
        Job::Failed(reason) => format!("failed: {reason}"),
    }
}
fn main() {
    for job in [
        Job::Queued,
        Job::Running { worker: 1 },
        Job::Done(50),
        Job::Failed("timeout".into()),
    ] {
        println!("{}", describe(&job));
    }
}
