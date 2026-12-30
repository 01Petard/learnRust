fn append_suffix(text: &mut String) {
    text.push_str("-ready");
}
fn main() {
    let mut value = String::from("model");
    append_suffix(&mut value);
    let shared = &value;
    println!("{shared}");
    // shared 最后一次使用后，可以再次独占借用。
    value.push('!');
    assert_eq!(value, "model-ready!");
}
