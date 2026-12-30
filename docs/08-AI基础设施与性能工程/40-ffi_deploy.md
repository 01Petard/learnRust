# 40 · PyO3、原生扩展与 Docker 部署

[本阶段目录](README.md) · [全课程](../../README.md) · [可运行源码](../../examples/l40_ffi_deploy.rs)

## 原理与使用场景

训练和模型生态通常仍由 Python 负责；Rust 适合用 PyO3/maturin 封装明确热点，而不是重写整个 Python 服务。跨边界必须处理异常、类型转换、线程安全和复制成本。Docker 多阶段构建只将 release 二进制和运行时必要资产带入镜像。

## Java 对照

类似 JNI，但 PyO3 的绑定与 Python 解释器生命周期有专门约束；不要照搬 Java 的内存假设。

## 动手验证

在仓库根目录运行：

```bash
cargo run --example l40_ffi_deploy
```

完整代码位于可运行源码链接；先阅读，再执行。示例中的断言表达行为契约。

```rust
fn dot(a: &[f64], b: &[f64]) -> Option<f64> {
    if a.len() != b.len() {
        return None;
    }
    Some(a.iter().zip(b).map(|(x, y)| x * y).sum())
}
fn main() {
    assert_eq!(dot(&[1.0, 2.0], &[3.0, 4.0]), Some(11.0));
    assert_eq!(dot(&[1.0], &[]), None);
}
```

## 容易踩的坑

不要把 unsafe 和 FFI 当第一选择；测量跨语言调用成本。编译机和运行镜像 libc/架构必须兼容，Mac ARM 与 Linux amd64 镜像不同。

## AI Coding 审查要点

让 AI 声明输入、输出、溢出行为、Python 包装测试及目标平台；镜像使用非 root、运行时注入密钥。

## 随堂练习

执行独立 labs/python-extension 的 Python smoke test；构建项目 Dockerfile 并检查用户身份。

