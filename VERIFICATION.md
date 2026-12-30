# 交付验证记录

验证日期：2026-12-23（Asia/Shanghai）

环境：云端 Linux x86_64，rustup stable Rust 1.100.1；Edition 2024。依赖使用根目录 Cargo.lock，PyO3、练习有独立 lock 文件。构建与测试输出经实际命令检查。

| 验证项 | 结果 |
| --- | --- |
| cargo fmt --all --check | 通过 |
| cargo check --locked --workspace --all-targets | 通过 |
| cargo clippy --locked --workspace --all-targets -- -D warnings | 通过 |
| cargo test --workspace --all-targets | 通过，16 项测试，0 失败（包含 8 个阶段参考答案、项目测试与课程测试） |
| cargo build --workspace --examples --bins | 通过，四个项目及两个网关辅助程序成功构建 |
| bash scripts/run-lessons.sh | 40 个示例运行通过；初次运行 DB/Redis 未配置时按设计跳过外部 IO，随后分别进行实际连接验证 |
| bash scripts/check-compile-fail.sh | 4 项故意失败均获得预期编译器代码：E0382/E0499/E0515/E0277 |
| Git Digest 实际本地仓库冒烟 | 创建一次临时 Git commit，统计输出正确 |
| HTTP Probe 实际本地服务冒烟 | 200/404 正确；自动测试覆盖 503 → 200 重试 |
| Datasource Server 实际 PostgreSQL 集成 | PostgreSQL 16.2 临时服务；迁移、创建、读取、修改、分页、连接测试、删除均成功 |
| l33_sqlx_pool 实际连接测试 | PostgreSQL 16.2，参数绑定、事务、断言通过 |
| l34_redis_cache 实际缓存测试 | Redis 6.2.14，SET 带 TTL + GET 成功 |
| 推理网关真实本地 HTTP/SSE/MCP 冒烟 | scripts/smoke-gateway.sh 通过；mock upstream JSON、流式 [DONE]、MCP 初始化/工具发现/调用统计均成功 |
| 推理网关自动测试 | model alias、404、非流式 JSON、SSE 并发 429、消费结束/放弃 body 后释放许可 |
| PyO3 lab | cargo build 成功，Python 3.12.16 实际导入 Linux 构建的扩展，dot 与无效长度 ValueError 均通过 |
| 练习 starter | 独立 workspace 编译检查成功；包含故意未完成 todo!()，初始测试失败符合设计，参考答案全部通过 |

## 未验证或刻意限定

- 未运行 Docker/Compose 镜像构建：执行环境无 Docker。数据库与 Redis 使用本地临时二进制完成集成，**不是**对 README 指定 PostgreSQL 17 / Redis 7 容器版本的验证。
- PyO3 验证直接导入构建后的共享库，未执行 maturin 打包安装，也未构建 macOS wheel。
- 未连接真实模型服务，不宣称完整 OpenAI/MCP 兼容性；MCP 用本仓库的 stdio 子集与真实 subprocess 测试。
- 未验证 macOS ARM 或 Windows 上的实际编译、release 性能、外部模型长流和生产压测。工具链为 stable；升级后应重新验证。
- starter 是故意不完整的学习材料；仓库交付不包含预编译 Linux 二进制、target、真实 token 或数据库卷，解压后需使用本机 Rust 工具链构建。

建议读者依次执行根 README 的验证命令与项目 README 的本地 smoke，再进行实际部署。
