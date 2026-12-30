# Java → Rust 概念速查

这不是逐项等价替换，而是用已有工程知识理解 Rust。

| Java 经验 | Rust 对照 | 主要差异 |
| --- | --- | --- |
| JDK/Maven | Rustup/Cargo | Edition 与工具链、lockfile 分开 |
| class/record | struct + impl | 数据和方法分离，无类继承 |
| interface | trait | 泛型/动态分发、关联类型 |
| sealed interface | enum | 数据携带与穷尽匹配 |
| final | let | 默认不可变，&mut 表达独占修改 |
| String/CharSequence | String/&str | 拥有缓冲区与借用 UTF-8 视图 |
| List<T> | Vec<T>/&[T] | 元素连续存储，可借切片 |
| Map | HashMap/BTreeMap | 哈希/排序，entry 便于聚合 |
| Optional | Option<T> | 缺失直接进入类型系统 |
| Exception | Result<T,E> | 显式失败，? 提前返回 |
| try-with-resources | Drop | 资源随所有权作用域释放 |
| Stream | Iterator | 惰性、区别 iter 和 into_iter |
| synchronized/Lock | Mutex/RwLock | guard 控制可访问性 |
| Future/CompletableFuture | Future/Tokio | poll 驱动等待，取消语义不同 |
| SQL Mapper | SQLx query_as | SQL 显式绑定，不是完整 ORM |
| Spring Boot | Axum + Tokio | 显式构造 Router、State、middleware |
| JUnit/MockMvc | #[test]/Router oneshot | 无需真实端口的 handler 测试 |

## 从 Java 服务方法翻译设计

Java：查 DB 获取对象，验证状态，调用外部 IO，更新 DB（仅更新所需部分开事务）。Rust 应保持同样的真实流程，而不是机械复制 Controller / Service / ServiceImpl / Helper 层数。

示例的 Datasource Server 中，create 处理请求校验、参数绑定和响应，test_source 先读受信任别名，再用短超时连接目标数据库；没有跨外部 IO 的事务。若未来出现多个真正复用的探测器再抽 trait。

## 哪些地方优先 Rust？

- CPU 密集数据处理、原生 CLI、网络基础设施和长期高并发服务。
- 可独立封装的 Python 热点，先测量再用 PyO3。
- 对内存控制、低延迟、原生部署有明确约束的组件。

Java 在成熟业务生态、组织经验、现有系统兼容性方面仍有优势；Python 在模型训练和科学计算生态上优势明显。不要为了 Rust 热度重写所有业务。
