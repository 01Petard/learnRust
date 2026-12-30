# 40 节随堂练习参考解法

以下为当前课的扩展片段或操作说明。完整可运行基线在 examples/ 中；八道独立带测试的参考实现位于 [阶段参考答案](README.md)。将片段放在对应源码的函数或 main 内运行，必要时增加测试，不要把片段当成完整 crate。

| 课 | 参考解法与判断依据 |
| --- | --- |
| 01 | 将语言变量改为 `let name = std::env::args().nth(1).unwrap_or_else(|| "Rust".into());`，打印 name；`cargo run --example l01_hello -- 泽校` 可传参。cargo check 编译检查，不运行示例。 |
| 02 | `assert_eq!(u16::try_from(65535_u32), Ok(65535)); assert!(u16::try_from(65536_u32).is_err());`，不要用 as 以免截断。 |
| 03 | match 分支 `90..=100 => "优秀", 75..=89 => "良好", 60..=74 => "合格", 0..=59 => "待提高", _ => "无效"`；测试 59/60/89/90/101。 |
| 04 | `fn remaining(total: u64, used: u64) -> Option<u64> { total.checked_sub(used) }`，断言 remaining(10, 11)==None、remaining(10, 5)==Some(5)。 |
| 05 | `match ids.get(2) { Some(id) => println!("{id}"), None => println!("missing") }`。空 Vec 可设类型 `Vec::<u32>::new()`。 |
| 06 | 改为 `let b = &a;`，a 与 b 均可读；b 不拥有数据、不能超过 a 有效期。若必须各自拥有才考虑 clone。 |
| 07 | `assert_eq!(length("杭州"), 6); assert_eq!("杭州".chars().count(), 2);`，chars 计 Unicode scalar，不一定等于人眼字形。 |
| 08 | `let mut v = [1,2]; let (l,r) = v.split_at_mut(1); l[0]+=1; r[0]+=1; assert_eq!(v,[2,3]);`。 |
| 09 | `let end = text.char_indices().nth(1).map_or(text.len(), |(i,_)| i); let first = &text[..end];`。单标量和空串同样合法，若要字形需 grapheme 分割。 |
| 10 | 在 main 内引入内层作用域 `let b=String::from("x"); let r=longest(&a,&b); println!("{r}");`。若 r 在内层结束后才被使用则失败；若只可能返回 a，签名返回生命周期应仅绑定 a。 |
| 11 | 新增私有字段 size: usize，构造器改为 `fn new(name: impl Into<String>, size: usize) -> Option<Self>`；size==0 返回 None，否则构造。测试禁用后 enabled=false；将示例调用改成 Option 处理。 |
| 12 | 参考 [阶段 03](stage_03.rs)，用 &mut self 检查当前变体，再覆盖自身；失败返回 false，保持原状态。 |
| 13 | `struct Identity; impl Scorer for Identity { fn score(&self,n:u32)->u32 { n } }`，`static_score(&Identity)` 与 `dynamic_score(&Identity)` 均为 3。多个实现可组成 `[&Double as &dyn Scorer, &Identity]`。 |
| 14 | `fn smallest<T: Ord>(items: &[T]) -> Option<&T> { items.iter().min() }`。空切片返回 None。 |
| 15 | 用 `#[path = "modules/model.rs"] mod model;` 替换内联 mod；在 examples/modules/model.rs 放原 mod 内部定义（不要额外嵌套 mod model）。运行原 example 名称。 |
| 16 | `let length = items.iter().find_map(|s| {let t=s.trim(); (!t.is_empty()).then_some(t.len())});`，items 可为 &[&str]，空切片 None。 |
| 17 | 源码已含 PortError::Zero；另试 `assert!(matches!(parse("0"), Err(PortError::Zero))); assert!(matches!(parse("x"), Err(PortError::Parse(_))));`。 |
| 18 | 阶段 04 使用 BTreeMap 保证稳定顺序；HashMap 可用相同 entry API。 |
| 19 | 添加 `fn enabled_default() -> bool { true }`，改为 `#[serde(default = "enabled_default")]`；相应断言缺省 enabled 为 true。缺少 name仍应报错。 |
| 20 | `let file=std::fs::File::open("sample.txt")?; let count=nonempty(std::io::BufReader::new(file))?;`，main 返回 io::Result<()>。 |
| 21 | 源例已演示 Weak；最后一个 strong owner Drop 后，`weak.upgrade().is_none()`。不要继续访问已销毁对象。 |
| 22 | `let r=list.borrow(); assert!(list.try_borrow_mut().is_err()); drop(r); assert!(list.try_borrow_mut().is_ok());`。 |
| 23 | 源例含该测试，进一步把工作量参数化；检查 join 完成，锁中只做计数，不在锁里 sleep/IO。 |
| 24 | `let tx2=tx.clone();` 分别 move 到两个生产者，主线程不保留 tx；rx.iter() 在两者发送端关闭且队列 drain 后结束。 |
| 25 | 普通 spawn 常要求所捕获值 'static，不能直接借用短生命周期局部变量；scope 保证所有子线程在离开作用域前结束。例中无需 Arc。 |
| 26 | `let a=job(2).await; let b=job(3).await;` 变串行；join! 并发 poll，结果一致，不用一次时间测量宣称性能指标。 |
| 27 | 源例 spawn pending 已验证 abort；若把 handle drop，任务会继续后台运行。 |
| 28 | 源例 timeout(pending) 确定失败；将 pending 换成较长的 sleep。shutdown 通道 ready 后应离开任务循环。`select!` 不保证撤销外部 IO。 |
| 29 | 将 Semaphore::new(2) 改成 1，仍输出全部结果；`timeout(Duration::from_millis(10), sem.acquire()).await` 失败时无许可；许可 Drop 才释放。 |
| 30 | 路由新增 `get(|| async { axum::http::StatusCode::NOT_FOUND })`，调用 `send().await?.error_for_status().is_err()`；不要读取错误页当成功。 |
| 31 | `#[derive(serde::Deserialize)] struct Q { verbose: Option<bool> }`，handler 参数 `Query(q): Query<Q>`；Path<u32> 的非法 ID 测试 Request uri("/models/abc")，应为 400。 |
| 32 | 源例已覆盖空名称；构造 Body 为 `Body::from("{")` 且 content-type application/json，断言 400；类型不匹配通常为 422，具体以版本 extractor 为准。 |
| 33 | 启动项目 compose，export DATABASE_URL，运行 l33；错误用 Result 传播，连接阶段错误应被脱敏。不要在真实库执行破坏性 SQL。 |
| 34 | 启动本地 Redis，运行 l34；用 `redis-cli -p 56379 TTL rust-learning:demo` 观察 TTL，超过 10 秒后 key 消失。不要对生产 cache 执行清理。 |
| 35 | 数据源项目有 auth 拒绝测试；构造含 `authorization: Bearer wrong` 的请求，期待 401。业务 DB 权限需真实集成验证。 |
| 36 | `routes.insert("vision", "provider-c-vision");`（routes 需 mut）；`!routes.contains_key("unknown")`。真实 URL 和 key 必须来自可信配置。 |
| 37 | 启动 mock-upstream 与 gateway，curl -N 发 stream=true；观察多个 data event 与 [DONE]。不要按收到的单个 bytes chunk 解析完整 JSON。 |
| 38 | 按项目 README 输入 initialize、notification、tools/list、tools/call，notification 不应有响应。用未知工具测试 JSON-RPC -32602。 |
| 39 | 直接 `nums.iter().copied().sum::<u64>()`；对照先 collect::<Vec<_>>() 再迭代。用 release、预热、多次采样、black_box；优化器可能消除工作。 |
| 40 | 按 PyO3 lab README 创建 venv、maturin develop、python smoke.py；Docker 构建后 `docker inspect --format '{{.Config.User}}' learn-gateway` 预期 10001，实际镜像需要本机验证。 |

> 源码里 unwrap / expect 仅用于固定示例或测试断言时有明确前提；生产中应该传播外部输入与 IO 错误。
