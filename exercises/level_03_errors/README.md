# Level 03 · Error handling · 错误处理

[Read · 复习](../../docs/06-error-handling.md) · [Edit · 动手](starter.rs) · [Checks · 测试](checks.rs)

Trim whitespace and parse an `i32` in `parse_and_half_even`. Return half of an even integer in `Ok`. Return `Err` for an odd integer, an invalid number or an out-of-range value. Try propagating a parse error with `?`.

在 `parse_and_half_even` 中去除首尾空白，再解析为 `i32`。偶数返回其一半并包入 `Ok`，奇数、格式错误或越界数字返回 `Err`。试试用 `?` 传播解析错误。

Run from the repository root. 在仓库根目录执行。

```bash
cargo test --manifest-path exercises/Cargo.toml --test level_03
```

[Compare after passing · 通过后对照](solution.rs) · [All levels · 全部关卡](../README.md)
