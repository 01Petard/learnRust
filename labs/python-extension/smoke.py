import learn_rust_native

assert learn_rust_native.dot([1, 2], [3, 4]) == 11
try:
    learn_rust_native.dot([1], [])
except ValueError:
    pass
else:
    raise AssertionError("expected ValueError")
print("PyO3 smoke test passed")
