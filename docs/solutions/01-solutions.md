# 01 Solution Notes: Environment and First Program | 01 参考答案：环境与第一个程序

## Key Answers | 关键答案

1. `rustup` manages toolchains, `rustc` compiles source code, and `cargo` manages building, running, testing, and dependencies.
2. `Cargo.toml` is the project manifest describing package metadata and dependencies.
3. `cargo run` builds and runs, `cargo build` only builds, and `cargo check` performs fast validation without producing the final executable.

1. `rustup` 管理工具链，`rustc` 负责编译源码，`cargo` 负责构建、运行、测试和依赖管理。
2. `Cargo.toml` 是项目清单，用来描述包信息和依赖。
3. `cargo run` 会构建并运行，`cargo build` 只构建，`cargo check` 做快速验证但不生成最终可执行文件。

## What Matters Most | 最重要的理解点

The core lesson is not memorizing command names. It is understanding that Rust development is organized around a toolchain and that `cargo` is the normal interface for everyday work.

最重要的不是背命令名字，而是理解：Rust 开发是围绕一整套工具链展开的，而 `cargo` 是日常工作的标准入口。
