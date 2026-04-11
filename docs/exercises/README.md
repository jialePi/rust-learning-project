# Exercise Guide | 练习使用说明

## Why These Exercises Exist | 为什么要做这些练习

These exercises are designed to bridge the gap between “I understood the chapter” and “I can actually write Rust.” Reading is necessary, but Rust becomes much clearer when you write code, hit compiler errors, and repair your understanding.

这些练习的目标，是帮助你跨过“我看懂了章节”与“我真的能写出来”之间的鸿沟。阅读当然必要，但 Rust 真正开始变清楚，往往是在你亲手写代码、遇到编译器错误、再修正理解的时候。

## Recommended Order | 推荐顺序

1. read the chapter in `docs/`
2. attempt the matching file in `docs/exercises/`
3. only then compare with `docs/solutions/`

推荐顺序：

1. 先阅读 `docs/` 下对应章节
2. 再尝试 `docs/exercises/` 中匹配的练习
3. 最后再对照 `docs/solutions/`

## How to Use the Exercises Well | 如何高质量使用练习

- try to solve each task without checking the solution immediately
- write small runnable snippets, not only mental answers
- keep a note of compiler messages you did not understand at first
- after solving, explain the idea in your own words

建议这样使用练习：

- 每题先独立尝试，不要第一时间看答案
- 尽量写成可运行的小代码，而不是只在脑中作答
- 把一开始看不懂的编译器报错记下来
- 做完之后，用自己的话复述思路

## What to Focus On | 做练习时重点关注什么

Do not optimize only for “getting something that compiles.” Also ask:

- why does this signature use borrowing?
- why does this return `Result` instead of `bool`?
- why is this pattern clearer with `enum` or `match`?
- what mistake is the compiler protecting me from?

不要只追求“写到能过编译”。还要继续问：

- 为什么这个签名用的是借用？
- 为什么这里返回 `Result` 而不是 `bool`？
- 为什么这个场景用 `enum` 或 `match` 更清晰？
- 编译器到底在防我犯什么错？
