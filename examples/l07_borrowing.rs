fn length(text: &str) -> usize {
    text.len()
}
fn main() {
    let content = String::from("模型");
    assert_eq!(length(&content), 6);
    assert_eq!(length("abc"), 3);
    println!("{content}");
}
