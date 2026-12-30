use std::collections::BTreeMap;
fn main() {
    let authors = ["alice", "bob", "alice"];
    let mut counts = BTreeMap::new();
    for author in authors {
        *counts.entry(author).or_insert(0) += 1;
    }
    let frequent: Vec<_> = counts
        .iter()
        .filter(|(_, n)| **n > 1)
        .map(|(name, _)| *name)
        .collect();
    assert_eq!(frequent, vec!["alice"]);
    println!("{counts:?}");
}
