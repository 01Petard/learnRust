# 09 · 切片、UTF-8 与内存边界

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l09_slices.rs)

## 原理与使用场景

切片 &[T] 是不拥有元素的连续视图，&str 是 UTF-8 字节切片；借用类型可避免分配。字符串不能用数字索引，因为 Unicode 标量可能跨多个字节；用户看到的字形可能还由多个标量组成。

## Java 对照

Java String 的索引以 UTF-16 code unit 为单位，Rust str.len() 以字节计，两者都不必然等于可见字符数。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l09_slices
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
fn first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}
fn main() {
    let text = String::from("杭州 Rust");
    assert_eq!(first_word(&text), "杭州");
    assert!(text.get(..1).is_none());
    assert_eq!(text.get(..3), Some("杭"));
    println!("{}", first_word(&text));
}
```

## 容易踩的坑

直接 &s[0..1] 对中文可能 panic；使用 get、char_indices 或专用 grapheme 库。切片不能比源值活得更久。

## AI Coding 审查要点

AI 处理中文文本时检查字节偏移是否落在 UTF-8 边界。

## 随堂练习

用 char_indices 获取第一个 Unicode 标量的切片边界。

