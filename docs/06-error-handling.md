# 06 Error Handling | 06 错误处理

## Failure Is Part of the Design | 失败路径本来就是设计的一部分

Rust treats failure as something that should be represented explicitly in code. Instead of quietly accepting missing values or relying on unchecked assumptions, Rust pushes you to model uncertainty and failure in the type system.

Rust 把“失败”当成必须在代码中显式表达的东西。它不鼓励你悄悄接受缺失值，也不鼓励依赖未检查的假设，而是推动你把不确定性和失败路径放进类型系统里。

## `Option<T>` and `Result<T, E>` | `Option<T>` 与 `Result<T, E>`

`Option<T>` represents the possibility that a value may be absent. `Result<T, E>` represents an operation that may succeed or fail.

`Option<T>` 表示“这个值可能不存在”。`Result<T, E>` 表示“这次操作可能成功，也可能失败”。

These are not annoyances added by the language. They are tools for making invisible uncertainty visible.

它们不是语言强行增加的负担，而是把原本隐藏的不确定性显式暴露出来的工具。

## Why This Style Is Powerful | 为什么这种风格强大

When failure is encoded in the type system, the caller must confront it. That creates APIs that are harder to misuse and easier to reason about.

当失败被编码进类型系统之后，调用方就不得不正视它。这会让 API 更不容易被误用，也更容易推理行为边界。

Rust’s error model improves:

- clarity of control flow
- explicitness of edge cases
- maintainability under refactoring

Rust 这种错误模型提升了：

- 控制流清晰度
- 边界情况的显式性
- 重构时的可维护性

## `match`, `if let`, and `?` | `match`、`if let` 与 `?`

`match` gives the fullest and clearest handling. `if let` is a shorter form when only one branch matters. `?` propagates errors upward cleanly when the current function is not the right place to resolve them.

`match` 提供最完整、最清晰的处理方式。`if let` 是当你只关心一个分支时的简写形式。`?` 则在当前函数不适合解决问题时，把错误整洁地向上传播。

The key idea behind `?` is architectural, not syntactic: lower-level code reports failure, higher-level code decides what to do about it.

`?` 背后的核心思想其实是架构层面的，而不只是语法：底层代码负责报告失败，上层代码负责决定如何处理。

## Panic Versus Recoverable Errors | `panic!` 与可恢复错误

`panic!` exists, but it should not be your default strategy. Most domain-level failures are better modeled with `Result`.

`panic!` 确实存在，但它不应该成为默认策略。多数业务层面的失败都更适合用 `Result` 表达。

Reserve panics for broken invariants, impossible states, or small teaching examples where the learning focus is elsewhere.

把 panic 留给这些场景更合适：内部不变量被破坏、不可能状态出现，或者教学示例里为了聚焦其他主题而临时简化。

## Common Mistakes | 常见错误

- using `unwrap()` everywhere
- converting rich failures into vague booleans
- printing errors without handling or propagating them
- using `?` without understanding the return-type requirements

常见错误包括：

- 到处使用 `unwrap()`
- 把本来丰富的失败信息压扁成模糊的布尔值
- 只打印错误，却不处理也不传播
- 还没理解返回类型要求，就机械使用 `?`

## What You Should Be Able to Do | 学到这里你应该能做到什么

You should be able to distinguish absence from failure, choose between `Option` and `Result`, and explain why explicit failure handling leads to more reliable programs.

你应该已经能区分“值不存在”和“操作失败”，能在 `Option` 与 `Result` 之间做选择，并能解释为什么显式处理失败会让程序更可靠。

## Key Terms | 术语对照

- absence: a value is missing but this may be normal
- failure: an operation could not complete successfully
- propagation: passing an error to the caller
- recoverable error: an error the program may handle gracefully
- panic: an unrecoverable failure path

术语对照：

- absence：值缺失，但可能属于正常情况
- failure：某个操作没能成功完成
- propagation：把错误传递给调用方
- recoverable error：可以被程序优雅处理的错误
- panic：不可恢复的失败路径

## Worked Examples | 示例讲解

### Example 1: Parsing with `Result` | 示例 1：用 `Result` 做解析

```rust
fn parse_age(input: &str) -> Result<u32, std::num::ParseIntError> {
    input.parse::<u32>()
}

assert_eq!(parse_age("20"), Ok(20));
assert!(parse_age("-1").is_err());
```

The function advertises its uncertainty directly in the return type.

这个函数在返回类型里直接暴露了“不一定成功”的事实。

### Example 2: Using `?` to Propagate | 示例 2：用 `?` 传播错误

