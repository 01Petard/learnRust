# 29 · Semaphore、有界并发与背压

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l29_semaphore.rs)

## 原理与使用场景

Semaphore 控制同时占用资源的任务数，OwnedSemaphorePermit 随拥有者释放。buffer_unordered 控制同时轮询的 future 数。并发限制不等于每秒限速；服务还要限制等待队列、请求体和连接。

## Java 对照

Java Semaphore 与其语义相近，线程阻塞和 async 等待方式不同。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l29_semaphore
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
use std::sync::Arc;
use tokio::{sync::Semaphore, task::JoinSet};
#[tokio::main]
async fn main() {
    let sem = Arc::new(Semaphore::new(2));
    let mut tasks = JoinSet::new();
    for n in 0..5 {
        let permit = sem.clone().acquire_owned().await.unwrap();
        tasks.spawn(async move {
            let _permit = permit;
            n * 2
        });
    }
    let mut results = Vec::new();
    while let Some(result) = tasks.join_next().await {
        results.push(result.unwrap());
    }
    results.sort_unstable();
    assert_eq!(results, vec![0, 2, 4, 6, 8]);
}
```

## 容易踩的坑

提前获得 permit 后立即丢掉会失去限制；为每个输入先 spawn 数百万任务也可能爆内存。

## AI Coding 审查要点

AI 设计限流时要求说明排队还是拒绝、许可覆盖到响应体结束。

## 随堂练习

将 permits 改为 1，检查任务串行执行；思考超时获取许可。

