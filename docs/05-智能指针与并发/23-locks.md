# 23 · Arc、Mutex、RwLock 与锁粒度

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l23_locks.rs)

## 原理与使用场景

Arc 原子引用计数用于跨线程共享所有权；Arc<T> 本身不让 T 线程安全。Mutex 提供排他访问，RwLock 允许并发读取。guard Drop 时解锁；锁作用域应短，避免锁内网络 IO。顺序不一致仍可能死锁。

## Java 对照

Java AtomicReference 不等于 Arc；synchronized 与 Mutex 都有互斥语义，但 Rust 通过 guard 限制数据访问。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l23_locks
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
use std::{
    sync::{Arc, Mutex},
    thread,
};
fn main() {
    let count = Arc::new(Mutex::new(0_u32));
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let count = Arc::clone(&count);
            thread::spawn(move || {
                for _ in 0..1000 {
                    *count.lock().expect("worker lock") += 1;
                }
            })
        })
        .collect();
    for h in handles {
        h.join().expect("worker panic");
    }
    assert_eq!(*count.lock().unwrap(), 4000);
}
```

## 容易踩的坑

持锁跨 await 可能阻塞运行时或使 future !Send；异步锁也不应长时间保护 IO。

## AI Coding 审查要点

AI 生成锁代码时要求说明共享状态、不变量和 guard 释放位置。

## 随堂练习

用 4 个线程每个累加 1000 次，join 后断言 4000。

