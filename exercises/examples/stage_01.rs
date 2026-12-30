#[allow(unused_variables)]
fn quote(price: u64, qty: u64, discount: u64) -> Option<u64> {
    todo!("先完成实现再运行测试")
}

fn main() {}

#[test]
fn contract() {
    assert_eq!(quote(1999, 3, 100), Some(5897));
    assert_eq!(quote(1, 1, 2), Some(0));
    assert_eq!(quote(u64::MAX, 2, 0), None);
}
