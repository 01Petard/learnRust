# 10 · 生命周期参数与返回引用

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l10_lifetimes.rs)

## 原理与使用场景

生命周期参数描述引用之间必须满足的有效期关系，不延长实际对象寿命。只有一个输入引用时编译器常能自动推导返回生命周期；多输入引用返回其一时需要明确关系。

## Java 对照

Java GC 允许返回局部对象引用；Rust 不能返回指向局部 String 的 &str，但可以返回拥有所有权的 String。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l10_lifetimes
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}
fn main() {
    let a = String::from("gateway");
    let b = String::from("api");
    let result = longest(&a, &b);
    assert_eq!(result, "gateway");
}
```

## 容易踩的坑

fn bad() -> &'static str { let s = String::from("x"); &s } 无法成立；不要为了编译给所有引用标 'static。

## AI Coding 审查要点

要求 AI 先用自然语言写明返回引用可能来自哪个参数；只有确实需要拥有数据才分配。

## 随堂练习

编写 longest，并解释为何短作用域中的参数限制返回引用使用位置。

