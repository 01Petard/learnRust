#[allow(unused_variables)]
fn filename(path: &str) -> Option<&str> {
    todo!("先完成实现再运行测试")
}

fn main() {}

#[test]
fn contract() {
    let s = String::from("/models/模型.bin/");
    assert_eq!(filename(&s), Some("模型.bin"));
    assert_eq!(filename("///"), None);
    assert_eq!(filename(""), None);
    assert_eq!(filename("a"), Some("a"));
    assert!(!s.is_empty());
}
