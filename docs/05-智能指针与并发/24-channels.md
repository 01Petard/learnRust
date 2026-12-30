# 24 · 线程、消息传递与有界队列

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l24_channels.rs)

## 原理与使用场景

std::thread::spawn 创建 OS 线程；move 闭包可转移数据。mpsc 通道连接生产者与消费者，sync_channel 有界容量施加背压。所有 sender 被 drop 后，接收端 drain 完毕会结束；join 处理线程异常。

## Java 对照

类似 Java ExecutorService + BlockingQueue，不应为大量短任务无限创建线程。通道可减少共享可变状态。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l24_channels
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
use std::{sync::mpsc, thread};
fn main() {
    let (tx, rx) = mpsc::sync_channel(2);
    let h = thread::spawn(move || {
        for n in 1..=5 {
            tx.send(n).expect("receiver exists");
        }
    });
    let total: i32 = rx.iter().sum();
    h.join().unwrap();
    assert_eq!(total, 15);
}
```

## 容易踩的坑

保留额外 sender 会导致接收迭代永远等待。不能忽略 join 错误。

## AI Coding 审查要点

要求 AI 明确通道容量、关闭条件、失败传播和消费慢时行为。

## 随堂练习

增加两个生产者，确保消费者收到所有结果并终止。

