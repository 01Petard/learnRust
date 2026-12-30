# 13 · Trait、静态分发与动态分发

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l13_traits.rs)

## 原理与使用场景

trait 描述行为约束，可为类型实现。泛型 impl Trait 通常使用静态分发；&dyn Trait 通过动态分发支持运行时选择不同实现，需满足 dyn compatibility（例如不能随意暴露泛型方法）。动态分发不意味着一定堆分配，Box<dyn Trait> 才拥有堆对象。

## Java 对照

Java interface 配合对象引用通常动态分发；Java 泛型多依赖擦除，而 Rust 泛型常单态化生成具体代码。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l13_traits
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
trait Scorer {
    fn score(&self, n: u32) -> u32;
}
struct Double;
impl Scorer for Double {
    fn score(&self, n: u32) -> u32 {
        n.saturating_mul(2)
    }
}
fn static_score(s: &impl Scorer) -> u32 {
    s.score(3)
}
fn dynamic_score(s: &dyn Scorer) -> u32 {
    s.score(3)
}
fn main() {
    assert_eq!(static_score(&Double), dynamic_score(&Double));
}
```

## 容易踩的坑

不要在所有函数上套 trait；仅当存在真实复用、可测试替换或多个实现才提取。

## AI Coding 审查要点

让 AI 给出具体变化点再引入 trait，并解释为何选 impl、泛型或 dyn。

## 随堂练习

增加另一种评分器，比较静态和动态调用。

