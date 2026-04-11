# 01 Environment Setup and Your First Program | 01 环境安装与第一个程序

## Why This Chapter Matters | 为什么这一章重要

A weak setup creates friction everywhere else. If your tools are unstable, your editor is misconfigured, or you do not understand what `cargo` is doing, every later lesson becomes noisier than it needs to be.

基础环境不稳，会在后面的每一步里不断制造摩擦。如果工具链有问题、编辑器配置不顺，或者你不理解 `cargo` 到底在做什么，那么后面的每一章都会比本来更难学。

This chapter is about building a reliable foundation: knowing what tools exist, how they relate to one another, and what a minimal Rust project looks like on disk.

本章的目标，是建立一个稳定起点：知道有哪些工具，它们彼此什么关系，以及一个最小 Rust 项目在磁盘上长什么样。

## The Core Tools | 核心工具

### `rustup`

`rustup` is the toolchain manager. It installs Rust, updates Rust, and lets you switch channels or toolchains when necessary. In practice, it is the entry point for managing your Rust environment.

`rustup` 是工具链管理器。它负责安装 Rust、更新 Rust，并在需要时切换不同 channel 或工具链。实际使用中，它是管理 Rust 环境的入口。

### `rustc`

`rustc` is the compiler itself. It turns Rust source code into binaries or libraries. Although it is the heart of compilation, beginners rarely need to use it directly.

`rustc` 就是编译器本体。它把 Rust 源代码编译成可执行文件或库。虽然它是编译过程的核心，但初学者通常不需要直接频繁调用它。

### `cargo`

`cargo` is the project system, build runner, dependency manager, test runner, and much more. If `rustc` is the engine, `cargo` is the driving interface you use every day.

`cargo` 是项目系统、构建入口、依赖管理器、测试执行器，以及更多工具的统一入口。可以把它理解为：`rustc` 是发动机，而 `cargo` 是你每天真正握在手里的方向盘。

## A Healthy First Check | 第一次健康检查

Run these commands:

```bash
rustup --version
rustc --version
cargo --version
```

执行下面这些命令：

```bash
rustup --version
rustc --version
cargo --version
```

If they all return versions normally, your basic toolchain is available. That does not guarantee the entire editor workflow is perfect, but it confirms that the command-line foundation exists.

如果它们都能正常输出版本号，说明基础工具链已经可用。这并不代表编辑器工作流已经完全无误，但至少命令行层面的基础已经成立。

## Creating a Project | 创建一个项目

The canonical first step is:

```bash
cargo new hello_rust
cd hello_rust
cargo run
```

标准的第一步通常是：

```bash
cargo new hello_rust
cd hello_rust
cargo run
```

`cargo new` creates a project skeleton with a manifest file and source directory. `cargo run` then compiles and executes the default program.

`cargo new` 会创建一个带有清单文件和源码目录的项目骨架；而 `cargo run` 会编译并运行默认程序。

## Understanding the Layout | 理解项目结构

A minimal binary project usually looks like this:

```text
hello_rust/
├─ Cargo.toml
└─ src/
   └─ main.rs
```

一个最小的二进制项目通常长这样：

```text
hello_rust/
├─ Cargo.toml
└─ src/
   └─ main.rs
```

`Cargo.toml` defines package metadata, Rust edition, and dependencies. `src/main.rs` is the executable entry point. If you later build a reusable library, `src/lib.rs` becomes important as well.

`Cargo.toml` 定义包信息、Rust edition 和依赖。`src/main.rs` 是可执行程序的入口。如果你以后做可复用库，那么 `src/lib.rs` 也会变得很重要。

## The Most Important Cargo Commands | 最重要的 Cargo 命令

### `cargo check`

This is one of the most useful commands in daily Rust development. It type-checks and validates your code without producing the final optimized binary. It is fast and ideal for tight feedback loops.

这是日常 Rust 开发中最有价值的命令之一。它会做类型检查和编译验证，但不生成最终优化后的可执行产物。它速度快，非常适合高频反馈循环。

### `cargo build`

This performs a normal build and creates artifacts. Use it when you actually need the compiled output.

这个命令会执行标准构建并生成产物。当你真正需要编译结果时使用它。

### `cargo run`

This builds and then runs your program. It is convenient when you are iterating on executable behavior.

它会先构建再运行程序，适合你在反复调整程序行为时使用。

### `cargo test`

This compiles and runs tests. Later, it becomes part of your normal development rhythm.

