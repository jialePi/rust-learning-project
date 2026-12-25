# Level 01 · Basics · 基础语法

[Read · 复习](../../docs/02-basics.md) · [Edit · 动手](starter.rs) · [Checks · 测试](checks.rs)

Use a loop or a range to sum the integers from 1 through `n` in `sum_to`. Return 0 for `n = 0`. Assume the sum fits in a `u32`. In `grade`, return `"A"` for 90 or higher, `"B"` for 75 through 89 and `"C"` for lower scores.

用循环或区间实现 `sum_to`，求 1 到 `n` 的和，两端都包含。输入 0 时返回 0，假定结果在 `u32` 范围内。用条件分支实现 `grade`，90 分及以上返回 `"A"`，75 至 89 分返回 `"B"`，其余返回 `"C"`。

Run from the repository root. 在仓库根目录执行。

```bash
cargo test --manifest-path exercises/Cargo.toml --test level_01
```

[Compare after passing · 通过后对照](solution.rs) · [All levels · 全部关卡](../README.md)
