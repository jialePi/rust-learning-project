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

The current chapter sequence includes:

- `00` roadmap and study method
- `01` environment and first program
- `02` basic syntax
- `03` ownership and borrowing
- `04` structs, enums, and pattern matching
- `05` modules and project structure
- `06` error handling
- `07` generics and traits
- `08` lifetimes
- `09` collections and strings
- `10` iterators and closures
- `11` testing and tooling
- `12` smart pointers
- `13` concurrency
- `14` async
- `15` engineering practice and ecosystem
- `16` capstone planning
- `17` Rust terminology glossary
- `18` common compiler errors

当前主线章节包括：

- `00` 学习路线与学习方法
- `01` 环境与第一个程序
- `02` 基础语法
- `03` 所有权与借用
- `04` 结构体、枚举与模式匹配
- `05` 模块与项目结构
- `06` 错误处理
- `07` 泛型与 trait
- `08` 生命周期
- `09` 集合与字符串
- `10` 迭代器与闭包
- `11` 测试与工具链
- `12` 智能指针
- `13` 并发
- `14` 异步
- `15` 工程化与生态
- `16` 毕业项目规划
- `17` Rust 术语词汇表
- `18` 常见编译器报错

## How to Use the Project | 如何使用这个项目

### Read the roadmap first | 先读路线图

Start here:

```bash
cargo run
```

从这里开始：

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
```

### Run tests | 运行测试

```bash
cargo test
```

### Explore the capstone CLI | 体验毕业项目 CLI

```bash
cargo run --bin capstone_task_manager -- help
```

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

Use the study plan here:

- [docs/30-day-plan.md](/Users/joyler/rust-learning-project/docs/30-day-plan.md)

使用这份学习计划：

- [docs/30-day-plan.md](/Users/joyler/rust-learning-project/docs/30-day-plan.md)

Use the daily checklist here:

- [docs/daily-checklist.md](/Users/joyler/rust-learning-project/docs/daily-checklist.md)

使用这份打卡表：

- [docs/daily-checklist.md](/Users/joyler/rust-learning-project/docs/daily-checklist.md)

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
