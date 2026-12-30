# 38 · MCP、JSON-RPC 与工具安全

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l38_mcp_message.rs)

## 原理与使用场景

MCP 定义 host/client/server 间的工具、资源和提示等协议能力；工具发现 tools/list，工具调用 tools/call。stdio transport 使用逐行 JSON-RPC 消息，stdout 只用于协议数据；初始化协商协议版本，再处理工具请求。工具结果错误与 JSON-RPC 协议错误要区分。

## Java 对照

与 Java MCP Server 概念相似；MCP 不是把任意 REST 接口暴露给模型，工具应满足最小权限和明确输入约束。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l38_mcp_message
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
use serde_json::json;
fn main() {
    let request = json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"gateway_stats","arguments":{}}});
    let wire = serde_json::to_string(&request).unwrap();
    assert!(!wire.contains('\n'));
    println!("{wire}");
}
```

## 容易踩的坑

不要从模型参数执行任意 shell、文件路径、URL 或 SQL；不能把收到的 Token 放进工具返回值。

## AI Coding 审查要点

AI 编写 MCP tool 时先列工具 schema、权限、边界测试和失败语义。项目的 MCP 适配器是受限教学子集，不是通用 SDK。

## 随堂练习

运行网关与 gateway-mcp，按项目 README 发送 initialize、tools/list、tools/call。

