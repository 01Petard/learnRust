# 所有权实验：先画图，再改代码

## 栈、堆、借用与 Drop

对 String，下面是概念示意（不承诺 Rust 的 ABI 或字段顺序）：

```text
let a = String::from("abc");
绑定 a ── String 元数据（指针、长度、容量）──► 堆上 UTF-8 字节 abc
let b = a;
绑定 a（不可再用）
绑定 b ── 管理同一分配的所有权 ──► 堆上 abc
作用域结束：b 的 Drop 释放分配
```

移动语义不必照字节拷贝，也不保证栈/堆实际位置；优化器可以消除具体分配或移动。与 Java 不同，Rust 没有通用 tracing GC，所有者离开作用域通常触发清理。Rc/Arc 的最后一个强引用释放时销毁值，强引用循环仍可能泄漏。

## 每次遇到错误先问三件事

1. 谁拥有数据？调用后谁需要使用它？
2. 函数应该读、写还是消费？相应选择 &T、&mut T、T。
3. 是否有返回引用？它来自谁，是否需要返回拥有数据的值？

```rust
fn inspect(data: &str) -> usize { data.len() }
fn append(data: &mut String) { data.push('!'); }
fn consume(data: String) -> Vec<u8> { data.into_bytes() }
```

inspect 可用字面量、借用 String；append 修改原数据且调用方保留所有权；consume 后原绑定不再可使用。不要用 Clone 掩盖函数 API 设计。

## 亲自观察编译器

在根目录：

```bash
rustc --edition=2024 labs/compile-fail/move.rs
rustc --edition=2024 labs/compile-fail/alias.rs
rustc --edition=2024 labs/compile-fail/dangling.rs
rustc --edition=2024 labs/compile-fail/thread.rs
bash scripts/check-compile-fail.sh
```

这些文件有意编译失败，不加入 Cargo 自动构建。

| 实验 | 预期错误 | 根因 | 修复方向 |
| --- | --- | --- | --- |
| move | E0382 | String 已移动，再次使用 | 借用、换访问顺序、确实需要时复制 |
| alias | E0499 | 重叠可变借用 | 缩短借用、拆分不重叠字段 |
| dangling | E0515 | 返回局部 String 的引用 | 返回 String |
| thread | E0277 | Rc 不能跨线程 Send | 单线程共享 Rc；跨线程可选 Arc，必要时加同步 |

不要固定匹配整段编译器文字；版本可能改变建议与位置，诊断代码更稳。先尝试独立修复，再让 AI 比较多个方案。

## 练习：设计 API

对模型列表服务，输入为一组模型，找出匹配公开 ID 的对象。只读调用推荐：

```rust
#[derive(Debug)]
struct Model { id: String }
fn find<'a>(models: &'a [Model], id: &str) -> Option<&'a Model> {
    models.iter().find(|m| m.id == id)
}
```

返回引用依赖 models，而不是 id。若返回值必须存入与 models 独立的长期缓存，才考虑拥有的数据（例如 clone 所需字段或调整缓存所有权）。
