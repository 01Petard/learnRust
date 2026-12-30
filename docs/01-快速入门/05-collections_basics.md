# 05 · 元组、数组与 Vec

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l05_collections_basics.rs)

## 原理与使用场景

元组允许异构字段；数组长度编译期确定；Vec<T> 是可增长连续集合，运行时持有指针、长度、容量（不要依赖布局字段顺序）。get 返回 Option，比直接下标更适合外部索引。

## Java 对照

数组与 Java 数组相近；Vec 更近似 ArrayList 但通常不需要装箱数值，元素连续存储。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l05_collections_basics
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
fn main() {
    let point = (120.1_f64, 30.2_f64);
    let mut ids = vec![1, 2];
    ids.push(3);
    match ids.get(2) {
        Some(id) => println!("{id}, point={point:?}"),
        None => println!("missing"),
    }
}
```

## 容易踩的坑

扩容可能移动缓冲区，所以持有切片后不能同时 push。索引 [] 越界会 panic。

## AI Coding 审查要点

询问 AI 是否需要 Vec、固定数组或切片，避免无意义收集成 Vec。

## 随堂练习

实现读取第三个元素，不存在则打印缺失；尝试空 Vec。

