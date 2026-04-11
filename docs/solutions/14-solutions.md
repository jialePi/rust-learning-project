# 14 Solution Notes: Async | 14 参考答案：异步

## Key Answers | 关键答案

- `async fn` returns a future
- a future needs a runtime or executor to make progress
- `await` marks a suspension point, not a new thread

- `async fn` 返回 future
- future 需要运行时或 executor 才能推进
- `await` 表示挂起点，而不是新线程

## What Matters Most | 最重要的理解点

Async is mainly a model for non-blocking waiting and coordination, not a universal performance trick.

异步主要是处理非阻塞等待与协作的模型，而不是万能性能技巧。
