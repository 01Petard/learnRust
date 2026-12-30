# 官方文档与版本

教材源码以 Edition 2024、stable 编译器为目标。依赖选择成熟版本线，并用随附 lock 文件记录实际版本，而非声称是所有 crate 的最新版本。需要升级时先检索该版本变更，再运行完整验证。以下是学习与 API 核对入口：

- [Rust Book](https://doc.rust-lang.org/book/)：所有权、类型、错误、并发、异步。
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)：最小可运行示例。
- [Rustlings](https://github.com/rust-lang/rustlings)：编译反馈式练习。
- [Rust Reference](https://doc.rust-lang.org/reference/)：严格语言语义。
- [Rust 2024 Edition Guide](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)：Edition 变化（Rust 1.85 起）。
- [Cargo Book](https://doc.rust-lang.org/cargo/)：依赖、workspace、构建、lockfile。
- [Tokio Tutorial](https://tokio.rs/tokio/tutorial)：任务、channel、select、IO。
- [Serde](https://serde.rs/)：[属性](https://serde.rs/attributes.html)。
- [Clap 4.5](https://docs.rs/clap/4.5/)：CLI 参数。
- [Axum 0.8](https://docs.rs/axum/0.8/)：Router、Extractor、State、SSE、middleware。
- [SQLx 0.8](https://docs.rs/sqlx/0.8/)：Pool、Transaction、query_as、migrate。
- [Reqwest 0.12](https://docs.rs/reqwest/0.12/)：Client、Response、bytes_stream。
- [Redis 0.27](https://docs.rs/redis/0.27/)：客户端。
- [Tower 0.5](https://docs.rs/tower/0.5/)：ServiceExt/testing。
- [PyO3 0.27](https://pyo3.rs/v0.27.0/)：Python 原生模块与异常。
- [MCP 2025-11-25](https://modelcontextprotocol.io/specification/2025-11-25)：初始化、stdio 传输、JSON-RPC、tools/list、tools/call。
- [OpenAI Chat Completions API](https://platform.openai.com/docs/api-reference/chat)：项目仅做 chat completions 和 models 子集的代理演示。
- [Rust Performance Book](https://nnethercote.github.io/perf-book/)：profiling 与优化原则。

教材中 Java/Rust 的类比与代码为教学性整理；不复制官方教材全文。优先以对应版本的 API 文档与编译器反馈为准。
