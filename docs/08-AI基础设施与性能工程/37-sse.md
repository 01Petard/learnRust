# 37 · SSE 流式响应与结束语义

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l37_sse.rs)

## 原理与使用场景

SSE 使用 text/event-stream，以空行分隔事件；一个 TCP/HTTP chunk 不必等于一个 SSE event，UTF-8 字符也可能跨 chunk。代理若不修改事件内容，可以直接转发字节流，避免错误地按 chunk 解析 JSON。客户端断开后丢弃流并释放并发许可。

## Java 对照

相当于 Spring MVC SseEmitter / WebFlux Flux，但背压、取消与错误是显式的。流式错误发生在 headers 发出后，不能再改 HTTP status。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l37_sse
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
use axum::response::sse::Event;
fn main() {
    let _event = Event::default().data("partial token");
    let _done = Event::default().data("[DONE]");
    println!("SSE frame example: data: partial token\n\ndata: [DONE]\n\n");
}
```

## 容易踩的坑

不能对流执行 .text() 再返回（失去实时性）；不要在每个 chunk 中强制 UTF-8 解码；[DONE] 不是普遍 SSE 标准，是某些 API 的约定。

## AI Coding 审查要点

让 AI 测试拆分事件、上游失败、取消和 permit 生命周期。

## 随堂练习

修改本例为多个 event 并用 curl -N 对项目 mock 观察。

