#[derive(Debug, PartialEq, Eq)]
enum Job {
    Queued,
    Running,
    Done,
    Failed,
}
impl Job {
    fn start(&mut self) -> bool {
        todo!()
    }
    fn finish(&mut self, _ok: bool) -> bool {
        todo!()
    }
}

fn main() {}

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
