# 14 Async | 14 异步

## Async Solves Waiting, Not Everything | 异步解决的是“等待”，不是一切问题

Async is primarily about structuring programs so they can make progress while waiting for external events such as network or I/O completion. It is not automatically the fastest answer to every problem.

异步主要解决的是：当程序在等待网络、I/O 等外部事件时，如何仍然保持整体推进。它并不是每一种问题的“自动最优解”。

## The Three Core Ideas | 三个核心概念

- `async fn` produces a future
- a future must be driven by an executor
- `.await` continues immediately if the inner future returns `Ready`. It suspends the enclosing future when the inner future returns `Pending`.

三条最核心的认识是：

- `async fn` 会产生一个 future
- future 需要由 executor 驱动
- `.await` 会轮询内部 future。返回 `Ready` 就立即继续，返回 `Pending` 才会挂起外层 future。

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
use std::future::{Future, ready};
use std::pin::pin;
use std::task::{Context, Poll, Waker};

async fn greet() -> String {
    let message = ready("hello").await;
    String::from(message)
}

let mut greeting = pin!(greet());
let mut cx = Context::from_waker(Waker::noop());
assert_eq!(greeting.as_mut().poll(&mut cx), Poll::Ready(String::from("hello")));
```

Calling `greet()` creates a future. On the first poll, `ready("hello")` already has a value, so the same poll also returns the final `String`.

调用 `greet()` 时只创建 future。第一次轮询时，`ready("hello")` 已经有值，整个函数在这次轮询中就能返回最终的 `String`。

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

## Follow a wake · 跟踪一次唤醒

Which two futures will return `Pending` on their first poll? Predict which one will ask to be polled again, then run the experiment.

哪两个 future 在第一次轮询时会返回 `Pending`？先猜哪一个会请求再次轮询，再运行实验。

```sh
cargo run --example 08_async_intro -- --wake
```

| Future | First poll · 首次轮询 | Wake requested · 请求唤醒 | Second poll · 再次轮询 |
|---|---|---|---|
| `greet` | `Ready` | `false` | `None` |
| `greet_after_yield` | `Pending` | `true` | `Some(Ready(...))` |
| `pending` | `Pending` | `false` | `None` |

The middle future sets `yielded` and calls `wake_by_ref()` before returning `Pending`. The waker records a flag. The observer checks it and polls the **same pinned future** again. Its saved `yielded` flag lets it continue to `greet().await`. Recreating the future would start it over.

中间的 future 设置 `yielded`，调用 `wake_by_ref()` 后返回 `Pending`。唤醒器记下请求，观察程序检查标记，再次轮询**同一个已固定的 future**。它保留了 `yielded` 的值，所以可以继续执行 `greet().await`。如果重新创建 future，执行会从头开始。

Here `None` means the observer skipped the second poll. It checks only for a wake during the first poll and stops after at most two polls. A real executor also handles later notifications. A wake can lead to another `Pending`.

`None` 表示没有执行第二次轮询。示例只检查首次轮询期间的唤醒请求，最多轮询两次。真正的执行器还要处理稍后才到达的通知。即使收到唤醒，下一次轮询也可能再次返回 `Pending`。
