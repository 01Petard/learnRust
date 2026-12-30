# 33 · SQLx、PostgreSQL 与事务

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l33_sqlx_pool.rs)

## 原理与使用场景

SQLx Pool 管理连接，query/query_as 运行时绑定参数，query! 等宏可借助数据库或离线元数据检查 SQL。事务只覆盖需要原子性的 DB 操作；外部请求在事务外。迁移版本化管理 schema。

## Java 对照

PgPool 类似 HikariCP DataSource；sqlx.query_as + FromRow 类似手写 SQL Mapper，而非完整 ORM。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l33_sqlx_pool
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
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
```

## 容易踩的坑

绑定参数解决数据值注入，不适用于拼接表名/排序字段；使用白名单。避免 N+1，使用 JOIN 或批量查询。

## AI Coding 审查要点

AI 写 SQL 时要求列名、约束、索引和迁移与实现一致，事务中禁止远程 IO。

## 随堂练习

启动实战项目的 PostgreSQL 后设置 DATABASE_URL，执行本例；断开 DB 后观察失败。

