# Rust 教材仓库协作约定

- 面向 Java 开发者，用中文解释原理、业务契约与必要差异。不要生搬 Java 模式。
- 仓库使用 Rust stable、Edition 2024，保持依赖与 Cargo.lock 一致，新增接口查对应版本官方文档。
- 优先清晰直接的业务流程；只有真实复用、独立职责、明显复杂逻辑才增加模块或 trait。
- 根据所有权选择值或借用。不要为了编译通过无条件 clone、Arc<Mutex<_>> 或使用 unsafe。
- 错误用 Result/Option 明确建模；外部输入不得 unwrap/panic；不要在日志/错误响应中泄露 Token、密钥、DSN、prompt。
- 网络请求明确来源、超时、重定向、并发和取消边界；外部 IO 不跨 DB 事务。
- 练习 starter 允许 todo!()；答案和主 workspace 必须可编译、测试通过。修正示例代码时同步课程 Markdown 里的嵌入代码。
- 验证依次选用 cargo fmt、cargo check、cargo clippy -- -D warnings、cargo test；区分编译验证与实际外部环境验证，不夸大测试结果。
- 不引入无关重构；如需要外部数据库/Redis/真实模型，先说明配置和副作用。教材不应包含真实密码。
