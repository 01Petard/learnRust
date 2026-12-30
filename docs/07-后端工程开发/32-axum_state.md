# 32 · 应用 State、校验和统一错误

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l32_axum_state.rs)

## 原理与使用场景

State 持有跨请求共享的配置、连接池等；可克隆轻量句柄，不应放某一请求的用户身份。请求体校验后返回显式 HTTP 状态码，内部错误只暴露通用信息。

## Java 对照

类似注入 singleton Bean，但 Rust 通过类型显式传递。ResponseEntity/ExceptionHandler 类似 IntoResponse 的目标。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l32_axum_state
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
use axum::{
    Json, Router,
    body::Body,
    extract::State,
    http::{Request, StatusCode},
    routing::post,
};
use serde::Deserialize;
use tower::ServiceExt;
#[derive(Clone)]
struct AppState {
    max_len: usize,
}
#[derive(Deserialize)]
struct Req {
    name: String,
}
async fn create(State(s): State<AppState>, Json(req): Json<Req>) -> Result<StatusCode, StatusCode> {
    if req.name.trim().is_empty() || req.name.chars().count() > s.max_len {
        return Err(StatusCode::BAD_REQUEST);
    }
    Ok(StatusCode::CREATED)
}
#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/models", post(create))
        .with_state(AppState { max_len: 20 });
    let request = Request::builder()
        .method("POST")
        .uri("/models")
        .header("content-type", "application/json")
        .body(Body::from(r#"{"name":""}"#))
        .unwrap();
    assert_eq!(
        app.oneshot(request).await.unwrap().status(),
        StatusCode::BAD_REQUEST
    );
}
```

## 容易踩的坑

不要返回数据库连接串、密码、Token 或内部 SQL。JSON 解析拒绝与业务校验属于不同层。

## AI Coding 审查要点

让 AI 区分 HTTP 400/401/404/409/500，禁止直接把 DB error.to_string() 发给客户端。

## 随堂练习

增加空名称校验以及非法 JSON 请求测试。

