# 项目一：Git Digest — 多仓库提交摘要

把日常 Git 周报统计做成独立 Rust CLI。技术：Clap、Serde、Command、BTreeMap、Result。所有命令只读取本地仓库，**不会提交、推送或修改 Git 记录**。

## API / 参数

```bash
cargo run --locked -p git-digest -- --help
cargo run --locked -p git-digest -- \
  /path/to/forge-server /path/to/ml-server \
  --since '2026-12-14 00:00:00 +0800' --until '2026-12-19 00:00:00 +0800' \
  --email 'you@example.com' --all --json
```

位置参数为仓库路径，可多个；since 必填，until 可选；默认只统计当前 HEAD 可达提交，--all 统计所有 refs 可达提交且 Git 对同一仓库内的 commit 去重；默认不计 merge commit。日期按 Git log 的提交者时间过滤，邮箱取作者邮箱，ASCII 大小写归一化。本地时间应显式提供时区。跨仓库相同 commit 不全局去重，此处统计的是每仓提交数。边界与 Git 自身过滤语义一致，不能把它当精确半开区间 SQL。

## 实现步骤

1. 先实现 summarize：逐行拆分 commit hash 与 author email，不解析主题；Hash 来自 Git，邮件值只用于统计。
2. 把读取仓库与纯逻辑分离，使用 Command::arg 而非 shell 拼接。
3. 用 Clap 解析参数，处理 git 非零退出、无效 UTF-8、空输出。
4. 输出表格式文本或稳定 JSON，校验数值。

```text
git log -> stdout -> summarize -> RepoReport[] -> text / JSON
             |           |
       exit status      pure tests
```

## 无需真实仓库的练习验证

```bash
cargo test --locked -p git-digest
tmp=$(mktemp -d)
git -C "$tmp" init
git -C "$tmp" -c user.name=Demo -c user.email=demo@example.test commit --allow-empty -m demo
cargo run --locked -p git-digest -- "$tmp" --since "2000-01-01" --json
rm -r "$tmp"
```

期望唯一仓库 commits=1，authors 中 demo@example.test=1。若 Git 仓库为空且 HEAD 不存在，Git 可能报错，CLI 会明确失败。该工具不会隐式吞掉任一仓库的错误。

## 进阶

- 日历按作者时间过滤（与当前 Git committer 时间语义区分）。
- 额外输出按天、按仓库统计、导出 CSV。
- 大型历史目前由 Command::output 一次性读取；改用 stdout 管道逐行 BufRead，并确保检查子进程退出状态。
- AI 审查：邮箱与路径是否对齐需求，是否无意执行 shell 或输出敏感路径，统计口径是否写进文档。
