# 03 参考答案

关键点：

- 只读时优先用 `&str` 或 `&T`
- 需要修改时使用 `&mut T`
- 切片返回的是对原数据的借用，不是新分配的数据

可参考 [examples/02_ownership.rs](C:\Users\Pokel\Documents\codex\rust_learning_project\examples\02_ownership.rs)。
