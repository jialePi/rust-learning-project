# 10 Exercises: Iterators and Closures | 10 练习：迭代器与闭包

## Learning Goal | 练习目标

These tasks help you express data transformation more declaratively.

这些练习帮助你用更偏声明式的方式表达数据转换。

## Core Tasks | 核心任务

1. Use `map` to multiply numbers by 2.
2. Use `filter` to keep only even numbers.
3. Use `fold` to compute a total.

1. 用 `map` 把数字都乘以 2。
2. 用 `filter` 筛选偶数。
3. 用 `fold` 统计总和。

## Stretch Task | 挑战题

Rewrite a `for`-loop solution as an iterator chain and explain the tradeoff in readability.

把一个 `for` 循环版本改写成 iterator chain，并解释这样做在可读性上的取舍。

## Hints | 提示

- identify the source, transformations, and final consumer
- remember that iterators are usually lazy
- closures may capture context from outside

提示：

- 先识别数据源、转换步骤和最终消费点
- 记住迭代器通常是惰性的
- 闭包可能会捕获外部上下文
