fn bad() -> &'static str {
    let value = String::from("local");
    &value
}
fn main() {
    println!("{}", bad());
}
