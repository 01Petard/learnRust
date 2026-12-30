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
