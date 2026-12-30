# 25 · Send、Sync、原子操作与作用域线程

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l25_send_sync.rs)

## 原理与使用场景

Send 表示值可安全转移到另一线程，Sync 表示共享引用可安全跨线程传递（T: Sync 等价于 &T: Send）。编译器通常自动推导；不要随意 unsafe impl。原子计数适合独立计数，Relaxed 不建立其他数据的同步顺序。

## Java 对照

Java volatile/AtomicInteger 与原子类型类似，但 Rust 类型系统还约束跨线程迁移。thread::scope 支持借用局部数据。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l25_send_sync
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
use std::{
    sync::atomic::{AtomicUsize, Ordering},
    thread,
};
fn require_send_sync<T: Send + Sync>(_: &T) {}
fn main() {
    let count = AtomicUsize::new(0);
    require_send_sync(&count);
    thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                count.fetch_add(1, Ordering::Relaxed);
            });
        }
    });
    assert_eq!(count.load(Ordering::Relaxed), 4);
}
```

## 容易踩的坑

线程安全不等于业务原子性；读-改-写多个字段可能需要 Mutex、事务等。

## AI Coding 审查要点

要求 AI 说明 Ordering 与同步目标；不能用 Relaxed 实现发布其他数据的协议。

## 随堂练习

比较作用域线程和普通 spawn 的生命周期要求。

