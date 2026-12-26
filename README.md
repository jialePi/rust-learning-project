# ![Learn Rust · Rust 双语教程](.github/cover.svg)

[![Rust checks](https://github.com/jialePi/rust-learning-project/actions/workflows/rust.yml/badge.svg?branch=main)](https://github.com/jialePi/rust-learning-project/actions/workflows/rust.yml)

[30-day plan · 30 天计划](docs/30-day-plan.md) · [Chapters · 章节](#chapters) · [Challenges · 闯关](exercises/README.md) · [Task manager · 任务管理器](docs/16-capstone.md#try-the-task-manager) · [Changes · 更新记录](CHANGELOG.md) · [Contribute · 参与](CONTRIBUTING.md)

Learn Rust in English and Chinese. Follow one topic from a short chapter through a runnable example, then test your own solution. The final project is a file-backed task manager.

从第 03 章试试所有权。把示例中的中文改成另一段文字，观察借用前后的值。再挑一个函数去掉引用，看看编译器在哪一行拦住你。

## Start here · 从这里开始

Install [Rust 1.85 or later](https://rustup.rs/) for edition 2024. Run these commands in the repository root.

安装 Rust 1.85 或更新版本。在仓库根目录运行以下命令，第一行会列出本章的讲义、练习和解答路径。

```sh
cargo run -- show 03
cargo run --example 02_ownership -- 学习
cargo test --doc chapter_03
```

| Goal · 目标 | Command · 命令 |
| --- | --- |
| Pick a stage · 选择阶段 | `cargo run -- stage` |
| Browse all chapters · 查看所有章节 | `cargo run -- list` |
| Try the capstone · 查看毕业项目用法 | `cargo run --bin capstone_task_manager -- help` |

For a first challenge, edit [starter.rs](exercises/level_01_basics/starter.rs), then run the command below. The two unfinished functions should fail their tests until you implement them.

[实战五关](exercises/README.md)使用单独的测试。先补全第一关的两个函数，再检查自己的实现。根目录的 `cargo test` 验证参考实现。

```sh
cargo test --manifest-path exercises/Cargo.toml --test level_01
```

## Chapters

Choose a chapter or use the [daily checklist · 每日打卡表](docs/daily-checklist.md). 先尝试练习，再打开同一行的答案。

| № | Chapter · 章节 | Practice | Review |
| --- | --- | --- | --- |
| 00 | [Roadmap · 学习路线](docs/00-roadmap.md) | — | — |
| 01 | [Setup · 环境安装](docs/01-environment.md) | [Try · 练习](docs/exercises/01-exercises.md) | [Key · 答案](docs/solutions/01-solutions.md) |
| 02 | [Syntax · 基础语法](docs/02-basics.md) | [Try · 练习](docs/exercises/02-exercises.md) | [Key · 答案](docs/solutions/02-solutions.md) |
| 03 | [Ownership · 所有权与借用](docs/03-ownership.md) | [Try · 练习](docs/exercises/03-exercises.md) | [Key · 答案](docs/solutions/03-solutions.md) |
| 04 | [Types · 结构体、枚举与匹配](docs/04-structs-enums-match.md) | [Try · 练习](docs/exercises/04-exercises.md) | [Key · 答案](docs/solutions/04-solutions.md) |
| 05 | [Modules · 模块与包](docs/05-modules-crates.md) | [Try · 练习](docs/exercises/05-exercises.md) | [Key · 答案](docs/solutions/05-solutions.md) |
| 06 | [Errors · 错误处理](docs/06-error-handling.md) | [Try · 练习](docs/exercises/06-exercises.md) | [Key · 答案](docs/solutions/06-solutions.md) |
| 07 | [Generics · 泛型与 Trait](docs/07-generics-traits.md) | [Try · 练习](docs/exercises/07-exercises.md) | [Key · 答案](docs/solutions/07-solutions.md) |
| 08 | [Lifetimes · 生命周期](docs/08-lifetimes.md) | [Try · 练习](docs/exercises/08-exercises.md) | [Key · 答案](docs/solutions/08-solutions.md) |
| 09 | [Collections · 集合与字符串](docs/09-collections.md) | [Try · 练习](docs/exercises/09-exercises.md) | [Key · 答案](docs/solutions/09-solutions.md) |
| 10 | [Iterators · 迭代器与闭包](docs/10-iterators-closures.md) | [Try · 练习](docs/exercises/10-exercises.md) | [Key · 答案](docs/solutions/10-solutions.md) |
| 11 | [Testing · 测试与工具](docs/11-testing-tooling.md) | [Try · 练习](docs/exercises/11-exercises.md) | [Key · 答案](docs/solutions/11-solutions.md) |
| 12 | [Smart pointers · 智能指针](docs/12-smart-pointers.md) | [Try · 练习](docs/exercises/12-exercises.md) | [Key · 答案](docs/solutions/12-solutions.md) |
| 13 | [Concurrency · 并发](docs/13-concurrency.md) | [Try · 练习](docs/exercises/13-exercises.md) | [Key · 答案](docs/solutions/13-solutions.md) |
| 14 | [Async · 异步](docs/14-async.md) | [Try · 练习](docs/exercises/14-exercises.md) | [Key · 答案](docs/solutions/14-solutions.md) |
| 15 | [Ecosystem · 工程实践](docs/15-ecosystem.md) | [Try · 练习](docs/exercises/15-exercises.md) | [Key · 答案](docs/solutions/15-solutions.md) |
| 16 | [Capstone · 任务管理器](docs/16-capstone.md) | [Try · 练习](docs/exercises/16-exercises.md) | [Key · 答案](docs/solutions/16-solutions.md) |
| 17 | [Glossary · 双语词汇表](docs/17-rust-terminology.md) | — | — |
| 18 | [Diagnostics · 读懂编译错误](docs/18-common-compiler-errors.md) | — | — |

## Capstone · 任务管理器

The [CLI](src/bin/capstone_task_manager.rs) parses commands. The [task store](src/capstone/task_tracker.rs) manages IDs, updates and JSON exports. Follow the [walkthrough](docs/16-capstone.md#try-the-task-manager) in a separate directory so you can experiment without changing existing task data.

试着添加、完成、导出一条任务，再重启程序检查结果。任务和默认导出文件保存在当前目录的 `data/` 下。请用独立目录练习，避免改动原有数据。

<details>
<summary>All eight examples · 八个可运行示例</summary>

```sh
cargo run --example 01_basics
cargo run --example 02_ownership
cargo run --example 03_structs_enums
cargo run --example 04_error_handling
cargo run --example 05_generics_traits
cargo run --example 06_collections_iterators
cargo run --example 07_concurrency
cargo run --example 08_async_intro
cargo run --example 08_async_intro -- --wake
```

Compare the last two runs to see how a future wakes the executor. 最后两条命令使用同一个示例，对比普通运行与唤醒过程。

</details>

## Testing · 验证

```sh
cargo test --locked --all-targets
cargo test --locked --doc
```

Run both commands. The second checks the snippets embedded in the book, including examples where the compiler should reject the code.

第 02、03、08、12 章包含 `compile_fail` 示例。编译器按预期拒绝这些代码时，文档测试才会通过。
