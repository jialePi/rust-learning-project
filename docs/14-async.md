# 14 Async | 14 异步

## Async Solves Waiting, Not Everything | 异步解决的是“等待”，不是一切问题

Async is primarily about structuring programs so they can make progress while waiting for external events such as network or I/O completion. It is not automatically the fastest answer to every problem.

异步主要解决的是：当程序在等待网络、I/O 等外部事件时，如何仍然保持整体推进。它并不是每一种问题的“自动最优解”。

## The Three Core Ideas | 三个核心概念

- `async fn` produces a future
- a future must be driven by an executor
- `await` suspends until progress is available

三条最核心的认识是：

- `async fn` 会产生一个 future
- future 需要由 executor 驱动
- `await` 表示挂起等待，直到有可推进的结果

## Async Is Not the Same as Threads | 异步不等于线程

Threads are usually OS-scheduled execution units. Futures are lightweight state machines that an async runtime can poll efficiently.

线程通常是由操作系统调度的执行单元；future 更像是一种轻量状态机，由异步运行时高效轮询推进。

If you confuse async with “just more threads,” later design choices will become muddled.

如果把 async 误解成“只是另一种线程”，后面的设计判断就会越来越混乱。

## When Async Is Worth It | 什么时候值得用异步

Async shines in:

- network servers
- API clients
- many concurrent I/O tasks
- systems that spend a lot of time waiting

异步最擅长的场景包括：

- 网络服务
- API 客户端
- 大量并发 I/O 任务
- 大量时间花在等待上的系统

## Common Mistakes | 常见错误

- learning async before ownership and error handling are stable
- mixing blocking operations into async code
- assuming async automatically improves CPU-bound work

常见错误包括：

- 在所有权和错误处理还不稳时过早学 async
- 在 async 代码里混入阻塞操作
- 误以为 async 会自动提升 CPU 密集型任务性能

## What You Should Understand | 这一章至少要懂什么

You should understand that async is a coordination model for non-blocking progress, not a magical performance switch.

你至少应该明白：异步是一种“非阻塞推进”的协作模型，而不是性能魔法开关。

## Key Terms | 术语对照

- future: a computation that may complete later
- executor: a runtime component that drives futures forward
- polling: checking whether a future can make progress
- non-blocking: not monopolizing a thread while waiting

术语对照：

- future：未来可能完成的一段计算
- executor：负责推进 future 的运行时组件
- polling：检查 future 当前是否能够继续推进
- non-blocking：等待时不独占整个线程

## Worked Example | 示例讲解

```rust
async fn greet() -> String {
    String::from("hello")
}
```

```rust
async fn greet() -> String {
    String::from("hello")
}
```

Even this tiny function does not immediately produce a `String`; it produces a future that can later yield a `String`.

即使这么小的函数，也不会立刻产出 `String`；它产出的是一个 future，而这个 future 在之后某个时刻才会给出 `String`。

## Common Compiler Errors | 常见编译器报错

### `await is only allowed inside async functions and blocks`

You tried to use `.await` outside an async context.

你在异步上下文之外使用了 `.await`。

### future is not `Send`

In multi-threaded runtimes, some tasks must be safely movable across threads. Captured values may be preventing that.

在多线程运行时中，有些任务必须能安全地在线程之间移动，而被捕获的值可能阻止了这一点。

## Observe a single poll · 观察一次轮询

Run `cargo run --example 08_async_intro`. The [example](../examples/08_async_intro.rs) polls each future once. The greeting returns `Ready` immediately. The second future returns `Pending` and is dropped. The demonstration uses `Waker::noop()`, so it cannot schedule another poll. A real executor keeps pending work alive and arranges to poll again when woken.

运行 `cargo run --example 08_async_intro`。[示例](../examples/08_async_intro.rs) 对每个 future 只轮询一次。问候函数立即返回 `Ready`，第二个 future 返回 `Pending` 后被丢弃。演示用的 `Waker::noop()` 不会重新调度任务。实际执行器会保留未就绪的任务，收到唤醒后再轮询。
