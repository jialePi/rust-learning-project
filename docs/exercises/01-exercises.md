# 01 Exercises: Environment and First Program | 01 练习：环境与第一个程序

## Learning Goal | 练习目标

Use these tasks to confirm that your toolchain is not just installed, but understood.

这些练习用来确认：你的工具链不仅“装好了”，而且“真的理解了”。

## Core Tasks | 核心任务

1. Explain the difference between `rustup`, `rustc`, and `cargo`.
2. Create a new Rust project and describe the role of `Cargo.toml`.
3. Run `cargo run`, `cargo build`, and `cargo check`, then summarize the difference.

1. 解释 `rustup`、`rustc` 和 `cargo` 的区别。
2. 新建一个 Rust 项目，并说明 `Cargo.toml` 的作用。
3. 运行 `cargo run`、`cargo build` 和 `cargo check`，总结它们的区别。

## Stretch Task | 挑战题

Describe, in your own words, how a minimal Rust project becomes an executable from source files.

用自己的话描述：一个最小 Rust 项目是如何从源代码变成可执行文件的。

## Hints | 提示

- think in layers: toolchain manager, compiler, workflow tool
- look at the project tree after `cargo new`
- compare “checking” versus “producing artifacts”

提示：

- 按层次去想：工具链管理器、编译器、工作流工具
- `cargo new` 之后观察项目目录树
- 比较“检查代码”和“真正产生产物”的区别
