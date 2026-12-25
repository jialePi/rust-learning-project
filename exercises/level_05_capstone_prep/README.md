# Level 05 · Task model · 毕业项目预热

[Read · 复习](../../docs/16-capstone.md) · [Edit · 动手](starter.rs) · [Checks · 测试](checks.rs)

Use the supplied `TaskStatus` enum. In `Task::new`, keep the supplied ID, own the title as a `String` and start in `Todo`. Make `is_done` return true exactly when the current status is `Done`.

使用已有的 `TaskStatus` 枚举。在 `Task::new` 中保留传入的 ID，用 `String` 持有标题，初始状态设为 `Todo`。仅当当前状态为 `Done` 时，`is_done` 返回真。

Run from the repository root. 在仓库根目录执行。

```bash
cargo test --manifest-path exercises/Cargo.toml --test level_05
```

[Compare after passing · 通过后对照](solution.rs) · [All levels · 全部关卡](../README.md)
