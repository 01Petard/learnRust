# 20 · 文件 IO、命令调用与数据流

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l20_file_io.rs)

## 原理与使用场景

std::fs::read_to_string 适合已知小文本；BufRead::lines 逐行处理，返回每行 Result。命令通过 Command::arg 传递参数而不是拼 shell 文本；检查退出码、编码和错误。大输入要设置合理上限。

## Java 对照

类似 Java BufferedReader 和 ProcessBuilder；Rust 文件句柄经 Drop 关闭，不需要 try-with-resources 语法。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l20_file_io
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
use std::io::{self, BufRead, Cursor};
fn nonempty(reader: impl BufRead) -> io::Result<usize> {
    let mut count = 0;
    for line in reader.lines() {
        if !line?.trim().is_empty() {
            count += 1;
        }
    }
    Ok(count)
}
fn main() -> io::Result<()> {
    assert_eq!(
        nonempty(Cursor::new(
            "a

b
"
        ))?,
        2
    );
    Ok(())
}
```

## 容易踩的坑

不要忽略 lines 中的 Err（尤其 flatten）；不可信命令参数仍可能被目标程序解释为选项。

## AI Coding 审查要点

让 AI 明确失败返回值，不执行 shell 拼接；要求测试空文件和非法输入。

## 随堂练习

将 Cursor 换成 BufReader<File>，逐行统计非空行并传播 IO 错误。

