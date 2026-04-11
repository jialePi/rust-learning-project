# 11 Testing and Tooling | 11 测试与工具链

## Rust Is a Workflow, Not Just a Language | Rust 不只是语言，也是工作流

Rust’s strength comes not only from the compiler, but from the surrounding tooling culture. `cargo test`, `cargo fmt`, `cargo clippy`, and `cargo doc` make quality practices part of the normal workflow.

Rust 的强大不只来自编译器本身，也来自围绕它形成的工具链文化。`cargo test`、`cargo fmt`、`cargo clippy` 和 `cargo doc` 把质量实践变成了日常工作流的一部分。

## Why Testing Matters Early | 为什么要尽早重视测试

Tests are not a final decorative layer. They help you define what the code is supposed to do, detect regressions, and make refactoring less risky.

测试不是最后才补上的装饰层。它们能帮助你定义代码应该做什么、发现回归问题，并让重构变得不那么危险。

## Tooling as Discipline | 工具链本身是一种纪律

Formatting and linting are not about pleasing a machine. They reduce noise, make review easier, and help a team converge on idiomatic code.

格式化和 lint 并不是为了讨好机器，而是在减少无意义噪音、降低评审成本，并帮助团队逐渐靠近更地道的 Rust 写法。

## Common Mistakes | 常见错误

- adding tests only after the project becomes unstable
- ignoring lints that are pointing at real design issues
- assuming documentation can wait until the very end

常见错误包括：

- 直到项目开始不稳定了才想起补测试
- 忽略那些其实在指出真实设计问题的 lint
- 以为文档可以一直拖到最后再写

## What Success Looks Like | 什么算学会这一章

You should be able to write simple unit tests, run the standard quality commands confidently, and see testing and documentation as part of engineering rather than optional extras.

你应该已经能写基础单元测试，熟练运行标准质量命令，并把测试和文档视为工程本体的一部分，而不是可有可无的附加项。

## Key Terms | 术语对照

- unit test: a focused test for a small piece of logic
- integration test: a test that checks collaboration across components
- lint: a static warning about suspicious or non-idiomatic code
- formatting: automated style normalization

术语对照：

- unit test：针对小块逻辑的聚焦测试
- integration test：检查多个组件协作的测试
- lint：针对可疑或不够地道代码的静态警告
- formatting：自动统一代码风格

## Common Tooling Feedback | 常见工具反馈

### failing test assertions

This usually means your behavior contract is wrong, your implementation is wrong, or the test itself is poorly specified. The goal is not only to make the red line disappear, but to clarify the contract.

这通常意味着三种情况之一：行为约定写错了、实现写错了，或者测试本身规格不清。目标不只是把红字消掉，而是澄清契约。

### `clippy` warnings

Some warnings are stylistic, but many point to deeper simplifications or correctness improvements. They are often worth understanding, not merely silencing.

有些 `clippy` 警告是风格层面的，但很多其实会指向更深的简化空间或正确性问题。它们通常值得理解，而不只是压掉。
