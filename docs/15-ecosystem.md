# 15 Engineering Practice and Ecosystem | 15 工程化与生态

## Rust the Language and Rust the Ecosystem | Rust 语言本体与 Rust 生态

Knowing the language is necessary, but real projects also depend on ecosystem choices. The good news is that Rust’s ecosystem tends to value strong typing, explicit APIs, and quality documentation.

学会语言本身是必要的，但真实项目同样依赖生态选择。好消息是，Rust 生态整体上比较重视强类型、显式 API 和高质量文档。

## Learn Crates by Need, Not by Popularity | 按需求学 crate，而不是按热度学

You do not need to learn every well-known crate. You need to learn how to identify a project need and evaluate which crate solves it cleanly.

你不需要掌握每一个知名 crate。你真正需要学会的是：先识别项目需求，再判断哪个 crate 能干净地解决问题。

## Typical Areas | 常见方向

- CLI tools
- serialization
- async runtimes
- web frameworks
- database access
- logging and observability

常见生态方向包括：

- 命令行工具
- 序列化
- 异步运行时
- Web 框架
- 数据库访问
- 日志与可观测性

## How to Evaluate a Crate | 如何评估一个 crate

Useful questions include:

- is the documentation clear?
- does the crate expose a stable and understandable API?
- is the maintenance story healthy?
- does it solve my problem directly or introduce too much complexity?

评估一个 crate 时，可以重点问：

- 文档是否清晰？
- API 是否稳定且容易理解？
- 维护状态是否健康？
- 它是在直接解决我的问题，还是引入了过多复杂度？

## Common Stacks | 常见组合

For CLI work, a common stack might include `clap`, `serde`, and an error helper such as `anyhow`.

做 CLI 项目时，常见组合可能包括 `clap`、`serde`，以及像 `anyhow` 这样的错误处理辅助库。

For web work, a common stack might include `tokio`, `axum`, `serde`, `sqlx`, and `tracing`.

做 Web 项目时，常见组合可能包括 `tokio`、`axum`、`serde`、`sqlx` 和 `tracing`。

The point is not that these are always correct. The point is that ecosystems tend to form practical clusters.

重点并不是这些组合永远正确，而是：生态中的工具往往会形成一些实用的“常见搭配”。

## Key Terms | 术语对照

- ecosystem: the broader set of libraries and tools around a language
- crate: a published Rust package unit or local dependency unit
- dependency: an external package your project relies on
- observability: tooling that helps you inspect runtime behavior
- serialization: converting structured data into stored or transmitted formats

术语对照：

- ecosystem：围绕一门语言形成的库与工具集合
- crate：发布出来的 Rust 包单元，或本地依赖单元
- dependency：项目依赖的外部包
- observability：帮助你观察运行时行为的工具能力
- serialization：把结构化数据转换成可存储或可传输格式

## Common Mistakes | 常见错误

- pulling in too many dependencies too early
- choosing tools by hype rather than fit
- skipping documentation and examples

常见错误包括：

- 过早引入过多依赖
- 按热度而不是按适配度选工具
- 跳过文档与最小示例，直接上手复杂用法

## What Good Progress Looks Like | 什么算进步

You should be able to look at a project requirement and roughly say, “this sounds like a job for a CLI parser,” or “this probably needs serialization,” and then read the relevant crate docs with purpose.

你应该已经能看到某个项目需求后，大致判断“这像是命令行解析的问题”或者“这里应该需要序列化”，并带着明确目的去阅读对应 crate 的文档。
