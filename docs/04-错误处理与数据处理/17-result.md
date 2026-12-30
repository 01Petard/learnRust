# 17 · Result、? 与错误上下文

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l17_result.rs)

## 原理与使用场景

Result<T,E> 表达预期失败；? 对 Err 提前返回，并在类型匹配时通过 From 转换错误；它不会自动抛异常。库公开有意义的错误类型，应用边界可用 anyhow 添加上下文和错误链。日志不得包含密钥或完整 DSN。

## Java 对照

Java checked exception 要捕获或声明，而 Result 是普通返回值，编译器可提醒未使用的 must_use 值。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l17_result
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
use std::{fmt, num::ParseIntError};
#[derive(Debug)]
enum PortError {
    Parse(ParseIntError),
    Zero,
}
impl fmt::Display for PortError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse(e) => write!(f, "invalid port: {e}"),
            Self::Zero => write!(f, "port cannot be zero"),
        }
    }
}
impl std::error::Error for PortError {}
impl From<ParseIntError> for PortError {
    fn from(e: ParseIntError) -> Self {
        Self::Parse(e)
    }
}
fn parse(s: &str) -> Result<u16, PortError> {
    let port = s.parse()?;
    if port == 0 {
        return Err(PortError::Zero);
    }
    Ok(port)
}
fn main() {
    assert_eq!(parse("8080").unwrap(), 8080);
    assert!(parse("0").is_err());
    assert!(parse("x").is_err());
}
```

## 容易踩的坑

不要 catch 所有失败后返回成功；panic 主要表示不可恢复的不变量违反，不处理正常网络/解析错误。

## AI Coding 审查要点

AI 遇到 ? 的类型错误，要求解释错误类型转换而不是全部 unwrap。

## 随堂练习

增加端口为 0 时的自定义错误，并测试非法文本。

