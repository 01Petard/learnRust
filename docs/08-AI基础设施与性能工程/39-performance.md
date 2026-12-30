# 39 · 性能分析、分配与基准

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l39_performance.rs)

## 原理与使用场景

先定义负载和指标：吞吐、P50/P95/P99、内存、错误率。release 模式、预热和重复样本是基本条件；微基准使用 black_box 防止部分优化。分配次数、锁竞争和算法复杂度通常比语言标签更重要。

## Java 对照

Java 有 JMH/JFR；Rust 可用 Criterion、perf、flamegraph 等。Rust 无 GC 并不代表无内存分配或无延迟抖动。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l39_performance
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
use std::{hint::black_box, time::Instant};
fn main() {
    let nums: Vec<u64> = (0..100_000).collect();
    let start = Instant::now();
    let sum: u64 = black_box(&nums).iter().copied().sum();
    black_box(sum);
    println!("elapsed={:?}, sum={sum}", start.elapsed());
    assert_eq!(sum, 4_999_950_000);
}
```

## 容易踩的坑

不要用 debug Rust 对比预热后的 Java，也不要从单次墙钟计时宣称加速倍数。I/O 和模型时间常是主瓶颈。

## AI Coding 审查要点

让 AI 在改优化前给出证据：profile 或基准、输入范围和回归检测，不为性能盲目 unsafe。

## 随堂练习

用 --release 重复运行示例；比较无需 collect 的 sum 与先 collect，记录样本但不要预设胜者。

