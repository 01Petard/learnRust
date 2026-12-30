#[derive(Debug, PartialEq, Eq)]
enum Job {
    Queued,
    Running,
    Done,
    Failed,
}
impl Job {
    fn start(&mut self) -> bool {
        if matches!(self, Self::Queued) {
            *self = Self::Running;
            true
        } else {
            false
        }
    }
    fn finish(&mut self, ok: bool) -> bool {
        if matches!(self, Self::Running) {
            *self = if ok { Self::Done } else { Self::Failed };
            true
        } else {
            false
        }
    }
}

fn main() {
    let mut job = Job::Queued;
    job.start();
    job.finish(false);
    let mut other = Job::Queued;
    other.start();
    other.finish(true);
    println!("{job:?} {other:?}");
}

#[test]
fn contract() {
    let mut job = Job::Queued;
    assert!(!job.finish(true));
    assert!(job.start());
    assert!(!job.start());
    assert!(job.finish(false));
    assert_eq!(job, Job::Failed);
    assert!(!job.finish(true));
    let mut ok = Job::Queued;
    assert!(ok.start());
    assert!(ok.finish(true));
    assert_eq!(ok, Job::Done);
}
