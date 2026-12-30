# 15 · Crate、模块与可见性

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l15_modules.rs)

## 原理与使用场景

package 是 Cargo 管理单位，可含 library/bin crate；mod 定义模块，use 导入路径，不自动创建模块。pub(crate) 仅对当前 crate 开放。大型应用按业务职责组织模块，不照搬 Java controller/service/impl 的包数量。

## Java 对照

Java package 默认包级可见性；Rust mod 是树状，默认项私有，可通过 pub、pub(super)、pub(crate) 限制。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l15_modules
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
mod model {
    pub(crate) struct Model {
        name: String,
    }
    impl Model {
        pub(crate) fn new(name: &str) -> Self {
            Self { name: name.into() }
        }
        pub(crate) fn name(&self) -> &str {
            &self.name
        }
    }
}
fn main() {
    let model = model::Model::new("rerank");
    println!("{}", model.name());
}
```

## 容易踩的坑

把所有模块设 pub 会扩大维护接口；先用最小可见性。use 不是 include。

## AI Coding 审查要点

要求 AI 遵循现有模块树，禁止为了三行逻辑新增 Manager 或 Provider。

## 随堂练习

将 model 模块移至 examples/modules/model.rs，使用 #[path = "modules/model.rs"] mod model;，理解 mod 与路径。

