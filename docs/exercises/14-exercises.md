# 14 Exercises: Async | 14 练习：异步

## Learning Goal | 练习目标

These tasks help you understand async as a coordination model rather than a buzzword.

这些练习帮助你把 async 理解成一种协作模型，而不是一个流行词。

## Core Tasks | 核心任务

1. Explain what an `async fn` fundamentally returns.
2. Explain why a future needs an executor.
3. Describe the role of `tokio` in Rust async development.

1. 解释 `async fn` 本质上返回什么。
2. 解释为什么 future 需要 executor。
3. 说明 `tokio` 在 Rust 异步开发中的角色。

## Stretch Task | 挑战题

Compare synchronous blocking and asynchronous concurrency in terms of suitable use cases.

比较同步阻塞和异步并发分别适合哪些场景。

## Hints | 提示

- async is about waiting without blocking a whole thread
- futures are values, not invisible background magic
- runtime support matters

提示：

- async 讨论的是“等待时不阻塞整个线程”
- future 是值，不是后台魔法
- 运行时支持很重要
