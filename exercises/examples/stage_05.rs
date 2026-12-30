#[allow(unused_variables)]
fn parallel_count(workers: usize, rounds: usize) -> usize {
    todo!("先完成实现再运行测试")
}

fn main() {}

#[test]
fn contract() {
    assert_eq!(parallel_count(4, 1000), 4000);
    assert_eq!(parallel_count(0, 5), 0);
    assert_eq!(parallel_count(2, 0), 0);
}
