fn normalize(s: Option<&str>) -> Option<&str> {
    s.map(str::trim).filter(|s| !s.is_empty())
}
fn main() {
    assert_eq!(normalize(Some("  data ")), Some("data"));
    assert_eq!(normalize(Some(" ")), None);
    assert_eq!(normalize(None), None);
    println!("{}", normalize(None).unwrap_or("default"));
}
