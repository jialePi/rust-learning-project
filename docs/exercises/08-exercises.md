# 08 Exercises: Lifetimes | 08 练习：生命周期

## Learning Goal | 练习目标

These tasks help you describe reference relationships rather than fear the syntax.

这些练习帮助你学会描述引用关系，而不是只对生命周期语法感到紧张。

## Core Tasks | 核心任务

1. Write a `longest` function and annotate lifetimes.
2. Explain whether lifetimes “extend references” or “describe relationships.”
3. Summarize the lifetime error you see most often.

1. 写一个 `longest` 函数，并补上生命周期标注。
2. 解释生命周期是在“延长引用寿命”还是“描述关系”。
3. 总结你最常见的一类生命周期报错。

## Stretch Task | 挑战题

Try writing `longest` without lifetime annotations, inspect the compiler error, and explain what information Rust is missing.

尝试在不写生命周期标注的前提下实现 `longest`，观察编译器报错，并解释 Rust 缺少了什么信息。

## Hints | 提示

- start from ownership and scope, not syntax
- ask which input the output reference depends on
- remember that local references cannot outlive local data

提示：

- 从所有权与作用域开始思考，而不是从语法开始
- 问自己：输出引用依赖哪个输入
- 记住：局部引用不能比局部数据活得更久
