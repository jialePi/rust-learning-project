# 06 Exercises: Error Handling | 06 练习：错误处理

## Learning Goal | 练习目标

These tasks help you distinguish missing values, recoverable failures, and error propagation.

这些练习帮助你区分：值缺失、可恢复失败，以及错误传播。

## Core Tasks | 核心任务

1. Write a function that parses a string into an integer and returns `Result`.
2. Write a function that takes the first element from `Vec<i32>` and returns `Option<&i32>`.
3. Rewrite a nested error-handling flow using `?`.

1. 写一个函数，把字符串解析成整数，失败时返回 `Result`。
2. 写一个函数，从 `Vec<i32>` 取第一个元素，返回 `Option<&i32>`。
3. 使用 `?` 重写一个嵌套错误处理流程。

## Stretch Task | 挑战题

Compare `unwrap`, `expect`, and `?` in learning-stage code versus production-style code.

比较 `unwrap`、`expect` 和 `?` 在学习阶段代码与生产风格代码中的使用差别。

## Hints | 提示

- `Option` is about absence
- `Result` is about failure
- `?` is for forwarding responsibility upward

提示：

- `Option` 处理的是“缺失”
- `Result` 处理的是“失败”
- `?` 处理的是“把责任往上交”
