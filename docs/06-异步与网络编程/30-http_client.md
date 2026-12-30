# 30 · TCP、HTTP 与连接复用

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l30_http_client.rs)

## 原理与使用场景

TCP 是字节流，无业务消息边界；HTTP 在其上定义报文语义，HTTP/2 等传输又有所不同。复用 reqwest::Client 获得连接池；请求头、响应体、状态码和超时应分别处理。下面使用本机临时 HTTP 服务，避免公网依赖。

## Java 对照

类似 Java HttpClient/OkHttpClient 应作为长生命周期对象，而非每次 new。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l30_http_client
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
use axum::{Router, routing::get};
use std::time::Duration;
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    let server = tokio::spawn(async move {
        axum::serve(
            listener,
            Router::new().route("/health", get(|| async { "ok" })),
        )
        .await
        .unwrap();
    });
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(2))
        .build()?;
    let body = client
        .get(format!("http://{address}/health"))
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    assert_eq!(body, "ok");
    server.abort();
    Ok(())
}
```

## 容易踩的坑

成功拿到 Response 不代表业务成功；error_for_status 处理 HTTP 错误。大响应不要无界收集。

## AI Coding 审查要点

AI 实现 HTTP 代理时检查 URL 来源、超时、重定向、body 大小及密钥泄露。

## 随堂练习

在本地服务中添加 404 路由，确认 error_for_status 失败。

