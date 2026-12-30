# 02 · 变量、类型与数值边界

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l02_bindings.rs)

## 原理与使用场景

let 默认不可变；mut 允许重新赋值，shadowing 则创建新的绑定（可改变类型）。整数有明确位宽，usize 适合索引，不能把数据库 ID 一律设为 usize。生产代码对不可信输入使用 checked_add、try_from 等显式处理边界。浮点数不能精确表示任意十进制小数，金额用最小货币单位或十进制定点库。

## Java 对照

Java final 接近不可变绑定，但 final 对象引用不阻止修改对象。Rust 的 mut 同时影响通过该绑定对值的可变访问。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l02_bindings
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
fn main() {
    let port = "8080";
    let port: u16 = port.parse().expect("固定示例端口合法");
    let mut count = 0_u32;
    count += 1;
    assert_eq!(count.checked_add(u32::MAX), None);
    assert!(u16::try_from(65536_u32).is_err());
    println!("port={port}, count={count}");
}
```

## 容易踩的坑

as 转型可能截断，整数溢出 debug 通常 panic、release 默认 wrapping；不能依赖构建模式产生的行为。

## AI Coding 审查要点

审查 AI 的 as、unwrap、金额 f64；要求边界测试。

## 随堂练习

将端口从 u32 转到 u16，测试 65535 和 65536。

