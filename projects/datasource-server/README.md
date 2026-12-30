# 项目三：Datasource Server — 完整数据源目录 REST 服务

Axum 0.8、SQLx 0.8、PostgreSQL、Serde、Tracing。实现目录 CRUD、分页、唯一名称冲突、Bearer Token、连接测试与统一业务错误。Redis 在第 34 课单独练习，不作为本项目强制依赖。

## 设计

```text
HTTP request -> auth / JSON / Path / Query -> handler validation
  -> PgPool: datasources(id, name, alias) -> DTO -> response
  -> test endpoint: read alias -> trusted config -> connect target PG -> SELECT 1
```

目录表不保存密码、DSN；alias 指向运维启动时提供的 DB 配置，调用者不能任意给出 URL。这是有意选择的教学安全边界。连接测试与目录数据库查询分开，不持事务访问目标数据库。创建、更新、删除均单条 SQL（原子操作）；若未来引入多表原子变更再显式开启事务。

## 本地启动

须安装 Docker Desktop / OrbStack 等兼容 Docker Compose 的工具，并使用可丢弃的本地开发数据库。根目录执行：

```bash
docker compose -f projects/datasource-server/compose.yaml up -d --wait
export DATABASE_URL='postgres://learn:learn-local-only@127.0.0.1:54329/learn'
export SOURCE_DATABASE_URLS_JSON='{"demo":"postgres://learn:learn-local-only@127.0.0.1:54329/learn"}'
export API_TOKEN='local-only-demo-token'
export REDIS_URL='redis://127.0.0.1:56379'
cargo run --locked -p datasource-server
```

启动自动执行 migrations/0001_init.sql。默认监听 127.0.0.1:3001；本地凭据只用于 compose。REDIS_URL 仅供示例 l34；不设置时 Redis 示例跳过。不要把真实连接串与 Token 写入文件或提交 Git。

## 接口

带 /api 前缀的所有接口要求 Authorization: Bearer $API_TOKEN，/health 仅用于进程存活检查，不证明 DB 已就绪。

| 方法 | 路径 | 说明 |
| --- | --- | --- |
| GET | /health | 进程是否响应 |
| GET | /api/datasources?limit=20&offset=0 | 分页 |
| POST | /api/datasources | 创建 (201) |
| GET | /api/datasources/{id} | 详情 |
| PUT | /api/datasources/{id} | 更新 |
| DELETE | /api/datasources/{id} | 删除 (204) |
| POST | /api/datasources/{id}/test | 对受信任的目标 PG 执行 SELECT 1 |

静态 API 契约见 [OpenAPI](openapi.yaml)，可导入 API 客户端。JSON Req: {"name":"my-source","alias":"demo"}；响应只返回 id/name/alias。常见错误：400 校验，401 未认证，404 不存在，409 重名，502 目标连接失败，500 目录数据库失败。Axum 的 extractor 拒绝（如 JSON 解码失败、媒体类型错误）及路由错误可能使用默认文本响应，不统一为业务 JSON；生产可实现统一 rejection mapping。

新终端设置相同 API_TOKEN 后：

```bash
curl -fsS http://127.0.0.1:3001/health
curl -fsS -H "Authorization: Bearer $API_TOKEN" \
  -H 'Content-Type: application/json' \
  -d '{"name":"my-source","alias":"demo"}' http://127.0.0.1:3001/api/datasources
curl -fsS -H "Authorization: Bearer $API_TOKEN" http://127.0.0.1:3001/api/datasources
# 将此处 1 替换为实际创建的 id
curl -fsS -H "Authorization: Bearer $API_TOKEN" -X POST http://127.0.0.1:3001/api/datasources/1/test
```

## 实战学习顺序

1. 实现 migration：唯一约束与主键。
2. 配置 State/PgPool；先让 GET /health 通过。
3. 实现请求与响应结构、校验、CRUD SQL 参数绑定和分页。
4. 显式映射数据库错误、403/401/404 等 HTTP 含义（本例固定 Token 无独立权限模型，因此不产生业务 403）。
5. 接入受信任 alias 的连接探测，设置短超时；不要回显错误 DSN。
6. 添加无 DB 的 handler 测试和真实 DB smoke。

```bash
cargo test --locked -p datasource-server
# 保持 server 与容器运行，独立终端设置 API_TOKEN：
bash projects/datasource-server/smoke.sh
# 可选：真实 DB 和 Redis 单课实验（需上述环境变量）
cargo run --locked --example l33_sqlx_pool
cargo run --locked --example l34_redis_cache
```

smoke.sh 创建独立数据、检查详情/修改/分页/连接、删除自己创建的数据，不清空目录表。停止服务后执行：

```bash
docker compose -f projects/datasource-server/compose.yaml down
# -v 会删除实验数据库卷，仅在你确认不需要数据时手动附加。
```

## 生产差距

固定 Token 仅教学；生产需要 IAM、角色权限、密钥轮换和 TLS。连接探测需要并发/频率限制、目标连接池生命周期策略；本例单请求单 probe pool（上限 1），不适合高负载探测。分页偏移有上限，较大数据应考虑 keyset。增加真实 DB 集成测试、OpenAPI 生成/契约校验、指标和就绪检测。不要直接开放公网。
