# Rust Learning Project: From First Contact to Real Projects | Rust 学习项目：从入门到真实项目

## What This Repository Is | 这个仓库是什么

This repository is a structured Rust learning scaffold. It is not only a collection of notes. It combines chapter-based documentation, runnable examples, exercise prompts, solution notes, and a capstone project path so that learning can move from reading to implementation.

这个仓库是一个结构化的 Rust 学习脚手架。它不只是笔记合集，而是把章节文档、可运行示例、练习题、参考答案和毕业项目路线组合在一起，让学习过程可以从阅读顺利过渡到实现。

The project is especially useful if you want a guided path rather than a loose pile of links. It is designed to help you build both conceptual understanding and engineering habits.

如果你想要的不是一堆零散链接，而是一条有节奏的学习路径，这个项目会更合适。它的设计目标是同时帮助你建立概念理解和工程习惯。

## What You Will Learn | 你将学到什么

The learning path covers four broad layers:

1. foundations: environment, syntax, functions, control flow
2. core Rust: ownership, borrowing, slices, structs, enums, pattern matching
3. reusable engineering: modules, error handling, generics, traits, lifetimes, collections, iterators, testing
4. advanced practice: smart pointers, concurrency, async, ecosystem tools, and a capstone project

整套学习路径大致覆盖四层：

1. 基础层：环境、语法、函数、控制流
2. Rust 核心层：所有权、借用、切片、结构体、枚举、模式匹配
3. 工程复用层：模块、错误处理、泛型、trait、生命周期、集合、迭代器、测试
4. 进阶实战层：智能指针、并发、异步、生态工具，以及毕业项目

The repository now also includes support chapters for bilingual Rust terminology and for learning how to read common compiler errors.

这个仓库现在还额外包含了辅助章节：Rust 双语术语词汇表，以及“如何阅读常见编译器报错”的专题。

## Repository Structure | 仓库结构

```text
rust_learning_project/
├─ docs/                    # Main tutorial chapters
│  ├─ exercises/            # Chapter exercises
│  └─ solutions/            # Solution notes
├─ exercises/               # Code challenge levels
├─ examples/                # Runnable sample programs
├─ src/
│  ├─ bin/                  # Capstone executable
│  ├─ capstone/             # Capstone core modules
│  ├─ fundamentals.rs       # Testable beginner functions
│  ├─ intermediate.rs       # Testable intermediate functions
│  ├─ lib.rs                # Library entry
│  ├─ main.rs               # Learning navigation CLI
│  └─ lessons.rs            # Chapter index
├─ tests/                   # Integration tests
├─ Cargo.toml
└─ README.md
```

```text
rust_learning_project/
├─ docs/                    # 主教程章节
│  ├─ exercises/            # 每章练习题
│  └─ solutions/            # 每章参考答案
├─ exercises/               # 代码闯关目录
├─ examples/                # 可运行示例
├─ src/
│  ├─ bin/                  # 毕业项目可执行入口
│  ├─ capstone/             # 毕业项目核心模块
│  ├─ fundamentals.rs       # 入门阶段可测试函数
│  ├─ intermediate.rs       # 进阶阶段可测试函数
│  ├─ lib.rs                # 库入口
│  ├─ main.rs               # 学习导航 CLI
│  └─ lessons.rs            # 章节索引
├─ tests/                   # 集成测试
├─ Cargo.toml
└─ README.md
```

## Main Documentation Path | 主线文档路径

