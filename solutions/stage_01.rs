fn quote(price: u64, qty: u64, discount: u64) -> Option<u64> {
    let gross = price.checked_mul(qty)?;
    Some(gross.saturating_sub(discount))
}

fn main() {
    println!("{:?}", quote(1999, 3, 100));
}

#[test]
fn contract() {
    assert_eq!(quote(1999, 3, 100), Some(5897));
    assert_eq!(quote(1, 1, 2), Some(0));
    assert_eq!(quote(u64::MAX, 2, 0), None);
}
