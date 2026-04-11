# 08 Solution Notes: Lifetimes | 08 参考答案：生命周期

## Key Answers | 关键答案

- lifetimes do not make references live longer
- lifetimes describe validity relationships
- many lifetime issues are really scope and ownership issues

- 生命周期不会让引用活得更久
- 生命周期描述的是有效关系
- 很多生命周期问题本质上是作用域和所有权问题

## What Matters Most | 最重要的理解点

Do not memorize `'a` as decoration. Use it to explain which references are tied together.

不要把 `'a` 当成装饰语法去背，要把它看成“说明哪些引用绑在一起”的工具。
