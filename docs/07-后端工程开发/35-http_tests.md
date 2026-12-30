# 35 · 鉴权、集成测试与 OpenAPI

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l35_http_tests.rs)

## 原理与使用场景

鉴权需要区分身份验证与权限控制；教学服务用固定服务 Token 展示认证边界，真实系统应接 IAM 并验证 issuer、audience、有效期和权限。Router::oneshot 可在无端口情况下测试 handler。OpenAPI 记录真实路径、状态码、字段和安全方案，不能仅凭注解保证契约一致。

## Java 对照

对应 Sa-Token / Spring Security、MockMvc 和 Swagger；Rust 显式组合 middleware 和 router，测试不必须启动容器。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l35_http_tests
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
    routing::get,
};
use tower::ServiceExt;
fn app() -> Router {
    Router::new().route("/health", get(|| async { StatusCode::NO_CONTENT }))
}
#[tokio::main]
async fn main() {
    let response = app()
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}
#[tokio::test]
async fn unknown_path() {
    assert_eq!(
        app()
            .oneshot(
                Request::builder()
                    .uri("/missing")
                    .body(Body::empty())
                    .unwrap()
            )
            .await
            .unwrap()
            .status(),
        StatusCode::NOT_FOUND
    );
}
```

## 容易踩的坑

不能默认把健康检查暴露敏感信息；不要用演示 token 对公网开放。HTTP 401 和 403 不同。

## AI Coding 审查要点

让 AI 为路由列成功、拒绝、非法输入、未找到和数据库失败测试，避免只测试 happy path。

## 随堂练习

扩展示例为验证错误 token；实战项目中执行数据库冒烟脚本。

