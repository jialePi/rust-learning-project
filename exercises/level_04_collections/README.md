# Level 04 · Collections · 集合与迭代器

[Read · 复习](../../docs/09-collections.md) · [Edit · 动手](starter.rs) · [Checks · 测试](checks.rs)

Build a `Vec` of even numbers squared in `even_squares`. Keep input order and duplicates. Assume the squares fit in `i32`. In `count_words`, split on whitespace and count case-sensitive words with a `HashMap`.

在 `even_squares` 中用迭代器筛出偶数并计算平方，按原顺序收集到 `Vec`，保留重复值。假定平方在 `i32` 范围内。在 `count_words` 中按空白字符分词并用 `HashMap` 计数，区分大小写。

Run from the repository root. 在仓库根目录执行。

```bash
cargo test --manifest-path exercises/Cargo.toml --test level_04
```

[Compare after passing · 通过后对照](solution.rs) · [All levels · 全部关卡](../README.md)
