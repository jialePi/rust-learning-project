# 03 Exercises: Ownership and Borrowing | 03 练习：所有权与借用

## Learning Goal | 练习目标

These tasks train you to distinguish reading, mutating, and owning data.

这些练习训练你区分：读取数据、修改数据和接管数据所有权。

## Core Tasks | 核心任务

1. Write a function that takes `&String` or `&str` and returns the length.
2. Write a function that takes `&mut String` and appends text.
3. Write a `first_word` function that returns a slice of the first word.

1. 写一个函数，接收 `&String` 或 `&str` 并返回长度。
2. 写一个函数，接收 `&mut String` 并在末尾追加文本。
3. 写一个 `first_word` 函数，返回第一个单词的切片。

## Stretch Task | 挑战题

Explain why holding a mutable reference and an immutable reference at the same time can fail to compile.

解释为什么“同时持有可变引用和不可变引用”会导致编译失败。

## Hints | 提示

- ask whether the function needs ownership or only access
- prefer `&str` when read-only string access is enough
- slices should refer to original data, not newly allocated data

提示：

- 先问函数到底需要所有权，还是只需要访问权
- 当只读字符串时，优先考虑 `&str`
- 切片应当指向原数据，而不是新分配的数据
