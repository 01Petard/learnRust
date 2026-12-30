# 16 · Option、组合器与缺失值

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l16_option.rs)

## 原理与使用场景

Option<T> 是 Some(T) / None，表达可能缺失的合法值。map 转换内部值，and_then 串联另一个 Option，unwrap_or_else 惰性计算缺省；ok_or_else 将缺失映射到错误。区别空集合、空字符串和不存在。

## Java 对照

类似 Java Optional，但 Option 可用于任意位置且受模式匹配约束，通常没有额外空引用语义。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l16_option
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
fn normalize(s: Option<&str>) -> Option<&str> {
    s.map(str::trim).filter(|s| !s.is_empty())
}
fn main() {
    assert_eq!(normalize(Some("  data ")), Some("data"));
    assert_eq!(normalize(Some(" ")), None);
    assert_eq!(normalize(None), None);
    println!("{}", normalize(None).unwrap_or("default"));
}
```

## 容易踩的坑

unwrap 会 panic；unwrap_or 的默认值是提前计算的。不要用默认值隐藏数据缺失或配置错误。

## AI Coding 审查要点

让 AI 明确 None 是正常分支还是错误，特别是鉴权和关键配置。

## 随堂练习

找出列表第一个非空字符串并返回长度；测试空列表。

