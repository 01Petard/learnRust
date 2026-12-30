fn first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}
fn main() {
    let text = String::from("杭州 Rust");
    assert_eq!(first_word(&text), "杭州");
    assert!(text.get(..1).is_none());
    assert_eq!(text.get(..3), Some("杭"));
    println!("{}", first_word(&text));
}