```rust
fn parse_and_double(input: &str) -> Result<u64, std::num::ParseIntError> {
    let n = input.parse::<u32>()?;
    Ok(u64::from(n) * 2)
}

assert_eq!(parse_and_double("4294967295"), Ok(8_589_934_590));
assert!(parse_and_double("4294967296").is_err());
assert!(parse_and_double("abc").is_err());
```

`?` passes a parsing error back to the caller. Doubling the largest `u32` needs 33 bits, so the conversion to `u64` happens before multiplication.

`?` 将解析错误传给调用者。最大的 `u32` 翻倍后需要 33 位，所以要在乘法之前转为 `u64`。

Try passing your own inputs to [the example](../examples/04_error_handling.rs). With no arguments it uses `18`, `7` and `abc`.

在仓库根目录运行[示例程序](../examples/04_error_handling.rs)，把自己的输入放在 `--` 后面。省略参数时，程序会演示 `18`、`7` 和 `abc` 三种情况。

```sh
cargo run --example 04_error_handling -- bad-42 9 -24
```

Trace [`half_of_even`](../src/intermediate.rs) for each input. The `?` returns early for `bad-42`. The integer `9` reaches the parity check and fails it. The caller handles each error with `match`, so it still prints `-24 -> -12`.

逐个跟踪输入在 [`half_of_even`](../src/intermediate.rs) 中的执行路径。`bad-42` 解析失败，`?` 让函数提前返回。`9` 可以解析，但无法通过偶数检查。调用者用 `match` 分别处理两次错误，所以最终仍能看到 `-24 -> -12`。

### Example 3 · A factorial that fits · 能放进整数的阶乘

Try the two functions in [fundamentals.rs](../src/fundamentals.rs). Both return the exact value of 12! in a `u32`. The next multiplication exceeds the limit of 4,294,967,295.

试试 [fundamentals.rs](../src/fundamentals.rs) 里的两个函数。12 的阶乘可以用 `u32` 精确表示，再乘以 13 就会超过上限 4,294,967,295。

```rust
use rust_learning_project::fundamentals::{checked_factorial, factorial};

assert_eq!(factorial(12), 479_001_600);
assert_eq!(checked_factorial(12), Some(479_001_600));
assert_eq!(checked_factorial(13), None);
```

For input from a user, match on `checked_factorial(n)`. Its loop uses `checked_mul` and `?` to return `None` at the first overflow. The simpler `factorial(n)` expects the caller to ensure `n <= 12` and panics if that condition fails.

处理用户输入时，可以用 `match` 分别处理 `checked_factorial(n)` 的两种结果。循环里的 `checked_mul` 配合 `?` 会在第一次溢出时返回 `None`。调用 `factorial(n)` 前要确保 `n <= 12`，否则程序会触发 panic。

### Example 4 · Writing to a pipe · 向管道写入

Run `cargo run --quiet -- list | head -n 3` in a POSIX shell. The reader may close the pipe after three lines. The [navigator](../src/main.rs) treats `BrokenPipe` as a normal stop. A full output device still produces a failure. An unknown chapter returns exit code 2.

在 POSIX 终端运行 `cargo run --quiet -- list | head -n 3`。读取程序可能在读完三行后关闭管道。[导航程序](../src/main.rs)遇到 `BrokenPipe` 时正常结束，输出设备已满时则报告写入失败。输入不存在的章节编号会返回退出码 2。

Try passing a fixed-size byte slice to the [chapter writer](../src/lessons.rs). With no space left, `writeln!` returns an error that `?` passes to the caller.

试着给[章节输出函数](../src/lessons.rs)传入固定大小的字节切片。切片没有剩余空间时，`writeln!` 返回错误，`?` 将这个错误传给调用者。

```rust
use rust_learning_project::lessons::write_lesson;
use std::io::ErrorKind;

let mut full = [0_u8; 0];
let error = write_lesson("03", &mut full[..]).unwrap_err();
assert_eq!(error.kind(), ErrorKind::WriteZero);

let mut page = Vec::new();
let error = write_lesson("19", &mut page).unwrap_err();
assert_eq!(error.kind(), ErrorKind::InvalidInput);
assert!(page.is_empty());
```

## Common Compiler Errors | 常见编译器报错

### `the ? operator can only be used in a function that returns Result or Option`

Your current function does not return a compatible type for propagation.

当前函数的返回类型不支持 `?` 这种传播方式。

### `mismatched types` between `Option` and `Result`

You are often mixing “missing value” and “failed operation” as if they were the same concept.

这通常表示你把“值不存在”和“操作失败”当成了同一概念来处理。

### `called Result::unwrap() on an Err value` at runtime

This is not a compile-time error, but it is one of the most common learning-stage crashes. It usually means you postponed error handling rather than designing it.

这不是编译期报错，但却是学习阶段最常见的崩溃之一。它往往意味着你只是把错误处理往后拖，而没有真正设计它。
