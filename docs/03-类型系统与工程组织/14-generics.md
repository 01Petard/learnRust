# 14 · 泛型、约束与关联类型

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l14_generics.rs)

## 原理与使用场景

泛型参数描述一组类型；trait bound 声明实现所需能力。关联类型用于实现者对相关类型的选择，例如 Iterator::Item。Rust 单态化有利于内联，但类型实例过多可能增加编译时间和二进制大小。

## Java 对照

Java 泛型也约束类型，但类型擦除、协变和 Rust 所有权/生命周期机制不同；Rust 约束关注编译时行为。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l14_generics
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
fn largest<T: Ord>(items: &[T]) -> Option<&T> {
    items.iter().max()
}
fn main() {
    assert_eq!(largest(&[1, 4, 2]), Some(&4));
    assert_eq!(largest(&["a", "b"]), Some(&"b"));
    assert_eq!(largest::<u32>(&[]), None);
}
```

## 容易踩的坑

比较浮点数据时只有 PartialOrd，NaN 没有正常全序；不能假设每个 T 都 Ord。

## AI Coding 审查要点

要求 AI 仅添加代码需要的约束（例如 Ord 而非 Clone + Debug + Send + Sync 全套）。

## 随堂练习

实现支持 Ord 的泛型 min 函数，并测试空集合。