| # | Chapter · 章节 | Practice · 练习 | Notes · 参考 |
|---|---|---|---|
| 00 | [Roadmap and Study Method · 学习路线与学习方法](docs/00-roadmap.md) | — | — |
| 01 | [Environment Setup and Your First Program · 环境安装与第一个程序](docs/01-environment.md) | [Try it · 动手](docs/exercises/01-exercises.md) | [Review · 对照](docs/solutions/01-solutions.md) |
| 02 | [Basic Syntax · 基础语法](docs/02-basics.md) | [Try it · 动手](docs/exercises/02-exercises.md) | [Review · 对照](docs/solutions/02-solutions.md) |
| 03 | [Ownership, Borrowing, References, and Slices · 所有权、借用、引用与切片](docs/03-ownership.md) | [Try it · 动手](docs/exercises/03-exercises.md) | [Review · 对照](docs/solutions/03-solutions.md) |
| 04 | [Structs, Enums, and Pattern Matching · 结构体、枚举与模式匹配](docs/04-structs-enums-match.md) | [Try it · 动手](docs/exercises/04-exercises.md) | [Review · 对照](docs/solutions/04-solutions.md) |
| 05 | [Modules, Packages, Crates, and `use` · 模块、包、Crate 与 `use`](docs/05-modules-crates.md) | [Try it · 动手](docs/exercises/05-exercises.md) | [Review · 对照](docs/solutions/05-solutions.md) |
| 06 | [Error Handling · 错误处理](docs/06-error-handling.md) | [Try it · 动手](docs/exercises/06-exercises.md) | [Review · 对照](docs/solutions/06-solutions.md) |
| 07 | [Generics and Traits · 泛型与 Trait](docs/07-generics-traits.md) | [Try it · 动手](docs/exercises/07-exercises.md) | [Review · 对照](docs/solutions/07-solutions.md) |
| 08 | [Lifetimes · 生命周期](docs/08-lifetimes.md) | [Try it · 动手](docs/exercises/08-exercises.md) | [Review · 对照](docs/solutions/08-solutions.md) |
| 09 | [Collections and Strings · 集合与字符串](docs/09-collections.md) | [Try it · 动手](docs/exercises/09-exercises.md) | [Review · 对照](docs/solutions/09-solutions.md) |
| 10 | [Iterators and Closures · 迭代器与闭包](docs/10-iterators-closures.md) | [Try it · 动手](docs/exercises/10-exercises.md) | [Review · 对照](docs/solutions/10-solutions.md) |
| 11 | [Testing and Tooling · 测试与工具链](docs/11-testing-tooling.md) | [Try it · 动手](docs/exercises/11-exercises.md) | [Review · 对照](docs/solutions/11-solutions.md) |
| 12 | [Smart Pointers · 智能指针](docs/12-smart-pointers.md) | [Try it · 动手](docs/exercises/12-exercises.md) | [Review · 对照](docs/solutions/12-solutions.md) |
| 13 | [Concurrency · 并发](docs/13-concurrency.md) | [Try it · 动手](docs/exercises/13-exercises.md) | [Review · 对照](docs/solutions/13-solutions.md) |
| 14 | [Async · 异步](docs/14-async.md) | [Try it · 动手](docs/exercises/14-exercises.md) | [Review · 对照](docs/solutions/14-solutions.md) |
| 15 | [Engineering Practice and Ecosystem · 工程化与生态](docs/15-ecosystem.md) | [Try it · 动手](docs/exercises/15-exercises.md) | [Review · 对照](docs/solutions/15-solutions.md) |
| 16 | [Capstone Project · 毕业实战项目](docs/16-capstone.md) | [Try it · 动手](docs/exercises/16-exercises.md) | [Review · 对照](docs/solutions/16-solutions.md) |
| 17 | [Rust Terminology and Bilingual Glossary · Rust 术语与双语词汇表](docs/17-rust-terminology.md) | — | — |
| 18 | [Common Compiler Errors and How to Read Them · 常见编译器报错与阅读方法](docs/18-common-compiler-errors.md) | — | — |

## How to Use the Project | 如何使用这个项目

### Read the roadmap first | 先读路线图

