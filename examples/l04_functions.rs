fn total_cents(price: u64, count: u64) -> Option<u64> {
    price.checked_mul(count)
}
fn main() {
    println!("{:?}", total_cents(1999, 3));
}
#[test]
fn overflow() {
    assert_eq!(total_cents(u64::MAX, 2), None);
    assert_eq!(total_cents(1999, 3), Some(5997));
}
