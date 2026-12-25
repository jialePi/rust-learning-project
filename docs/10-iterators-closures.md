# 10 Iterators and Closures | 10 迭代器与闭包

## A More Composable Style of Rust | 一种更可组合的 Rust 写法

Iterators and closures let you describe data transformation as a pipeline. Instead of managing indexes and temporary state manually, you can express what happens to a stream of values.

迭代器和闭包能让你把数据处理写成“管线”。你不必总是手动维护下标和中间状态，而是可以更直接地表达“一串值经历了什么变化”。

## Why Iterators Matter | 为什么迭代器重要

Iterators often improve:

- clarity of transformation
- composability of logic
- separation between traversal and business rules

迭代器通常能提升：

- 转换逻辑的清晰度
- 代码的可组合性
- 遍历过程与业务规则之间的分离度

## Laziness Is a Core Idea | 惰性求值是核心概念

Most iterator chains are lazy. They describe work before actually executing it. Real execution happens when a consumer such as `collect`, `sum`, or `for_each` is invoked.

大多数迭代器链都是惰性的。它们先描述工作，而不是立刻执行。真正的执行通常发生在 `collect`、`sum`、`for_each` 等消费阶段。

If you do not understand laziness, iterator code can feel magical or confusing.

如果不理解惰性求值，迭代器代码就会显得像魔法，甚至让人困惑。

## Closures Capture Context | 闭包会捕获上下文

Closures are anonymous functions that can capture values from their surrounding environment.

闭包是可以捕获外部环境值的匿名函数。

That is why they work so naturally with iterators: they let you express small pieces of contextual logic without introducing a full named function every time.

这也是为什么它们和迭代器天然契合：你可以不必每次都定义一个完整命名函数，就把上下文相关的局部逻辑表达出来。

## Common Mistakes | 常见错误

- using iterator chains without understanding when ownership moves
- forgetting that a lazy iterator does nothing until consumed
- forcing functional style even when a loop would be clearer

常见错误包括：

- 在没理解所有权转移时就盲目链式调用
- 忘记惰性迭代器在被消费前其实什么都不会做
- 为了“显得高级”而强行使用函数式风格，反而让代码更难读

## What You Should Be Able to Do | 学到这里你应该能做什么

You should be able to rewrite basic loops using common iterator tools, explain what a closure captures, and choose between explicit loops and iterator pipelines based on readability.

你应该已经能用常见迭代器工具改写基础循环，解释闭包捕获了什么，并能根据可读性在显式循环和迭代器管线之间做选择。

## Key Terms | 术语对照

- iterator: a value that yields items one by one
- lazy evaluation: work is deferred until consumption
- closure: an anonymous function that can capture context
- consumer: an operation that actually drives iteration

术语对照：

- iterator：一个按顺序产出元素的值
- lazy evaluation：工作被延后到真正消费时才执行
- closure：可捕获上下文的匿名函数
- consumer：真正驱动迭代发生的消费操作

## Worked Example | 示例讲解

```rust
fn even_squares(nums: &[i32]) -> Vec<i64> {
    nums.iter()
        .filter(|n| **n % 2 == 0)
        .map(|&n| i64::from(n).pow(2))
        .collect()
}

assert_eq!(even_squares(&[-4, 1, 2, 2]), [16, 4, 4]);
assert_eq!(even_squares(&[i32::MIN]), [1_i64 << 62]);
```

Follow one number through the pipeline. The filter keeps even numbers, the closure widens each to `i64` before squaring to avoid overflow, and `collect` preserves the original order.

跟着一个数看它经过的步骤。`filter` 保留偶数，闭包先把它转为 `i64` 再求平方以避免溢出，最后 `collect` 按原顺序收集结果。

## Common Compiler Errors | 常见编译器报错

### `value borrowed here after move`

Some iterator adapters consume ownership, so the original collection may no longer be available afterward.

某些迭代器适配器会消费所有权，因此原集合之后可能就不能再用了。

### closure trait mismatch such as requiring `FnMut`

If a closure mutates captured state, it may need a more permissive closure trait than code originally expected.

如果闭包会修改被捕获的状态，那么它可能需要比原先预期更宽松的闭包 trait，例如 `FnMut`。
