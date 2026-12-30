# 阶段参考答案

每道答案是可编译、带测试的 Rust 示例。答案不是唯一实现；重点检查语义、所有权和边界条件。

## 01 · 类型与溢出：批量计价

[源码与测试](stage_01.rs) · `cargo test --example solution_01`

先 checked_mul，使用 ? 把 None 提前返回；饱和减法由题意决定。业务若不允许超额折扣应改成 Err，而不是盲用饱和运算。

## 02 · 所有权：切片提取

[源码与测试](stage_02.rs) · `cargo test --example solution_02`

返回生命周期由唯一的输入引用自动推导；rsplit 不分配，find 对末尾空元素跳过。真实路径要使用 std::path::Path。

## 03 · 类型系统：任务状态机

[源码与测试](stage_03.rs) · `cargo test --example solution_03`

enum 排除不可能的状态组合；&mut self 原地转换，失败返回 false 且不改变值。大型业务可改用 Result 与明确错误枚举。

## 04 · 数据处理：统计作者

[源码与测试](stage_04.rs) · `cargo test --example solution_04`

迭代器借用输入；只在需要拥有 Map key 时创建字符串；BTreeMap 便于稳定输出。ASCII lower 仅满足本题，邮件真实规则更复杂。

## 05 · 并发：受控计数器

[源码与测试](stage_05.rs) · `cargo test --example solution_05`

scope 让任务借用局部 total，退出时等待全部线程；原子计数没有关联数据同步需求，用 Relaxed 即可。不要用它直接取代多字段锁。

## 06 · 异步：有界并发映射

[源码与测试](stage_06.rs) · `cargo test --example solution_06`

buffered 与 buffer_unordered 都限制在途 future；前者按输入顺序产出结果。后者吞吐可能更好，但必须显式重排（如果有顺序要求）。

## 07 · 后端：参数校验与 HTTP 契约

[源码与测试](stage_07.rs) · `cargo test --example solution_07`

校验发生在 DB 查询之前，limit 和 offset 都作为 SQL 绑定参数；大 offset 分页的性能问题可用游标分页进一步改善。

## 08 · AI 基础设施：并发许可生命周期

[源码与测试](stage_08.rs) · `cargo test --example solution_08`

OwnedSemaphorePermit 要活到响应 body 完成，而不仅仅是 headers 已返回。项目网关的 SSE 流捕获它，测试也覆盖消费者丢弃响应。

