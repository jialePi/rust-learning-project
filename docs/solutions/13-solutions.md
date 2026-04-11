# 13 Solution Notes: Concurrency | 13 参考答案：并发

## Key Answers | 关键答案

- threads create concurrent execution paths
- channels support message passing
- `Arc<Mutex<T>>` enables shared mutable state with synchronization

- 线程提供并发执行路径
- channel 支持消息传递
- `Arc<Mutex<T>>` 提供带同步保护的共享可变状态

## What Matters Most | 最重要的理解点

Rust concurrency is still ownership reasoning, just under multi-threaded pressure.

Rust 并发本质上仍然是在处理所有权，只是把问题放到了多线程压力之下。
