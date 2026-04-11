# 18 Common Compiler Errors and How to Read Them | 18 常见编译器报错与阅读方法

## Why This Chapter Matters | 为什么这章重要

Rust learners often think the compiler is an enemy because it reports many errors. In reality, the compiler is one of the main teaching tools in the language. Learning Rust means learning how to read compiler messages as structured feedback.

很多 Rust 学习者会因为报错很多，而误以为编译器像“敌人”。实际上，编译器恰恰是 Rust 最重要的教学工具之一。学习 Rust，也就意味着学习如何把编译器消息看成结构化反馈。

## How to Read an Error Productively | 如何高效阅读报错

Start by finding:

1. what operation Rust rejected
2. which types or borrows were involved
3. what rule was violated
4. where the first relevant location is

高效读报错时，先找这四件事：

1. Rust 拒绝了哪个操作
2. 涉及了哪些类型或借用
3. 违反了哪条规则
4. 第一处真正相关的位置在哪里

## Common Ownership Errors | 常见所有权错误

### `borrow of moved value`

Meaning: the value was already transferred elsewhere, but you tried to use it again.

含义：这个值的所有权已经转移走了，但你又继续使用了它。

Typical fixes:

- borrow instead of moving
- clone explicitly if duplication is truly intended
- redesign the function boundary

典型修复方式：

- 改成借用而不是 move
- 如果确实需要复制，就显式 `clone()`
- 重新设计函数边界

### `cannot borrow as mutable because it is also borrowed as immutable`

Meaning: Rust detected overlapping access patterns that could be unsafe.

含义：Rust 发现了可能不安全的重叠访问模式。

Typical fixes:

- shorten the lifetime of the immutable borrow
- reorganize code so the mutable borrow happens later
- avoid keeping references alive longer than necessary

典型修复方式：

- 缩短不可变借用的存活范围
- 重组代码，让可变借用更晚发生
- 不要让引用活得比必要时间更久

## Common Type Errors | 常见类型错误

### `mismatched types`

Meaning: the value you supplied does not match what the context expects.

含义：你提供的值，与上下文要求的类型不一致。

This often comes from:

- returning the wrong branch type
- mixing `Option` and `Result`
- forgetting a reference or dereference

常见来源包括：

- 某个分支返回了错误类型
- 把 `Option` 和 `Result` 混用
- 忘了加引用或解引用

## Common Lifetime Errors | 常见生命周期错误

### `borrowed value does not live long enough`

Meaning: the referenced data may disappear before the borrow is done.

含义：被引用的数据可能会在借用结束前先消失。

This often indicates a scope problem, not just a syntax problem.

这通常说明是作用域设计出了问题，而不只是语法没写对。

## Common Async Errors | 常见异步错误

### `await is only allowed inside async functions and blocks`

Meaning: you used async syntax in a synchronous context.

含义：你在同步上下文中使用了异步语法。

### future is not `Send`

Meaning: the task may need to move across threads, but some captured value prevents that.

含义：这个任务可能需要在线程间移动，但某个被捕获的值阻止了这一点。

## A Better Emotional Model | 更好的心理模型

A long Rust error does not mean you are failing badly. It usually means the compiler is explaining several linked facts at once. Your job is to separate them.

一条很长的 Rust 报错，并不意味着你“错得离谱”。多数情况下，它只是一次性解释了几件相关联的事实。你的任务是把它们拆开。

The best learners do not avoid compiler messages. They learn to negotiate with them.

学得最好的人并不会回避编译器消息，他们会学会和这些消息“协作”。
