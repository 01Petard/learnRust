fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}
fn main() {
    let a = String::from("gateway");
    let b = String::from("api");
    let result = longest(&a, &b);
    assert_eq!(result, "gateway");
}
