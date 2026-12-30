use std::cell::{Cell, RefCell};
fn main() {
    let count = Cell::new(0);
    count.set(count.get() + 1);
    let list = RefCell::new(vec![1]);
    let read = list.borrow();
    assert!(list.try_borrow_mut().is_err());
    drop(read);
    list.borrow_mut().push(2);
    assert_eq!(*list.borrow(), vec![1, 2]);
    assert_eq!(count.get(), 1);
}
