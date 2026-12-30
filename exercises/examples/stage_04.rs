#[allow(unused_variables)]
fn count(authors: &[&str]) -> std::collections::BTreeMap<String, usize> {
    todo!("先完成实现再运行测试")
}

fn main() {}

#[test]
fn contract() {
    let result = count(&[" Alice ", "bob", "alice", ""]);
    assert_eq!(result.get("alice"), Some(&2));
    assert_eq!(result.get("bob"), Some(&1));
    assert_eq!(result.len(), 2);
    assert!(count(&[]).is_empty());
}
