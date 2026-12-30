# PyO3 实验：将 CPU 热点封装成 Python 模块

独立 workspace，不影响主课程。需要 Python 3.10+ 和 Rust stable。输入 list 会复制转换为 Vec，适合说明边界成本，不代表这个点积比 NumPy 更快。

```bash
cd labs/python-extension
python3 -m venv .venv
source .venv/bin/activate
python -m pip install 'maturin>=1.8,<2'
maturin develop
python smoke.py
```

Python list -> Rust Vec -> 点积 -> Python float；无效长度返回 ValueError；生产场景通常应考虑 NumPy buffer/零拷贝等更适合的接口。此示例未释放 GIL；如果 CPU 计算很长，应在确认 Python 对象不跨边界后研究 PyO3 的 detach API，且做好线程安全验证。
