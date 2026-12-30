# 06 · Move、Copy、Clone 与 Drop

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l06_move_copy.rs)

## 原理与使用场景

变量绑定资源所有权，值移动后原绑定不可再使用（Copy 类型例外）。String 的缓冲区位于堆上，移动通常转移管理权而非深拷贝；作用域结束时 Drop 清理资源。Clone 由类型实现定义，String clone 会复制缓冲区，Arc clone 只增加共享计数。

## Java 对照

Java 赋值通常复制对象引用且 GC 最终回收；Rust 移动不等于 Java 的引用赋值，也不是每次都复制堆数据。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l06_move_copy
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
fn main() {
    let a = String::from("payload");
    let b = a;
    // println!("{a}"); // 故意失败：复制到临时文件后观察 E0382。
    let x = 7;
    let y = x;
    assert_eq!(x, y);
    let c = b.clone();
    println!("{b} {c}");
}
```

## 容易踩的坑

错误案例：let a = String::from("x"); let b = a; println!("{a}"); // E0382。要复用先判断是否借用、转移或确实需要副本。

## AI Coding 审查要点

禁止用 clone() 无脑修复 E0382；先画出函数间的所有权流。

## 随堂练习

去掉下面注释标记并观察诊断；再用借用修正。

