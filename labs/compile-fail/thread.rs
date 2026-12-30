use std::rc::Rc;
fn main() {
    let value = Rc::new(1);
    std::thread::spawn(move || println!("{}", value));
}
