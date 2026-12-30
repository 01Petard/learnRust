use sqlx::postgres::PgPoolOptions;
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let Ok(url) = std::env::var("DATABASE_URL") else {
        println!("未配置 DATABASE_URL：跳过外部数据库演示");
        return Ok(());
    };
    let pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(&url)
        .await
        .map_err(|_| "数据库连接失败")?;
    let mut tx = pool.begin().await?;
    let (n,): (i32,) = sqlx::query_as("SELECT $1::int + 1")
        .bind(41_i32)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    assert_eq!(n, 42);
    Ok(())
}
