# 07 Exercises: Generics and Traits | 07 练习：泛型与 Trait

## Learning Goal | 练习目标

These tasks help you move from concrete code to reusable abstractions.

这些练习帮助你从具体代码走向可复用抽象。

## Core Tasks | 核心任务

1. Write a generic function that returns the largest item in a slice.
2. Define a `Speak` trait and implement it for two structs.
3. Use a trait bound to restrict a function parameter.

1. 写一个泛型函数，返回切片中的最大值。
2. 定义一个 `Speak` trait，并为两个结构体实现它。
3. 用 trait bound 限制函数参数。

## Stretch Task | 挑战题

Rewrite a function signature using a `where` clause.

使用 `where` 子句改写一个函数签名。

## Hints | 提示

- ask what ability the generic code actually needs
- trait bounds should communicate capability, not just syntax
- do not over-generalize before reuse is real

提示：

- 先问泛型代码真正需要什么能力
- trait bound 表达的是能力要求，不只是语法装饰
- 在复用需求真实出现之前，不要过度抽象
