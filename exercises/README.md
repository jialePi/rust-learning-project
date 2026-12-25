# Five Rust challenges · Rust 实战五关

Open a terminal at the repository root. Pick a level below and run its command. Each unfinished `todo!()` deliberately fails a check. Edit only that level’s `starter.rs`, rerun the same command and read the failing assertion in `checks.rs`. Once all checks pass, compare your code with `solution.rs`.

在仓库根目录打开终端，选一关运行下表中的命令。未完成的 `todo!()` 会触发测试失败。只改本关的 `starter.rs`，重复执行同一条命令。可查看 `checks.rs` 中失败的断言，全部通过后再对照 `solution.rs`。

| Level · 关卡 | Test your code · 检查自己的代码 |
| --- | --- |
| [01 Basics · 基础语法](level_01_basics/README.md) | `cargo test --manifest-path exercises/Cargo.toml --test level_01` |
| [02 Ownership · 所有权](level_02_ownership/README.md) | `cargo test --manifest-path exercises/Cargo.toml --test level_02` |
| [03 Errors · 错误处理](level_03_errors/README.md) | `cargo test --manifest-path exercises/Cargo.toml --test level_03` |
| [04 Collections · 集合](level_04_collections/README.md) | `cargo test --manifest-path exercises/Cargo.toml --test level_04` |
| [05 Task model · 任务建模](level_05_capstone_prep/README.md) | `cargo test --manifest-path exercises/Cargo.toml --test level_05` |

## Check your progress · 检查进度

Run all five starters with `cargo test --manifest-path exercises/Cargo.toml --no-fail-fast`. The summary lists unfinished levels. An unfinished function may also produce an unused variable warning.

运行 `cargo test --manifest-path exercises/Cargo.toml --no-fail-fast` 可一次检查五关，汇总里能看到哪些关卡还没通过。未完成的函数也可能产生参数未使用的警告。

The root project runs the same checks against the reference solutions with `cargo test --test challenges`. This keeps `cargo test` usable while you work through the levels.

主项目的 `cargo test --test challenges` 用同一组测试检查参考答案。即使你的练习还没做完，仓库根目录的 `cargo test` 也能正常运行。
