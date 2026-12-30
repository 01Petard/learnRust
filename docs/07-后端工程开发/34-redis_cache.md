# 34 · Redis、配置与日志

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l34_redis_cache.rs)

## 原理与使用场景

配置来自环境变量或文件，启动时校验；secret 不写代码或日志。Redis 适合缓存/短期状态，设置 TTL；缓存未命中可回源，缓存失败需定义降级规则。tracing 记录结构化字段。

## Java 对照

Redis 客户端类似 Spring Data Redis/Lettuce；Tracing 类似 SLF4J 加结构化 span，但上下文传播需明确。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l34_redis_cache
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
use redis::AsyncCommands;
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt().with_env_filter("info").init();
    let Ok(url) = std::env::var("REDIS_URL") else {
        tracing::info!("未配置 REDIS_URL：跳过外部缓存演示");
        return Ok(());
    };
    let client = redis::Client::open(url).map_err(|_| "Redis 配置错误")?;
    let mut conn = client
        .get_multiplexed_async_connection()
        .await
        .map_err(|_| "Redis 连接失败")?;
    let _: () = conn.set_ex("rust-learning:demo", "ready", 10).await?;
    let result: Option<String> = conn.get("rust-learning:demo").await?;
    tracing::info!(cache_hit = result.is_some(), "cache checked");
    assert_eq!(result.as_deref(), Some("ready"));
    Ok(())
}
```

## 容易踩的坑

不要把 Redis 当事务型数据库；不要把每个请求的原始 body、令牌或密钥写日志。缓存击穿和并发更新需单独处理。

## AI Coding 审查要点

AI 接入缓存时要求明确 key、TTL、一致性、失败降级和权限。

## 随堂练习

启动本地 Redis 后设置 REDIS_URL，执行本例；观察过期。

