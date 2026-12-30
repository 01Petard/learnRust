fn filename(path: &str) -> Option<&str> {
    path.rsplit('/').find(|part| !part.is_empty())
}

fn main() {
    println!("{:?}", filename("/models/demo"));
}

#[test]
fn contract() {
    let s = String::from("/models/模型.bin/");
    assert_eq!(filename(&s), Some("模型.bin"));
    assert_eq!(filename("///"), None);
    assert_eq!(filename(""), None);
    assert_eq!(filename("a"), Some("a"));
    assert!(!s.is_empty());
}
