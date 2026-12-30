# 36 · 模型路由与 OpenAI 兼容边界

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l36_model_routing.rs)

## 原理与使用场景

网关将公开模型 ID 映射到受信任的上游模型与 URL，调用方不能自行决定上游 URL 或注入认证头。请求 DTO 与上游兼容字段应有明确策略，HTTP 错误需要转换。OpenAI 兼容通常只表示某个 API 子集，不能宣称兼容全部端点。

## Java 对照

Java Spring AI 的 ChatModel/ChatClient 常隐藏 provider 细节；网关更接近统一协议代理，需要管连接、流和错误。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l36_model_routing
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
use std::collections::BTreeMap;
fn main() {
    let routes = BTreeMap::from([
        ("chat-small", "provider-a-model"),
        ("chat-large", "provider-b-model"),
    ]);
    assert_eq!(routes.get("chat-small"), Some(&"provider-a-model"));
    assert!(!routes.contains_key("unknown"));
    for (alias, upstream) in routes {
        println!("{alias} -> {upstream}");
    }
}
```

## 容易踩的坑

不同模型对参数和工具调用的支持不同；路由表不要接受任意 URL。日志应记录 model ID、请求 ID 而不是 prompt。

## AI Coding 审查要点

让 AI 先写路由配置和未找到行为，再实现代理；禁止把用户传入的 base_url 直接请求。

## 随堂练习

增加第二个模型路由，测试未知模型拒绝。

