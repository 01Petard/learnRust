fn dot(a: &[f64], b: &[f64]) -> Option<f64> {
    if a.len() != b.len() {
        return None;
    }
    Some(a.iter().zip(b).map(|(x, y)| x * y).sum())
}
fn main() {
    assert_eq!(dot(&[1.0, 2.0], &[3.0, 4.0]), Some(11.0));
    assert_eq!(dot(&[1.0], &[]), None);
}