Install [Rust](https://rustup.rs/) 1.85 or newer for edition 2024. Open a terminal in the repository root and run the learning navigator.

安装支持 2024 版的 [Rust](https://rustup.rs/) 1.85 或更新版本。在仓库根目录运行学习导航。

```bash
cargo run
```

### List all chapters | 查看全部章节

```bash
cargo run -- list
```

### Inspect one chapter summary | 查看单章概要

```bash
cargo run -- show 03
```

### View the learning stages | 查看学习阶段

```bash
cargo run -- stage
```

### Run sample programs | 运行示例程序

```bash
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

In the examples, `writeln!(out, ...)?` prints a line and passes any write error to `write_example`. That helper handles a reader closing the pipe early, as in `cargo run --example 01_basics | head -n 1`. Other write errors still fail the command. Chapter 06 explains `?`.

示例用 `writeln!(out, ...)?` 输出一行，并把写入错误交给 `write_example` 处理。例如执行 `cargo run --example 01_basics | head -n 1` 时，读取方可能提前关闭管道，程序仍能正常退出。其他写入错误会让命令失败。第 06 章会讲解 `?`。

### Run tests | 运行测试

```bash
cargo test
```

The default run includes the Rust examples embedded in the chapters. Run `cargo test --doc` to check just those examples. Chapter 02 deliberately returns the wrong type and chapter 03 moves a borrowed string too early. Those two tests pass when the compiler rejects the code. If you use `cargo test --all-targets`, run `cargo test --doc` separately.

默认测试会检查各章中的 Rust 示例。单独检查这些示例可运行 `cargo test --doc`。第 02 章故意写错了返回类型，第 03 章在借用结束前移动了字符串。编译器拒绝这两个示例时，对应的测试才会通过。若使用 `cargo test --all-targets`，还需单独运行 `cargo test --doc`。

### Get feedback on your code | 检查自己的练习

Open the [five challenges](exercises/README.md) and edit [the first starter](exercises/level_01_basics/starter.rs). The command below checks your implementation. Expect failures until you fill in the two functions. The root `cargo test` checks the reference solutions.

打开[实战五关](exercises/README.md)，修改[第一关起始代码](exercises/level_01_basics/starter.rs)。用下方命令检查自己的实现。两个函数写完之前，测试失败是正常的。根目录的 `cargo test` 检查参考答案。

```bash
cargo test --manifest-path exercises/Cargo.toml --test level_01
```

### Explore the capstone CLI | 体验毕业项目 CLI

```bash
cargo run --bin capstone_task_manager -- help
```

Run the [task manager walkthrough](docs/16-capstone.md#try-the-task-manager) in a separate directory to keep the sample data intact.

按[任务管理器实操](docs/16-capstone.md#try-the-task-manager)在独立目录运行，保留仓库的示例数据。

## Recommended Study Flow | 推荐学习流程

The best rhythm for most learners is:

1. read one chapter in `docs/`
2. run one example in `examples/`
3. do the matching file in `docs/exercises/`
4. compare with `docs/solutions/`
5. make one small modification of your own

对大多数学习者来说，最好的节奏通常是：

1. 读 `docs/` 里的对应章节
2. 跑 `examples/` 里的对应示例
3. 完成 `docs/exercises/` 中匹配练习
4. 对照 `docs/solutions/`
5. 再自己做一个小改动

This “read, run, solve, compare, modify” loop is much more effective than passive reading alone.

这种“读一遍、跑一遍、做一遍、对照一遍、再改一遍”的闭环，通常远比只看文档有效。

## What Has Been Added Beyond the Basics | 相比基础版新增了什么

The repository now includes:

- English-first bilingual tutorial chapters
- bilingual exercise guides
- bilingual solution notes
- terminology glossaries
- common compiler error analysis
- a 30-day learning plan
- a daily checklist

当前仓库相比最初版本，已经额外补充了：

- 英文主导的双语教程章节
- 双语练习说明
- 双语参考答案
- 术语词汇表
- 常见编译器报错解析
- 30 天学习计划
- 每日打卡表

## Capstone Ideas | 毕业项目方向建议

### 1. Task manager CLI | 命令行任务管理器

This is the most direct path if you want to practice structs, enums, file I/O, error handling, modules, and tests.

如果你想重点练习结构体、枚举、文件读写、错误处理、模块拆分和测试，这是最直接的方向。

### 2. Multi-threaded log analyzer | 多线程日志分析器

This is a strong option if you want more practice with strings, `HashMap`, iterators, threading, and shared state.

如果你想更多练习字符串、`HashMap`、迭代器、线程和共享状态，这是很好的方向。

### 3. Mini async client or crawler | 迷你异步客户端或爬虫

This is suitable if you want to enter async, networking, and ecosystem-level project structure.

如果你想进入异步、网络请求和更真实的生态工程结构，这个方向会很合适。

## Study Advice | 学习建议

### Do not only read | 不要只看不写

Rust is a language where understanding usually solidifies only after rewriting, breaking, and fixing code.

Rust 是那种“真正理解通常发生在你重写、写坏、再修好代码之后”的语言。

### Ownership is the first real wall | 所有权是第一道真正的墙

If chapter `03` feels slow, that is normal. It is the conceptual core of the language.

如果第 `03` 章学得很慢，这是很正常的，因为它就是这门语言最核心的概念区。

### Treat compiler errors as feedback | 把编译器错误当作反馈

Rust compiler messages are often dense, but they are also unusually educational. The goal is not merely to remove the error, but to understand the violated rule.

Rust 编译器报错往往很密集，但也非常有教学价值。目标不只是“把红字消掉”，而是弄清楚到底违反了哪条规则。

## 30-Day Plan and Daily Use | 30 天计划与日常使用

- [30-day study plan · 30 天学习计划](docs/30-day-plan.md)
- [Daily checklist · 每日打卡表](docs/daily-checklist.md)

## Important Note About Verification | 关于验证的重要说明

The documentation and structure in this repository are prepared to work with Cargo commands, examples, and tests. If your current shell environment does not expose `cargo`, make sure the Rust toolchain is installed and available in your PATH before running the commands above.

这个仓库里的文档和结构，都是围绕 Cargo 命令、示例和测试设计的。如果你当前 shell 环境里没有 `cargo`，请先确认 Rust 工具链已经安装并正确加入 PATH，再执行上面的命令。

## Minimal Daily Loop | 每日最小闭环

If your time is limited, do this:

1. read one chapter
2. run one example
3. make one code change
4. write three lines of reflection

如果你的时间很少，可以执行这个最小闭环：

1. 学 1 个章节
2. 跑 1 个示例
3. 改 1 处代码
4. 写 3 句复盘

Consistency matters more than volume. Thirty steady days usually teach more than three chaotic weekends.

稳定性比单次投入量更重要。持续 30 天的稳定练习，通常比三个混乱周末更能真正建立能力。
