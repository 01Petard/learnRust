# 项目二：HTTP Probe — 有界并发探测器

技术：Tokio、Reqwest、futures-util、Clap。对用户指定的 URL 发出 HEAD 请求，仅测 HTTP 状态/头部响应，不下载完整 body。支持有限重试、每次超时、并发上限以及 JSON 报告。使用授权的 URL；不要扫描未经允许的服务。

## 使用

```bash
cargo run --locked -p http-probe -- \
  --concurrency 8 --timeout-secs 3 --retries 1 \
  https://example.com https://www.rust-lang.org
```

输出数组以完成顺序排列（非 URL 输入顺序），每条包括 URL、状态、累计耗时（含重试退避）、尝试次数与错误；stderr 输出成功计数。HTTP 2xx 视作成功，3xx 不 follow 重定向，404/405 失败但不重试；5xx / 429、连接错误、超时有限重试。退避为固定线性 100ms × attempt，未实现 Retry-After、指数抖动或全局 deadline。对只支持 GET 的服务，HEAD 可能返回 405。CLI 的 URL 输出包含原始 URL，请勿传签名链接、查询参数密钥或含敏感信息的地址。

## 分层与设计

```text
输入 URL -> 参数校验 -> stream::iter -> buffer_unordered(N)
                                 └─ 每个 probe: HEAD -> status -> retry?
                                                       └─ Probe report
```

- reqwest::Client 复用连接池；每次 probe clone 的是客户端句柄，不是新池。
- buffer_unordered 仅在途 N 个 future，避免一次 spawn 全量请求。
- 不对不幂等方法自动重试；本例 HEAD 可以重试，但仍要尊重服务负载。
- 超时是单次请求预算，不是整个命令的绝对时间上限。
- CLI 不是公网接口。若服务化必须重新设计 SSRF、DNS 重绑定、授权和总体限流等控制。

## 验证

```bash
cargo test --locked -p http-probe
# 使用临时端口的 Axum mock；测试 503 -> 200 的重试与次数。
```

独立运行本地 mock：

```bash
# 终端 A
python3 -m http.server 8765 --bind 127.0.0.1
# 终端 B，404 取决于本机当前路径：
cargo run --locked -p http-probe -- --concurrency 2 --retries 0 \
  http://127.0.0.1:8765/ http://127.0.0.1:8765/missing-demo-file
```

## 进阶任务

1. 保持输入顺序：每个 URL 附带 index，最终排序，或使用 buffered。
2. 加 p50/p95 耗时：明确重试总时间与单次延迟的不同含义。
3. 加全局超时、抖动退避、Retry-After、速率限制；加入确定性的 tokio 测试。
4. AI 审查重点：避免持锁请求、无界任务、无限重试、忽略状态。
