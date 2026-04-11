# 04 Exercises: Structs, Enums, and `match` | 04 练习：结构体、枚举与 `match`

## Learning Goal | 练习目标

These tasks help you practice explicit data modeling.

这些练习帮助你练习显式数据建模。

## Core Tasks | 核心任务

1. Define a `Book` struct with title, author, and page count.
2. Define a `Command` enum with `Start`, `Stop`, and `Restart`.
3. Use `match` to handle the different command variants.

1. 定义一个 `Book` 结构体，包含标题、作者和页数。
2. 定义一个 `Command` 枚举，包含 `Start`、`Stop` 和 `Restart`。
3. 使用 `match` 处理不同命令分支。

## Stretch Task | 挑战题

Explain when an `enum` is better than several independent `struct`s or boolean flags.

解释什么时候应该使用 `enum`，而不是多个独立 `struct` 或布尔标志位。

## Hints | 提示

- use `struct` for “an entity with fields”
- use `enum` for “one value with several possibilities”
- let `match` reveal the state space explicitly

提示：

- `struct` 适合“一个带字段的实体”
- `enum` 适合“一个值的多种可能状态”
- 用 `match` 把状态空间显式展开
