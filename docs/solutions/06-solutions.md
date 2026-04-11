# 06 Solution Notes: Error Handling | 06 参考答案：错误处理

## Key Answers | 关键答案

- return `Result` when an operation may fail
- return `Option` when a value may be absent
- use `?` to propagate failure upward cleanly

- 当操作可能失败时优先返回 `Result`
- 当值可能不存在时优先返回 `Option`
- 用 `?` 干净地把失败向上传播

## What Matters Most | 最重要的理解点

The deepest lesson is that failure should be part of the function contract, not an afterthought.

最核心的理解是：失败路径应当成为函数契约的一部分，而不是事后补丁。