它会编译并执行测试。再往后学时，它会成为你日常开发节奏的一部分。

## Your First Program Is Small but Important | 第一个程序很小，但很重要

The generated default usually looks like this:

```rust
fn main() {
    println!("Hello, world!");
}
```

自动生成的默认程序通常长这样：

```rust
fn main() {
    println!("Hello, world!");
}
```

There are already several ideas here:

- `main` is the entry point
- `println!` is a macro, not an ordinary function
- braces define a block
- semicolons matter

这里其实已经包含了几个关键点：

- `main` 是程序入口
- `println!` 是宏，不是普通函数
- 花括号定义代码块
- 分号在 Rust 里很重要

## Editor and Workflow Advice | 编辑器与工作流建议

Install a Rust-aware editor setup early. Good editor feedback dramatically reduces frustration. Syntax highlighting is nice, but inline diagnostics, go-to-definition, and type hints matter much more for Rust.

尽早配好支持 Rust 的编辑器环境。好的编辑器反馈能显著减少挫败感。语法高亮当然有用，但对 Rust 来说，更关键的是行内报错、跳转定义和类型提示。

You do not need a perfect setup on day one, but you do want a setup that lets you run commands quickly and inspect errors comfortably.

第一天不需要追求完美环境，但至少要保证：你能快速执行命令，也能比较舒服地查看错误信息。

## Common Problems in This Stage | 这一阶段常见问题

- the terminal cannot find `cargo`
- you run commands outside a Cargo project directory
- the editor shows stale errors because the project did not finish loading
- you do not yet know whether to use `check`, `build`, or `run`

这一阶段常见问题包括：

- 终端找不到 `cargo`
- 你在 Cargo 项目目录之外执行命令
- 编辑器还没加载完成，显示了过时错误
- 你还不清楚什么时候该用 `check`、`build` 或 `run`

## A Good Completion Standard | 一个好的过关标准

You should be able to do the following without looking up every step:

1. create a new Rust project
2. explain the purpose of `Cargo.toml`
3. run the project from the terminal
4. describe the difference between `cargo check`, `cargo build`, and `cargo run`

你最好已经能在不频繁查资料的前提下完成下面这些事：

1. 创建一个新的 Rust 项目
2. 解释 `Cargo.toml` 的作用
3. 在终端中运行这个项目
4. 说清楚 `cargo check`、`cargo build` 和 `cargo run` 的区别

Once that feels routine, your environment is no longer a blocker. It becomes an asset.

当这些动作开始变得自然，你的环境就不再是阻碍，而是生产力的一部分。

## Key Terms | 术语对照

- toolchain: a coordinated set of compiler-related tools
- compiler: a program that translates source code into executable artifacts
- package manifest: the metadata file that describes a project
- binary crate: a crate that produces an executable
- library crate: a crate intended to be reused by other code

术语对照：

- toolchain：围绕编译工作的整套工具链
- compiler：把源代码翻译成可执行产物的程序
- package manifest：描述项目元信息的清单文件
- binary crate：会产出可执行文件的 crate
- library crate：供其他代码复用的库 crate

## Worked Example | 示例讲解

Consider this first edit:

```rust
fn main() {
    let language = "Rust";
    println!("Hello from {language}!");
}
```

看下面这个最小改动后的示例：

```rust
fn main() {
    let language = "Rust";
    println!("Hello from {language}!");
}
```

Even this tiny file already shows several Rust ideas: variable binding with `let`, string formatting in `println!`, and a main entry function that defines program startup behavior.

即使这么短的代码，也已经体现了几个 Rust 关键点：用 `let` 做变量绑定、在 `println!` 中进行格式化输出，以及通过 `main` 入口函数定义程序启动行为。

## Common Compiler and Tooling Errors | 常见编译器与工具报错

### `could not find Cargo.toml`

This usually means you ran a Cargo command outside the project root.

这通常表示你在项目根目录之外执行了 Cargo 命令。

### `cargo: command not found`

Your shell cannot locate the Rust toolchain binaries. This is usually an installation or PATH problem.

这表示 shell 找不到 Rust 工具链可执行文件，通常是安装或 PATH 配置问题。

### `main function not found`

If you are building a binary crate, Rust expects a `main` function. If you intended to create a library, the file layout may be wrong.

如果你在构建二进制 crate，Rust 会期待存在 `main` 函数。如果你本来想做库，那就可能是文件布局不对。
