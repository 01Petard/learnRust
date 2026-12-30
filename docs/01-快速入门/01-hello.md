# 01 · Rustup、Cargo 与构建流程

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l01_hello.rs)

## 原理与使用场景

Rustup 管理工具链，Cargo 负责依赖、构建、测试和发布。Edition 是源码兼容性的选择，不是编译器版本。Cargo.toml 声明依赖范围，Cargo.lock 锁定实际解析结果；应用应提交 lock 文件。先 cargo check 快速检查，再 cargo run 调试；release 构建才适合测性能。

## Java 对照

rustup 类似 SDKMAN，Cargo 同时承担 Maven/Gradle、测试运行器的职责。Rust 的 crate 是编译单位；package 可以包含多个 crate。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l01_hello
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
fn main() {
    let language = "Rust";
    println!("Hello, {language}!");
}
```

## 容易踩的坑

不能把 cargo check 等同于完整链接或测试；debug 与 release 性能差异很大。

## AI Coding 审查要点

先让 AI 执行 cargo check，并保留完整诊断；不能建议把所有 lint 关掉。

## 随堂练习

把问候参数改为自己的名字；用 cargo check --examples 检查所有示例。

