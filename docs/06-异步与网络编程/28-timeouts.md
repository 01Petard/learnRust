# 28 · 超时、select! 与取消安全

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l28_timeouts.rs)

## 原理与使用场景

timeout 限制被包裹的 future，超时返回 Elapsed 并丢弃该 future；已发生的外部副作用不会回滚。select! 选择先就绪的分支并丢弃同轮落选 future，需考虑取消安全，尤其是 IO 和事务操作。

## Java 对照

Java Future.get(timeout) 超时通常不自动取消远端操作；同样，Rust 超时不能保证远端停止。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l28_timeouts
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
use std::time::Duration;
#[tokio::main]
async fn main() {
    let result = tokio::time::timeout(Duration::from_millis(1), std::future::pending::<()>()).await;
    assert!(result.is_err());
    let (tx, rx) = tokio::sync::oneshot::channel();
    tx.send("shutdown").unwrap();
    tokio::select! {
        value = rx => assert_eq!(value.unwrap(), "shutdown"),
        _ = std::future::pending::<()>() => unreachable!(),
    }
}
```

## 容易踩的坑

不要把 timeout(handle) 当作任务取消，丢弃 handle 会分离任务。请求是否可安全重试取决于幂等性。

## AI Coding 审查要点

AI 加重试须列出可重试错误、预算、幂等性；不能自动重试所有 POST。

## 随堂练习

超时包裹 sleep，测试失败路径；将 select! 改为处理 shutdown 信号。

