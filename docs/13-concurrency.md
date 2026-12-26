# 13 Concurrency | 13 并发

## Rust Makes Concurrency Safer by Construction | Rust 通过构造方式提升并发安全

Concurrency is hard because multiple execution paths interact with shared resources. Rust helps by rejecting many unsafe patterns at compile time instead of letting them become intermittent runtime bugs.

并发之所以难，是因为多条执行路径会同时接触共享资源。Rust 的优势在于：它会在编译期拒绝很多不安全模式，而不是让它们变成难以复现的运行时 bug。

## Two Main Coordination Styles | 两种主要协作方式

You will commonly see:

- message passing, where tasks communicate by sending values
- shared state, where tasks coordinate access to common data

并发中最常见的两种思路是：

- 消息传递：任务之间通过发送值来协作
- 共享状态：任务之间协调访问同一份数据

Rust supports both, but encourages you to be explicit about the tradeoffs.

Rust 两种都支持，但它会逼你更清楚地面对各自代价。

### When is a worker finished? | 怎样知道工作线程已经结束？

Run `cargo run --example 07_concurrency` twice. In the [example](../examples/07_concurrency.rs), each of three workers sends one message. Their order may change. The shared counter uses a separate group of ten workers, so its final value is always 10 on success.

运行两次 `cargo run --example 07_concurrency`。[示例](../examples/07_concurrency.rs) 中的三个工作线程各发送一条消息，顺序可能变化。共享计数器由另一组十个线程更新，成功时最终值总是 10。

1. `drop(sender)` releases the original sender. After the worker copies are dropped and the last message is read, the receiver stops waiting.
2. A worker that panics also drops its sender. `thread::scope` waits for all three workers and propagates a panic from an unjoined worker. This keeps a partial result from being printed as a successful run.

1. `drop(sender)` 释放原始发送端。等工作线程中的发送端副本都释放、最后一条消息也被读完，接收端就会停止等待。
2. 线程发生 panic 时也会释放发送端。`thread::scope` 会等待三个线程全部退出，并传播未手动 `join` 的线程发生的 panic。这样，程序就不会把残缺的结果当作一次成功的运行来显示。

Run `cargo test --example 07_concurrency` to check both message delivery and a simulated worker failure.

运行 `cargo test --example 07_concurrency`，检查消息是否收齐，以及程序能否察觉模拟的线程故障。

## Why Ownership Still Matters Here | 为什么这里仍然离不开所有权

Concurrency in Rust is not separate from ownership. It is ownership under pressure.

Rust 的并发不是脱离所有权体系的独立主题，它本质上是“在更高压力场景下继续处理所有权”。

If you know who owns data, who may mutate it, and how long each access lasts, concurrency design becomes much safer.

如果你知道谁拥有数据、谁能修改它、每次访问会持续多久，那么并发设计就会安全得多。

## Common Mistakes | 常见错误

- introducing shared mutable state too early
- holding locks longer than needed
- using threads where a simpler sequential model would suffice

常见错误包括：

- 过早引入共享可变状态
- 持锁时间过长
- 明明顺序执行就够了，却过度使用线程

## What Good Progress Looks Like | 什么算学得不错

You should be able to explain the difference between message passing and shared state, spawn basic threads, and understand why Rust rejects some patterns that other languages allow.

你应该已经能解释消息传递和共享状态的区别，能写基础线程示例，并理解为什么 Rust 会拒绝其他语言可能允许的某些并发写法。

## Key Terms | 术语对照

- thread: an execution path scheduled independently
- channel: a message-passing mechanism
- shared state: data accessed by multiple execution paths
- synchronization: coordination that protects consistency

术语对照：

- thread：独立调度的一条执行路径
- channel：消息传递机制
- shared state：被多条执行路径访问的数据
- synchronization：保护一致性的协作机制

## Worked Example | 示例讲解

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..5 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            let mut num = counter.lock().unwrap();
            *num += 1;
        }));
    }

    for handle in handles {
        handle.join().unwrap();
    }
    assert_eq!(*counter.lock().unwrap(), 5);
}
```

This shows the classic pattern of shared ownership plus synchronized mutation.

这个例子展示了“共享所有权 + 同步修改”的经典组合。

## Common Compiler Errors | 常见编译器报错

### `Rc<...> cannot be sent between threads safely`

You are using a single-threaded sharing type in a multi-threaded context.

这说明你把只适用于单线程共享的类型拿到了多线程场景里。

### borrow checker errors around moved values into threads

Spawning threads often requires `move`, which means ownership decisions become explicit very quickly.

创建线程通常需要 `move`，所以所有权决策会非常快地变得显式起来。
