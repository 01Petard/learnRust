# 19 · Serde 与 JSON DTO

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l19_serde_json.rs)

## 原理与使用场景

Serde 是序列化框架，serde_json 提供 JSON 实现；derive 生成序列化/反序列化逻辑。rename、default、skip_serializing 等属性改变契约。序列化协议应独立于 ORM 或内部配置类型。

## Java 对照

像 Jackson 的 ObjectMapper + 注解，但 Rust 的类型要求在编译期明确；陌生 JSON 可先使用 serde_json::Value。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l19_serde_json
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
use serde::{Deserialize, Serialize};
#[derive(Deserialize, Serialize, Debug)]
struct ModelReq {
    name: String,
    #[serde(default)]
    enabled: bool,
}
fn main() -> serde_json::Result<()> {
    let model: ModelReq = serde_json::from_str(r#"{"name":"model-a"}"#)?;
    assert!(!model.enabled);
    assert!(serde_json::from_str::<ModelReq>("{}").is_err());
    println!("{}", serde_json::to_string(&model)?);
    Ok(())
}
```

## 容易踩的坑

默认字段不应掩盖关键缺失；使用 deny_unknown_fields 需要考虑向前兼容。不要把密码字段直接序列化为响应。

## AI Coding 审查要点

AI 生成 Req/Resp 时要求样例 JSON 与负向测试，并确认字段命名策略。

## 随堂练习

尝试缺少 name 的 JSON，确认报错；将 enabled 改为默认 true 的独立函数。

