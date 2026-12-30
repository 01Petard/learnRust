fn largest<T: Ord>(items: &[T]) -> Option<&T> {
    items.iter().max()
}
fn main() {
    assert_eq!(largest(&[1, 4, 2]), Some(&4));
    assert_eq!(largest(&["a", "b"]), Some(&"b"));
    assert_eq!(largest::<u32>(&[]), None);
}
