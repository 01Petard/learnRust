use std::rc::Rc;
fn main() {
    let value = Box::new(42);
    assert_eq!(*value, 42);
    let a = Rc::new(String::from("config"));
    let b = Rc::clone(&a);
    let weak = Rc::downgrade(&a);
    assert_eq!(Rc::strong_count(&a), 2);
    drop(a);
    drop(b);
    assert!(weak.upgrade().is_none());
}
