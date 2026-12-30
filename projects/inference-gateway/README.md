# 项目四：Inference Gateway — AI 模型推理网关

Axum + Tokio + Reqwest + SSE + MCP stdio。目标是构建可审查的模型统一访问边界，而非实现完整 OpenAI SDK。

```text
Client       Gateway                     Trusted upstream
  |  ->  Bearer auth / JSON limit  ->  model routing
  |          | try_acquire (429)         | POST /chat/completions
  |          | metrics                   |
  |  <- JSON body <= 2MiB / streaming bytes <- SSE
  |                    permit held until body ends/drops
MCP host -> gateway-mcp (stdio) -> authenticated GET /stats
```

## 1. 本地 mock — 不需要真实模型账号

终端 A（仓库根目录）：

```bash
cargo run --locked -p inference-gateway --bin mock-upstream
```

终端 B：

```bash
export API_TOKEN='local-only-demo-token'
export MAX_CONCURRENCY=2
export MODEL_ROUTES_JSON='{"chat-small":{"endpoint":"http://127.0.0.1:3003/v1/chat/completions","upstream_model":"mock-small"},"chat-large":{"endpoint":"http://127.0.0.1:3003/v1/chat/completions","upstream_model":"mock-large"}}'
cargo run --locked -p inference-gateway --bin inference-gateway
```

终端 C：

```bash
export API_TOKEN='local-only-demo-token'
curl -fsS http://127.0.0.1:3002/health
curl -fsS -H "Authorization: Bearer $API_TOKEN" http://127.0.0.1:3002/v1/models
curl -fsS -H "Authorization: Bearer $API_TOKEN" -H 'Content-Type: application/json' \
 -d '{"model":"chat-small","messages":[{"role":"user","content":"hello"}]}' \
 http://127.0.0.1:3002/v1/chat/completions
curl -N -fsS -H "Authorization: Bearer $API_TOKEN" -H 'Content-Type: application/json' \
 -d '{"model":"chat-large","messages":[{"role":"user","content":"hello"}],"stream":true}' \
 http://127.0.0.1:3002/v1/chat/completions
curl -fsS -H "Authorization: Bearer $API_TOKEN" http://127.0.0.1:3002/stats
```

Mock 非流式返回 "Hello from Rust!"；流式发送多个事件及 [DONE]，仅用于验证路由/SSE，不会调用 AI 或计算真实 token。网关保留上游返回的 model 名称（不是入口 alias）；不解析或重写 SSE 事件。REST 路由只支持 /v1/models、/v1/chat/completions；不支持 responses、embedding、images 等端点。

## 2. 接入受信任上游（可选）

在当前终端安全地设置实际 API key（不要写入文件），把 route endpoint 更换为经过验证的 HTTPS Chat Completions 完整 URL，upstream_model 改为该提供商支持的模型 ID。配置中只记录环境变量名，例如：

```json
{
  "chat-small": {
    "endpoint": "https://provider.example/v1/chat/completions",
    "upstream_model": "provider-model-id",
    "api_key_env": "UPSTREAM_API_KEY"
  }
}
```

以上域名和模型是占位符，不是实际服务。网关使用 Bearer auth 请求上游，不支持其他供应商鉴权方式。只对受信任配置发起请求（客户端不能指定上游地址）；不进行 HTTP 重定向。默认连接超时 5 秒，总请求预算 120 秒（包括流读取），请求体限制 1 MiB；非流式响应 2 MiB，流有时间预算但没有累计字节限制。并发许可立即尝试，不排队；过载返回 429。未知模型返回 404。上游 429 保留 429，其他无效响应一般映射到 502，建立请求超时返回 504；headers 已发送后的流失败终止 body，无法重新设置状态码。

统计字段是进程内近似独立原子计数，不是一致快照，不是计费数据：
- accepted：已获网关许可并开始代理的请求。
- rejected_busy：无许可时的拒绝。
- completed：非流式 JSON 成功获取或 SSE 上游 body 到 EOF；不保证模型业务成功或包含 [DONE]。
- upstream_failures：已分类的发送/状态/解析/流读取失败。
- available_permits：当前许可余量。客户端中途取消后的请求通常不计 completed，故计数不要求恒等。重启清零。

## 3. MCP 只读工具

`gateway-mcp` 是教学用 MCP stdio server，支持协议 2025-11-25 的 initialize、initialized notification、ping、tools/list、tools/call 子集。stdout 只写逐行 JSON-RPC，stdin 读消息，未实现 resources、prompts、HTTP transport、完整验证/取消等。真实 Agent 生产接入建议选维护中的 MCP SDK。

网关启动后，可运行：

```bash
export API_TOKEN='local-only-demo-token'
export GATEWAY_URL='http://127.0.0.1:3002'
cargo build --locked -p inference-gateway --bin gateway-mcp
target/debug/gateway-mcp <<'JSON'
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"manual","version":"0.1"}}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/list"}
{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"gateway_stats","arguments":{}}}
JSON
```

预期三条 JSON-RPC 响应（notification 无响应），最后包含网关 counters 的 text content。该工具只读，不能调用任意 URL、shell 或模型接口。Agent 配置需按实际客户端的 stdio server 规范，设置绝对 binary path 及 GATEWAY_URL/API_TOKEN 环境变量；不要把真实 token 写入共享配置。

## 4. 学习路径与验证

1. 编写可信路由表与校验，使用 serde_json::Value 承接上游兼容字段。
2. 复用 Client，处理非流式受限 JSON、SSE content-type。
3. Semaphore 许可直到 body 暂停/结束/丢弃；通过测试验证 429 与释放。
4. 添加 stats/trace、认证中间件和 MCP stdio 适配器。
5. 实际跑 mock，观察每个 event 而非等完整输出。

```bash
cargo test --locked -p inference-gateway
# 自动化 subprocess + HTTP + MCP 冒烟，使用本地 3002/3003：
bash scripts/smoke-gateway.sh
```

## 生产边界与进阶

示例仅用于本机可信流量，固定 bearer token 不是完整用户认证。上游额外参数目前透传，需要按模型白名单校验（如 max_tokens、tools、媒体大小），避免消耗过大或越权。真实网关可能需请求 ID、模型限额、租户限流、可观测采样、取消传播、SSE idle timeout、用量计费与一致日志、更细致的 HTTP 错误映射。不可将 prompt、token、未过滤的上游错误输出到日志。没有真实厂商账号时不要宣称已验证供应商兼容性。
