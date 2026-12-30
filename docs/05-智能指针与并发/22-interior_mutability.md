# 22 · Cell、RefCell 与内部可变性

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l22_interior_mutability.rs)

## 原理与使用场景

Cell 适合复制/替换小值；RefCell 将借用规则检查推迟至运行时，borrow/borrow_mut 冲突会 panic，try_borrow_mut 可显式处理失败。它们通常不适合跨线程共享。

## Java 对照

Java 通过共享引用修改对象很普通；Rust 需要明确内部可变性抽象，不能把 RefCell 当全局捷径。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l22_interior_mutability
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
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
```

## 容易踩的坑

持有 Ref/RefMut 期间再次冲突借用会失败。RefCell 不提供线程互斥。

## AI Coding 审查要点

AI 引入 Rc<RefCell<T>> 时要解释共享和可变性为何同时必要；不要全局滥用。

## 随堂练习

使用 try_borrow_mut 处理已有共享借用，不触发 panic。

