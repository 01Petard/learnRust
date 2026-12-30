#[allow(unused_variables)]
fn page(limit: Option<i64>, offset: Option<i64>) -> Result<(i64, i64), &'static str> {
    todo!("先完成实现再运行测试")
}

fn main() {}

#[test]
fn contract() {
    assert_eq!(page(None, None), Ok((20, 0)));
    assert_eq!(page(Some(100), Some(100_000)), Ok((100, 100_000)));
    assert!(page(Some(0), None).is_err());
    assert!(page(Some(101), None).is_err());
    assert!(page(None, Some(-1)).is_err());
}
