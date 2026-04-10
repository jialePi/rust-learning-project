# 14 异步

## 你需要先知道

- `async fn` 返回的是 Future
- Future 需要 executor 驱动
- `await` 只能在 async 上下文中使用

## 现实开发中常见生态

- `tokio`
- `reqwest`
- `axum`
- `tracing`

## 本项目目标

先理解 async 基本模型，再进入真实生态。
