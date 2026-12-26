# 30-Day Rust Study Plan | 30 天 Rust 学习计划

## How to Use This Plan | 如何使用这份计划

This plan is designed to keep momentum high without making daily work overwhelming. Each day should combine reading, running, writing, and reflection.

这份计划的设计目标，是在不过度压垮每日学习量的前提下，持续保持推进节奏。每天最好都包含阅读、运行、动手和复盘四个动作。

## The Four-Part Daily Loop | 每日四步闭环

1. read a chapter
2. run a command or example
3. change or write some code
4. summarize one insight and one mistake

每日建议保持这个四步闭环：

1. 读一章
2. 跑一个命令或示例
3. 改一点或写一点代码
4. 总结一个收获和一个错误

## Daily checkpoints | 每日任务

Run `cargo run -- show 03` with the chapter number for that day. Open the printed paths for the chapter, exercise and solution. Use `cargo run --example 01_basics` with the example name in the table. The [challenge guide](../exercises/README.md) lists each level’s test command.

将 `cargo run -- show 03` 中的编号换成当天章节，按输出路径打开文档、练习与解答。把 `cargo run --example 01_basics` 中的示例名替换为表中名称即可运行。[闯关指南](../exercises/README.md)列出了各关的测试命令。

| Day · 天 | Chapter · 章 | Checkpoint · 当天成果 |
| --- | --- | --- |
| 1 | 00–01 | Run `cargo run` and locate the chapter on ownership. 运行学习导航，找到所有权章节。 |
| 2 | 02 | Predict the sum through 10. Check with `cargo run --example 01_basics -- 10`, then change the loop and try again. 先预测终点为 10 时的和，运行验证后，自己修改循环再试。 |
| 3 | 02 | Pass level 01. Explain the boundaries at 75 and 90. 通过第 1 关，解释 75 和 90 两处分支。 |
| 4 | 03 | Run `02_ownership`. Mark the move and both kinds of borrow. 找出移动、共享借用与可变借用。 |
| 5 | 03 | Pass level 02. Run `cargo run --example 02_ownership -- 学习` and explain the six UTF-8 bytes. 通过第 2 关，运行示例，解释“学习”为何占六个 UTF-8 字节。 |
| 6 | 04 | Run `03_structs_enums`. Add a message variant and handle it. 新增一种消息并补齐匹配分支。 |
| 7 | 04 | Model a task’s status as an enum and test both states. 用枚举表示任务状态并验证两种状态。 |
| 8 | 05 | Trace a public function from `src/lib.rs` to its integration test. 从库入口追踪一个公共函数到集成测试。 |
| 9 | 06 | Run `cargo run --example 04_error_handling -- bad-42 9 -24`. Explain why the last value still runs. 解释前两个输入出错后，为什么程序仍能处理最后一个数。 |
| 10 | 06 | Pass level 03. Add a negative even input. 通过第 3 关，再补一个负偶数用例。 |
| 11 | 07 | Run `05_generics_traits` and implement the same trait for a second type. 为第二种类型实现相同的 trait。 |
| 12 | 07 | Try `largest` on an empty slice. Explain its return type. 用空切片调用 `largest` 并解释返回类型。 |
| 13 | 08 | Sketch the lifetimes of both inputs to `longest`. 画出 `longest` 两个输入的有效范围。 |
| 14 | 08 | Run `cargo test --doc chapter_08`. Move the last use of a borrowed value to fix E0597. 运行测试，调整借用值最后一次使用的位置，修复 E0597。 |
| 15 | 09 | Run `06_collections_iterators`. Predict two word counts before checking. 预测两个词的出现次数再验证。 |
| 16 | 09 | Run `cargo run --example 06_collections_iterators -- Rust rust`. Which line matches level 04’s `count_words`? Explain why `intermediate::word_frequency` has one key. 找出与第 4 关规则一致的一行，解释库函数为何只得到一个键。 |
| 17 | 10 | Rewrite the even-square pipeline as a loop. Compare output order. 用循环重写偶数平方计算，比较输出顺序。 |
| 18 | 10 | Pass level 04 with duplicates and empty input. 通过第 4 关，覆盖重复值与空输入。 |
| 19 | 11 | Run `cargo test --test integration_tests`. Add a boundary assertion. 运行集成测试，添加一个边界断言。 |
| 20 | 11 | Run `cargo fmt --check` and `cargo clippy --all-targets`. Explain one suggestion. 运行格式和静态检查，解释一条建议。 |
| 21 | 11 | Recheck levels 01–04. Record a failure you can now diagnose. 复测前四关，记录一个现在能定位的故障。 |
| 22 | 12 | Put a value in `Box` and explain who drops it. Run `cargo test --doc chapter_12` and compare compile-time and runtime checks. 用 `Box` 存储值，说明由谁释放。运行测试，对比编译时与运行时检查。 |
| 23 | 13 | Run `07_concurrency` twice. Compare message order and final count. 运行两次，对比消息顺序与最终计数。 |
| 24 | 14 | Run `08_async_intro` and explain `Ready` and `Pending`. 观察并解释两种轮询结果。 |
| 25 | 15 | Inspect both Cargo manifests. Explain the separate exercise tests. 对比两份 Cargo 清单，解释练习测试为何独立。 |
| 26 | 16 | Pass level 05. Compare your model with `Task` in the capstone. 通过第 5 关，对比毕业项目的任务结构。 |
| 27 | 16 | Follow the [CLI walkthrough](16-capstone.md#try-the-task-manager) and inspect the JSON. 完成命令行实操并检查导出内容。 |
| 28 | 17–18 | Define five terms in both languages and explain one compiler diagnostic. 用双语解释五个术语，解读一条编译器诊断。 |
| 29 | 16 | Add one CLI failure case to `tests/capstone.rs` and run `cargo test --test capstone`. 增加一个命令失败用例并运行测试。 |
| 30 | 16 | Run `cargo test --all-targets` and `cargo test --doc`, check all five starters and demonstrate your project. 运行常规测试和文档测试，复测五关并演示项目。 |

## If You Fall Behind | 如果进度落后了怎么办

Do not try to compensate by cramming five chapters in one day. Instead:

1. re-enter with one chapter
2. run one example
3. do one exercise
4. continue from there

不要试图通过“一天补五章”来追进度。更好的方式是：

1. 先重新进入一章
2. 跑一个示例
3. 做一道练习
4. 再继续往后推进

Consistency recovers faster than intensity.

恢复节奏，通常比临时猛冲更有效。

## The Most Important Rule | 最重要的一条规则

Do not optimize for finishing the list. Optimize for understanding the shape of the language. If one concept takes two days, that is still productive learning.

不要把目标变成“勾完列表”，而要把目标放在“理解语言结构”上。即使某个概念花了两天，只要真正学懂，依然是高质量进展。
