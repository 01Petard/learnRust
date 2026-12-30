# AI 时代的 Rust 工程开发教程

**面向有经验的 Java 后端开发者 · Rust 2024 Edition · Stable**

本仓库以工程能力为目标，不从零重复讲程序设计，而是利用 Java/Python 经验建立映射，集中掌握所有权、类型、并发、异步和系统边界。完成 40 节课程、8 道阶段编程练习及 4 个逐级项目之后，应能自行设计、审查并验证 Rust 服务，而不是仅依靠 AI 写出能编译的代码。

## 开始学习

macOS（包含 Apple Silicon）安装 Rust 官方工具链。先安装 Xcode Command Line Tools（如未安装），再按照 [Rust 官方安装说明](https://www.rust-lang.org/tools/install) 安装：

```bash
xcode-select --install  # 已装可跳过
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
rustup update stable
rustc --version
cargo --version
```

如果新终端找不到 cargo，重新启动 shell 或 source 上面的 env。Windows 使用 rustup 与对应 MSVC Build Tools；Linux 需 C 编译/链接工具链（例如 build-essential）。Edition 2024 自 Rust 1.85 起支持；本仓库依赖以实际随附的 Cargo.lock 和当前 stable 为准，旧版本编译器不作兼容承诺。

在本仓库根目录：

```bash
cargo run --locked --example l01_hello
cargo run --locked --example l06_move_copy
cargo test --locked --example solution_02
```

第一次构建需下载 crates.io 依赖。代码示例是根 package 中的 example target，统一以 `lNN_主题` 命名；每节 Markdown 都有运行命令与源码链接。运行全部项目之前，建议先浏览依赖和外部服务说明。

## 学习路线（建议 4–6 周，每天 30–60 分钟）

| 阶段 | 教材（每阶段 5 课） | 时间 | 完成标志 |
| --- | --- | --- | --- |
| 01 | [快速入门](docs/01-快速入门/README.md) | 1–2 天 | 熟练使用 Cargo、表达式与类型 |
| 02 | [所有权与内存模型](docs/02-所有权与内存模型/README.md) | 4–5 天 | 独立分析 Move、借用、生命周期 |
| 03 | [类型系统与工程组织](docs/03-类型系统与工程组织/README.md) | 3–4 天 | 用 Struct、Enum、Trait 表达业务 |
| 04 | [错误与数据处理](docs/04-错误处理与数据处理/README.md) | 2–3 天 | 完成 CLI 实战 |
| 05 | [智能指针与并发](docs/05-智能指针与并发/README.md) | 4–5 天 | 控制共享、并发与关闭 |
| 06 | [异步与网络](docs/06-异步与网络编程/README.md) | 3–4 天 | 完成 HTTP 探测器 |
| 07 | [后端工程](docs/07-后端工程开发/README.md) | 5–7 天 | 完成 PostgreSQL 数据源服务 |
| 08 | [AI Infra 与性能](docs/08-AI基础设施与性能工程/README.md) | 5–7 天 | 完成模型网关与 MCP 工具 |

### 一节课的学习方法

1. 阅读核心概念与 Java 对照，先在脑中预测示例输出。
2. 执行 cargo run；观察断言及编译器反馈。
3. 独立完成随堂练习，查阅[随堂参考解法](solutions/lesson-notes.md)。
4. 每阶段完成 [阶段编程练习](exercises/README.md)，用测试验证。
5. 对照 [阶段参考答案](solutions/README.md)，解释差异而非直接复制。
6. 最后把该阶段知识应用到对应实战。可以让 AI 辅助审查，不让 AI 直接代替思考。

### 补充专题

- [Java → Rust 速查手册](docs/java-to-rust.md)
- [所有权实验：内存视图与真实编译器报错](docs/ownership-lab.md)
- [AI Coding 工作流与提示词](docs/ai-coding.md)
- [工程化、部署与生产环境边界](docs/engineering.md)
- [官方文档与版本说明](docs/references.md)
- [本次验证记录](VERIFICATION.md)

## 工程实战

| 项目 | 对应阶段 | 目标 |
| --- | --- | --- |
| [一：Git Digest](projects/git-digest/README.md) | 01–04 | 多仓统计、邮箱过滤、JSON 输出 |
| [二：HTTP Probe](projects/http-probe/README.md) | 05–06 | 有界并发、超时、重试、状态统计 |
| [三：Datasource Server](projects/datasource-server/README.md) | 07 | Axum + SQLx + PostgreSQL + REST CRUD + 连接测试 |
| [四：Inference Gateway](projects/inference-gateway/README.md) | 08 | 受信任路由、OpenAI Chat Completions 子集、SSE、许可控制、MCP |
| [扩展：PyO3](labs/python-extension/README.md) | 08 | Python 调用 Rust 原生模块 |

四个项目使用独立 crate，共享根 Cargo workspace 与 lock 文件；练习 starter 和 PyO3 是独立 workspace。无需账号即可运行 CLI 样例、本地 HTTP 测试与 mock 模型网关；数据库与缓存需自行启动本地容器。

## 验证整个仓库

```bash
cargo fmt --all --check
cargo check --locked --workspace --all-targets
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace --all-targets
bash scripts/run-lessons.sh
bash scripts/check-compile-fail.sh
```

`cargo test` 编译所有 example target，但不会调用各例的 main。run-lessons.sh 另行运行 40 个示例。数据库、Redis 示例无对应环境变量时主动跳过实际服务 IO；不把这种跳过视为真实服务集成测试。Starter 有意包含 todo!()，只对指定练习执行测试。

## 教材定位和限制

这是以理解原理和完成本地项目为目标的教材，不是生产级框架或全量 OpenAI/MCP SDK。Java 对照是概念映射，而非逐类等价。项目鉴权采用必须配置的演示服务 Token；未实现多租户 IAM、计费、分布式限流、可靠任务队列等生产能力。请勿直接暴露公网、不要填入真实密钥到版本库。

## 目录结构

```text
learnRust/
├── docs/                # 八阶段共 40 节课程与专题
├── examples/            # 40 个独立可运行示例
├── exercises/           # 八阶段练习 starter 与验收测试
├── solutions/           # 八道可编译答案、随堂参考解法
├── projects/            # 四个实战项目
├── labs/                # PyO3 扩展 lab
├── scripts/             # 示例运行与编译失败实验
├── Cargo.toml           # workspace
├── Cargo.lock
├── rust-toolchain.toml
├── AGENTS.md
└── VERIFICATION.md
```
