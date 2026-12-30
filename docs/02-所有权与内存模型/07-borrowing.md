# 07 · 共享借用与引用

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l07_borrowing.rs)

## 原理与使用场景

&T 表达共享访问，调用者保留所有权；借用不能比被借用的数据活得更久。函数只读字符串通常接受 &str 而非 &String/String，使字面量、切片和 String 一起工作。

## Java 对照

Java 引用没有显式生命周期；Rust 引用不负责拥有资源，也不是可以随意存入字段的 GC 指针。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l07_borrowing
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
fn length(text: &str) -> usize {
    text.len()
}
fn main() {
    let content = String::from("模型");
    assert_eq!(length(&content), 6);
    assert_eq!(length("abc"), 3);
    println!("{content}");
}
```

## 容易踩的坑

不要默认接受 &String 或 &Vec<T>：通过切片通常能降低调用方约束。

## AI Coding 审查要点

审查 AI 函数签名：输入只读则优先 &[T] / &str，返回值要明确是借用还是拥有。

## 随堂练习

把长度函数扩展到字面量与 String；解释 UTF-8 字节长度和字符数不同。

