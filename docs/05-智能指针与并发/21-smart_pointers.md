# 21 · Box、Rc 与引用计数

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l21_smart_pointers.rs)

## 原理与使用场景

Box<T> 独占拥有堆上的 T，常用于递归类型或较大对象；Rc<T> 单线程共享拥有，通过引用计数管理生命周期。Weak 不会保持值存活，可打破循环。Rc 不实现 Send/Sync。

## Java 对照

Java GC 可自动回收未达对象环；引用计数不能自动消除强引用循环。Box 不是 Java 包装类型。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l21_smart_pointers
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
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
```

## 容易踩的坑

Rc::clone 与数据深拷贝不同；引用计数不保证内部值可变，也不替代生命周期分析。

## AI Coding 审查要点

AI 选择共享所有权前先问：是否可以借用？必须跨线程吗？

## 随堂练习

创建 Weak，drop 最后一个 Rc 后 upgrade 应返回 None。

