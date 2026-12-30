# 26 · Future、async/await 与 Tokio

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l26_async_future.rs)

## 原理与使用场景

async fn 返回 Future，通常只有被 poll 才推进；Tokio runtime 负责调度与 IO。await 可在未就绪时让出执行权，不凭空创建线程。join! 并发轮询多个 future，不保证 CPU 并行。

## Java 对照

Java CompletableFuture 常在提交后开始执行；Rust Future 往往是惰性的。Tokio runtime 与线程池/事件循环相关但不是 Spring 调用栈。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l26_async_future
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
use std::time::Duration;
async fn job(v: u32) -> u32 {
    tokio::time::sleep(Duration::from_millis(10)).await;
    v * 2
}
#[tokio::main]
async fn main() {
    let (a, b) = tokio::join!(job(2), job(3));
    assert_eq!((a, b), (4, 6));
}
```

## 容易踩的坑

在 async 中 thread::sleep 会阻塞 worker；用 tokio::time::sleep，CPU 或阻塞 IO 用 spawn_blocking 且限制并发。

## AI Coding 审查要点

AI 提出 async 改造时要求列出真实阻塞操作和取消语义。

## 随堂练习

将两个独立 sleep 改为串行，观察流程差异；不要以毫秒微基准得出稳定结论。

