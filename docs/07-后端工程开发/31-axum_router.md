# 31 · Axum Router、Extractor 与 JSON

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l31_axum_router.rs)

## 原理与使用场景

Router 把路径与 HTTP 方法连接到 handler；Path、Query、State 从请求部件中抽取，Json 消费 body，应放在 handler 参数最后。响应通过 IntoResponse 统一转换；路由在 axum 0.8 使用 {id} 而非旧版 :id。

## Java 对照

对应 Spring MVC 的 @RestController、@PathVariable、@RequestBody；没有运行时自动扫描，路由显式注册。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l31_axum_router
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
use axum::{Json, Router, body::Body, extract::Path, http::Request, routing::get};
use serde_json::{Value, json};
use tower::ServiceExt;
async fn model(Path(id): Path<u32>) -> Json<Value> {
    Json(json!({"id": id}))
}
#[tokio::main]
async fn main() {
    let app = Router::new().route("/models/{id}", get(model));
    let response = app
        .oneshot(
            Request::builder()
                .uri("/models/7")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
}
```

## 容易踩的坑

不同版本路由语法不兼容；不要混用 0.6/0.7 的示例。错误的 Extractor 顺序导致 handler trait 不满足。

## AI Coding 审查要点

让 AI 先对照 Cargo.lock 和 docs.rs 对应版本，再生成 handler。

## 随堂练习

为路由增加查询参数，验证非法 ID 会得到 400。

