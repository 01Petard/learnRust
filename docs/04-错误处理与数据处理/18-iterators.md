# 18 · Iterator、闭包与集合转换

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l18_iterators.rs)

## 原理与使用场景

iter 借用元素、iter_mut 独占借用、into_iter 消费集合（具体项类型由集合决定）；适配器 map/filter 通常惰性，collect/sum 等消费迭代器。闭包按实际使用捕获，Fn、FnMut、FnOnce 描述可调用方式。

## Java 对照

Java Stream 的中间操作也惰性；Rust 迭代器通常静态分发并可避免装箱。Iterator 不能直接等价并行 Stream。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l18_iterators
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
use std::collections::BTreeMap;
fn main() {
    let authors = ["alice", "bob", "alice"];
    let mut counts = BTreeMap::new();
    for author in authors {
        *counts.entry(author).or_insert(0) += 1;
    }
    let frequent: Vec<_> = counts
        .iter()
        .filter(|(_, n)| **n > 1)
        .map(|(name, _)| *name)
        .collect();
    assert_eq!(frequent, vec!["alice"]);
    println!("{counts:?}");
}
```

## 容易踩的坑

过滤器接收引用，into_iter 后原非 Copy 集合不能使用。不要为了链式写法增加临时集合。

## AI Coding 审查要点

AI 写长链时检查短路、所有权和复杂度，业务难读时用朴素 for。

## 随堂练习

按作者聚合提交次数，使用 HashMap::entry；测试重复作者。

