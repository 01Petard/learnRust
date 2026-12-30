fn main() {
    let mut a = String::new();
    let x = &mut a;
    let y = &mut a;
    println!("{x} {y}");
}
