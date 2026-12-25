# Level 02 · Ownership · 所有权

[Read · 复习](../../docs/03-ownership.md) · [Edit · 动手](starter.rs) · [Checks · 测试](checks.rs)

Use shared and mutable borrows. Make `length_of` return the UTF-8 byte count and `append_world` append `" world"` in place. Return a slice up to the first ASCII space from `first_word`. With no space, return the whole input.

练习共享借用和可变借用。`length_of` 返回 UTF-8 字节数，`append_world` 在原字符串后追加 `" world"`。`first_word` 返回第一个半角空格之前的原文切片，没有空格时返回整个输入。

Run from the repository root. 在仓库根目录执行。

```bash
cargo test --manifest-path exercises/Cargo.toml --test level_02
```

[Compare after passing · 通过后对照](solution.rs) · [All levels · 全部关卡](../README.md)
