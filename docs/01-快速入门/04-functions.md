# 04 · 函数、参数和测试

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l04_functions.rs)

## 原理与使用场景

函数参数与返回值需要显式类型；表达式尾部无分号用于返回，return 可提前终止。单元测试使用 #[test]，断言失败会使测试失败。小函数只有在表达独立职责、可复用或可测试时才值得提取。

## Java 对照

Java 方法与 Rust fn 类似；Rust 支持自由函数，不必套一层 Util 类。没有传统重载，通常用明确名称或不同类型接口。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l04_functions
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
fn total_cents(price: u64, count: u64) -> Option<u64> {
    price.checked_mul(count)
}
fn main() {
    println!("{:?}", total_cents(1999, 3));
}
#[test]
fn overflow() {
    assert_eq!(total_cents(u64::MAX, 2), None);
    assert_eq!(total_cents(1999, 3), Some(5997));
}
```

## 容易踩的坑

不要用 panic 处理普通输入；内部确定不变量可以用 assert!，外部输入使用 Result。

## AI Coding 审查要点

为 AI 提供函数契约和反例，再让它实现，优先校验输入与溢出。

## 随堂练习

增加一个 checked_sub 函数以及下溢测试。

