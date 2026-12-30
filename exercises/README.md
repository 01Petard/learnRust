# 阶段练习：先自己实现

每阶段一个独立编程任务，Starter 中有意保留 todo!()；初始测试失败是预期行为。练习是独立 Cargo workspace，不会污染主仓库的绿色验证。先实现再执行测试，不要先看参考答案。

<a id="stage-1"></a>

## 01 · 类型与溢出：批量计价

输入单价（分）、数量与满减（分），使用 checked_*；当乘法溢出返回 None，满减超过总价返回 Some(0)。不要用浮点。

编辑 [stage_01.rs](examples/stage_01.rs)，在仓库根目录测试：

```bash
cargo test --manifest-path exercises/Cargo.toml --example stage_01
```

通过后查看[参考答案](../solutions/stage_01.rs)。

<a id="stage-2"></a>

## 02 · 所有权：切片提取

返回路径最后一段的借用；忽略尾部斜杠；全部斜杠或空字符串返回 None。不创建新 String。输入是逻辑路径，不是 OS 路径解析器。

编辑 [stage_02.rs](examples/stage_02.rs)，在仓库根目录测试：

```bash
cargo test --manifest-path exercises/Cargo.toml --example stage_02
```

通过后查看[参考答案](../solutions/stage_02.rs)。

<a id="stage-3"></a>

## 03 · 类型系统：任务状态机

实现 Job::start 和 Job::finish：Queued 才能进入 Running，Running 才能成为 Done 或 Failed。非法转换保留原状态。

编辑 [stage_03.rs](examples/stage_03.rs)，在仓库根目录测试：

```bash
cargo test --manifest-path exercises/Cargo.toml --example stage_03
```

通过后查看[参考答案](../solutions/stage_03.rs)。

<a id="stage-4"></a>

## 04 · 数据处理：统计作者

输入作者列表字符串切片，按 trim + ASCII 小写归一化，忽略空内容，用 BTreeMap 计算次数；返回拥有数据的 Map。

编辑 [stage_04.rs](examples/stage_04.rs)，在仓库根目录测试：

```bash
cargo test --manifest-path exercises/Cargo.toml --example stage_04
```

通过后查看[参考答案](../solutions/stage_04.rs)。

<a id="stage-5"></a>

## 05 · 并发：受控计数器

通过 scoped threads 和 AtomicUsize 实现 workers 个线程各累加 rounds 次；线程结束后返回总数。此练习输入小且乘积不溢出。

编辑 [stage_05.rs](examples/stage_05.rs)，在仓库根目录测试：

```bash
cargo test --manifest-path exercises/Cargo.toml --example stage_05
```

通过后查看[参考答案](../solutions/stage_05.rs)。

<a id="stage-6"></a>

## 06 · 异步：有界并发映射

异步处理输入整数，模拟 IO 后返回双倍值，最多同时 limit 个 future。输出按输入顺序。limit=0 返回 None；溢出不在本题输入域。测试应包含空输入。

编辑 [stage_06.rs](examples/stage_06.rs)，在仓库根目录测试：

```bash
cargo test --manifest-path exercises/Cargo.toml --example stage_06
```

通过后查看[参考答案](../solutions/stage_06.rs)。

<a id="stage-7"></a>

## 07 · 后端：参数校验与 HTTP 契约

实现分页校验函数：limit 缺省 20，有效 1..100；offset 缺省 0，有效 0..100000；错误返回可映射为 400 的说明。

编辑 [stage_07.rs](examples/stage_07.rs)，在仓库根目录测试：

```bash
cargo test --manifest-path exercises/Cargo.toml --example stage_07
```

通过后查看[参考答案](../solutions/stage_07.rs)。

<a id="stage-8"></a>

## 08 · AI 基础设施：并发许可生命周期

实现受限网关槽位获取：使用 Arc<Semaphore>，立即尝试获取 owned permit，失败返回 None。测试持有 permit 时拒绝、释放后可再获取。

编辑 [stage_08.rs](examples/stage_08.rs)，在仓库根目录测试：

```bash
cargo test --manifest-path exercises/Cargo.toml --example stage_08
```

通过后查看[参考答案](../solutions/stage_08.rs)。

