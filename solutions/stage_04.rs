fn count(authors: &[&str]) -> std::collections::BTreeMap<String, usize> {
    let mut map = std::collections::BTreeMap::new();
    for author in authors.iter().map(|s| s.trim()).filter(|s| !s.is_empty()) {
        *map.entry(author.to_ascii_lowercase()).or_insert(0) += 1;
    }
    map
}

fn main() {
    println!("{:?}", count(&["alice", "alice"]));
}

#[test]
fn contract() {
    let result = count(&[" Alice ", "bob", "alice", ""]);
    assert_eq!(result.get("alice"), Some(&2));
    assert_eq!(result.get("bob"), Some(&1));
    assert_eq!(result.len(), 2);
    assert!(count(&[]).is_empty());
}
