# 12 · Enum、模式匹配与状态机

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l12_enums.rs)

## 原理与使用场景

enum 变体可以携带不同类型的数据，match 要求穷尽分支。用它表达任务排队、运行、成功、失败，而不是多个互相矛盾的 bool 和可空字段。可用 if let 处理单一状态。

## Java 对照

Java enum 适合固定集合；带数据的 Rust enum 更像 sealed interface + records。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l12_enums
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
#[derive(Debug)]
enum Job {
    Queued,
    Running { worker: u32 },
    Done(u64),
    Failed(String),
}
fn describe(job: &Job) -> String {
    match job {
        Job::Queued => "queued".into(),
        Job::Running { worker } => format!("worker={worker}"),
        Job::Done(ms) => format!("done in {ms}ms"),
        Job::Failed(reason) => format!("failed: {reason}"),
    }
}
fn main() {
    for job in [
        Job::Queued,
        Job::Running { worker: 1 },
        Job::Done(50),
        Job::Failed("timeout".into()),
    ] {
        println!("{}", describe(&job));
    }
}
```

## 容易踩的坑

使用通配 _ 可能让新增变体静默落入默认分支；业务状态机优先穷尽匹配。

## AI Coding 审查要点

要求 AI 写出允许的状态转换，测试非法转换。不要让失败任务同时有成功结果。

## 随堂练习

把状态转换限制为 Queued -> Running -> Done/Failed，并验证重复 finish。

