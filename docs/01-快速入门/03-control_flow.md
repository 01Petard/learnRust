# 03 · 表达式、分支与循环

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l03_control_flow.rs)

## 原理与使用场景

Rust 强调表达式：if、match、代码块可以产生值；块最后一个无分号表达式是结果，分号将其变成语句。for 默认消费 IntoIterator 的产物，遍历 &values 可借用集合；loop 可以通过 break value 返回结果。

## Java 对照

Java 的三目运算符、switch 表达式与 Rust if/match 相似，但 Rust 的分支类型必须统一。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l03_control_flow
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
fn level(score: u8) -> &'static str {
    match score {
        90..=100 => "优秀",
        60..=89 => "合格",
        0..=59 => "待提高",
        _ => "无效",
    }
}
fn main() {
    let scores = [59, 60, 95, 101];
    for score in scores {
        println!("{score}: {}", level(score));
    }
    let mut counter = 0;
    let n = loop {
        counter += 1;
        if counter == 3 {
            break counter;
        }
    };
    assert_eq!(n, 3);
}
```

## 容易踩的坑

分支一边返回字符串、一边返回数字不会自动转换。不要为消除类型错误随意强转。

## AI Coding 审查要点

让 AI 优先用 match 处理有限状态，减少相同条件的重复判断。

## 随堂练习

把分数区间调整为四档，验证边界 59、60、90。

