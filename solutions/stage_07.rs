fn page(limit: Option<i64>, offset: Option<i64>) -> Result<(i64, i64), &'static str> {
    let limit = limit.unwrap_or(20);
    let offset = offset.unwrap_or(0);
    if !(1..=100).contains(&limit) {
        return Err("invalid limit");
    }
    if !(0..=100_000).contains(&offset) {
        return Err("invalid offset");
    }
    Ok((limit, offset))
}

fn main() {
    println!("{:?}", page(None, None));
}

#[test]
fn contract() {
    assert_eq!(page(None, None), Ok((20, 0)));
    assert_eq!(page(Some(100), Some(100_000)), Ok((100, 100_000)));
    assert!(page(Some(0), None).is_err());
    assert!(page(Some(101), None).is_err());
    assert!(page(None, Some(-1)).is_err());
}
