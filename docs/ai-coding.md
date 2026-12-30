# AI Coding：把编译器作为质量反馈，不是质量终点

## 推荐流程

1. 写需求契约：数据来源、输入边界、成功/失败条件、资源生命周期、副作用。
2. 选最小实现，确认 crate 与版本。参考 docs.rs 对应 Cargo.lock 版本，不使用凭空 API。
3. 让 AI 先给出所有权与错误处理方案；把编译错误与诊断交给 AI，而不是省略上下文。
4. 执行 cargo fmt、check、clippy、test；针对 IO 运行本地集成测试。
5. 人工审查业务语义、性能成本与部署边界；编译通过不代表业务正确、无死锁或安全漏洞。

## 提示词模板

```text
你在 Rust 2024 stable workspace 中工作。先读取 Cargo.toml/Cargo.lock 和相关模块。
实现：<明确需求与验收>
约束：<数据归属、IO/事务边界、异常、敏感数据>
优先最小实现，不添加虚假的复用层。解释新增 clone、Arc/Mutex、unsafe 的必要性；
不要使用 unwrap 处理外部输入。保持接口兼容。使用对应版本 API。
运行 cargo fmt、cargo check、cargo clippy -- -D warnings、针对性测试。
报告实际通过的检查、使用的 mock，以及尚未验证的真实依赖。
```

## 针对六类高频问题

| 症状 | 问 AI 什么 | 不接受什么 |
| --- | --- | --- |
| E0382 | 所有者是谁？调用后是否还用？ | 每次都 clone |
| E0499 | 两个借用何时结束？可否拆字段？ | 直接 unsafe |
| E0277（Send/Sync） | 什么值跨 await 或任务？ | 随意 unsafe impl |
| 生命周期诊断 | 返回引用源自哪个参数？ | 滥用 'static |
| async 卡死 | 哪个操作阻塞？锁是否跨 IO？ | 无限 spawn |
| 接口不兼容 | crate 版本、feature 与实际签名？ | 编造新 API |

## 真实审查示例

```rust
// 错误倾向：读取名称却消费整个 String。
fn name_length_bad(name: String) -> usize { name.len() }
// 更清晰：只读借用即可。
fn name_length(name: &str) -> usize { name.len() }
```

对 AI 生成的 clone，问它复制的是 String 缓冲区、Vec 元素还是 Arc 引用计数；不要把所有 clone 当成同一成本，也不要一律禁止复制。

对网关：检查许可是否活到流结束、连接取消后是否释放、非流式 body 是否有上限、上游是否来自 trusted config。对数据库：检查最终 SQL、绑定值、索引和迁移，避免 N+1。对重试：明确幂等性与总体时间预算。

最终判断标准：可读、有契约、边界明确，且测试覆盖实际行为；AI 工具只是辅助。
