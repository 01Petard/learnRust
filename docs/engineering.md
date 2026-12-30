# 工程化建议

## Cargo 组织

- package 是发布/构建单位；crate 是编译单元；workspace 共享 lockfile 和构建目录。
- 依赖版本范围由 Cargo.toml 管理，应用提交 Cargo.lock，用 --locked 防止 CI 悄悄更新；升级依赖需要重新跑测试。
- Rust 2024 使用 resolver 3（本仓库明确声明）；第三方 crate 不必与本 crate 使用相同 Edition。
- 配置、数据类型、协议客户端在真实独立职责时拆模块。先编写直接的业务流程。

## 审查与测试层次

- 纯逻辑：单元测试边界、状态转换、数值溢出。
- HTTP handler：Router::oneshot 测状态、body、鉴权。
- 本机 IO：临时端口 mock upstream 验证重试、SSE 转发、断开。
- 数据库：实际 PostgreSQL migrations 与 CRUD、唯一约束、脱敏；使用可丢弃数据库。
- 生产：负载、故障、压测、证书、IAM、SLO、回滚；本仓库不代表这些验证已完成。

## 安全边界

- 固定演示 token 只能用于本机/受控测试，不能等同 IAM。生产应实现密钥轮换、TLS、身份、权限、审计。
- 外部连接由 trusted config 提供，不接受任意 URL/DSN。探测器是本机 CLI，不应该直接成为公网 SSRF 接口。
- 不在日志或 JSON 输出中泄露 token、password、完整 DSN、用户输入 prompt 等敏感字段；数据集与测试使用 mock。
- 最小权限 DB 角色、参数绑定、受限请求体、有限并发、过期和取消都需要测试。
- 不执行由模型生成的 shell、SQL 或任意文件访问；工具 schema 不等同授权。

## Docker

在根目录构建：

```bash
docker build -f projects/datasource-server/Dockerfile -t learn-datasource .
docker build -f projects/inference-gateway/Dockerfile -t learn-gateway .
```

镜像为多阶段构建。所有依赖、Cargo.lock、源文件来自当前仓库；运行阶段仅复制 release 可执行文件，以非 root 用户运行。配置在运行时传入；生产建议固定镜像摘要、扫描依赖和镜像、设置资源上限与网络策略。实际 Docker 构建以本机环境为准。
