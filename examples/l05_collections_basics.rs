fn main() {
    let point = (120.1_f64, 30.2_f64);
    let mut ids = vec![1, 2];
    ids.push(3);
    match ids.get(2) {
        Some(id) => println!("{id}, point={point:?}"),
        None => println!("missing"),
    }
}
