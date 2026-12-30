# 08 · 可变借用与非词法生命周期

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l08_mutable_borrow.rs)

## 原理与使用场景

&mut T 表达独占访问，同一数据不能在它有效期间同时出现冲突的共享或独占借用。借用检查基于使用位置而非简单按照大括号结束；多个不重叠的字段可分别借用。

## Java 对照

Java 对象可以同时存在多个可变引用，线程安全靠锁或约定；Rust 独占借用同时对单线程别名和线程安全有帮助。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l08_mutable_borrow
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
fn append_suffix(text: &mut String) {
    text.push_str("-ready");
}
fn main() {
    let mut value = String::from("model");
    append_suffix(&mut value);
    let shared = &value;
    println!("{shared}");
    // shared 最后一次使用后，可以再次独占借用。
    value.push('!');
    assert_eq!(value, "model-ready!");
}
```

## 容易踩的坑

let r = &mut v; let s = &mut v; println!("{r:?} {s:?}"); 会失败。r 最后一次使用后再创建 s 通常可行。

## AI Coding 审查要点

不要为了绕过借用检查全局 Arc<Mutex<_>>；先缩短借用范围或调整操作顺序。

## 随堂练习

使用 split_at_mut 将数组分为两个不重叠切片，同时修改。

