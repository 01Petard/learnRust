# 27 · 任务生成、JoinHandle 与 'static

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l27_spawn.rs)

## 原理与使用场景

tokio::spawn 把 future 交给调度器，默认要求 Send + 'static；'static 通常意味着 future 拥有所需数据或借用静态数据，不代表永不释放。JoinHandle drop 通常分离任务，而非取消；abort 后还应 await 获取取消结果。

## Java 对照

类似 ExecutorService submit 返回 Future，但 Rust JoinHandle 的分离、取消与 panic 表达不同。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l27_spawn
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
#[tokio::main]
async fn main() {
    let name = String::from("worker");
    let handle = tokio::spawn(async move { format!("{name}-done") });
    assert_eq!(handle.await.unwrap(), "worker-done");
    let pending = tokio::spawn(std::future::pending::<()>());
    pending.abort();
    assert!(pending.await.unwrap_err().is_cancelled());
}
```

## 容易踩的坑

用 move 捕获需要拥有的数据，clone Arc 不等于深拷贝；丢弃 handle 不能代表任务停止。

## AI Coding 审查要点

AI 启动后台任务时检查关闭、超时、异常与数据所有权。

## 随堂练习

创建永远等待的任务，abort 后 await 验证取消。

