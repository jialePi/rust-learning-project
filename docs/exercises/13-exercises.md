# 13 Exercises: Concurrency | 13 练习：并发

## Learning Goal | 练习目标

These tasks help you practice safe coordination across execution paths.

这些练习帮助你练习在多条执行路径之间做安全协作。

## Core Tasks | 核心任务

1. Spawn a thread that prints a message.
2. Send a message from a child thread to the main thread with a channel.
3. Build a shared counter using `Arc<Mutex<i32>>`.

1. 开一个线程打印一句话。
2. 用 channel 在子线程和主线程之间传消息。
3. 用 `Arc<Mutex<i32>>` 实现共享计数器。

## Stretch Task | 挑战题

Explain why Rust can catch many concurrency mistakes at compile time.

解释为什么 Rust 能在编译期提前发现很多并发错误。

## Hints | 提示

- separate message passing from shared state in your mind
- think about ownership when values enter a thread
- keep lock usage as small and local as possible

提示：

- 在脑中把“消息传递”和“共享状态”区分开
- 值进入线程时，继续追踪所有权
- 尽量让持锁范围更小、更局部
