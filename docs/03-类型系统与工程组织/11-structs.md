# 11 · Struct、impl 与方法接收者

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l11_structs.rs)

## 原理与使用场景

struct 描述字段，impl 描述方法；构造函数是普通关联函数（惯例 new，不是特殊语法）。&self 只读，&mut self 修改，self 消费实例。用私有字段配合受约束的构造函数保持不变量。

## Java 对照

Java record 类似数据型 struct，Java 类的构造函数未必等同于 Rust 的关联函数；Rust 没有类继承。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l11_structs
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
#[derive(Debug)]
struct Model {
    name: String,
    enabled: bool,
}
impl Model {
    fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            enabled: true,
        }
    }
    fn disable(&mut self) {
        self.enabled = false;
    }
    fn name(&self) -> &str {
        &self.name
    }
}
fn main() {
    let mut model = Model::new("embedding");
    model.disable();
    assert!(!model.enabled);
    println!("{}", model.name());
}
```

## 容易踩的坑

对外公开每个字段会绕过构造校验；不应为了模拟 Java Bean 给所有字段生成 getter/setter。

## AI Coding 审查要点

AI 生成 DTO 时检查是否需要拥有 String、是否需要 Clone，避免复制所有 Java 类层次。

## 随堂练习

增加 size 字段与构造校验，确保 size 不能为 0；为 disable 方法补充测试。

