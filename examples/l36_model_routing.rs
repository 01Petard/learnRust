use std::collections::BTreeMap;
fn main() {
    let routes = BTreeMap::from([
        ("chat-small", "provider-a-model"),
        ("chat-large", "provider-b-model"),
    ]);
    assert_eq!(routes.get("chat-small"), Some(&"provider-a-model"));
    assert!(!routes.contains_key("unknown"));
    for (alias, upstream) in routes {
        println!("{alias} -> {upstream}");
    }
}
