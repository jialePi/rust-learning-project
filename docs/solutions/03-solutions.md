# 03 Solution Notes: Ownership and Borrowing | 03 参考答案：所有权与借用

## Key Answers | 关键答案

- prefer `&str` or `&T` for read-only access
- use `&mut T` when in-place mutation is required
- slices borrow original data rather than allocating new data

- 只读场景优先考虑 `&str` 或 `&T`
- 需要原地修改时使用 `&mut T`
- 切片借用原数据，而不是重新分配新数据

## What Matters Most | 最重要的理解点

The correct signature is usually the one that matches intent: read, mutate, or own.

正确的函数签名通常就是最能表达意图的那个：读取、修改，还是接管所有权。
