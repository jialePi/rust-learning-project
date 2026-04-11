# 04 Structs, Enums, and Pattern Matching | 04 结构体、枚举与模式匹配

## From Syntax to Modeling | 从语法进入建模

This chapter is about modeling the shape of your program. Rust strongly encourages you to represent data and state explicitly. Good modeling reduces bugs because it narrows what the program is allowed to represent.

这一章的重点是“建模”。Rust 强烈鼓励你把数据和状态显式表达出来。好的建模会减少 bug，因为它会收紧“程序被允许表达什么”这件事。

Instead of scattering flags and loosely related values across many variables, Rust pushes you toward using types that reflect the domain.

Rust 不鼓励你把一堆标志位和松散相关的值四散地放在变量里，而是倾向于推动你使用真正能反映业务语义的类型。

## Structs: Modeling Entities with Fields | Struct：用字段表达实体

A `struct` is the standard tool for grouping related fields into a named type. It is ideal for objects such as users, orders, tasks, positions, or configuration records.

`struct` 是把相关字段组合成一个命名类型的标准工具。它非常适合表达用户、订单、任务、坐标、配置项等实体。

The main question to ask is not “how do I write a struct,” but “do these values belong together semantically?”

真正该问的问题不是“结构体怎么写”，而是“这些值在语义上是否属于同一个对象”。

When the answer is yes, a `struct` usually improves readability and correctness.

如果答案是肯定的，那么使用 `struct` 通常就能显著提升可读性和正确性。

## Enums: Modeling Possibilities and States | Enum：表达可能性与状态

An `enum` represents one value that may be one of several well-defined variants. This is one of the most powerful modeling tools in Rust because many real problems are about finite sets of possible states.

`enum` 表示“一个值可能是若干已定义变体之一”。这是 Rust 中最强大的建模工具之一，因为现实中的很多问题本质上都在处理“有限状态集合”。

Enums are excellent for:

- success vs failure
- message types
- state machines
- command representations
- optional modes of operation

枚举非常适合表达：

- 成功与失败
- 不同消息类型
- 状态机
- 命令表示
- 若干可选工作模式

If you find yourself using several booleans to represent mutually exclusive cases, that is often a sign that an enum would be better.

如果你发现自己用多个布尔值去表示彼此互斥的情况，那通常意味着应该改用 enum。

## Pattern Matching with `match` | 使用 `match` 进行模式匹配

`match` lets you branch not only on simple values, but on structured shapes. It can inspect enum variants, destructure tuples and structs, and force you to consider all cases.

`match` 不只是根据简单值做分支，它还能对“结构本身”做匹配。它可以检查枚举分支、解构元组和结构体，并强制你考虑所有情况。

This exhaustiveness is one of its greatest strengths. When your type changes, the compiler points out all the places where your logic is now incomplete.

这种“穷尽性检查”是它最大的价值之一。当你的类型定义发生变化时，编译器会帮你指出所有逻辑尚未覆盖完全的地方。

## `match` Versus `if let` | `match` 和 `if let` 的区别

Use `match` when you want a complete, explicit handling of possibilities. Use `if let` when only one pattern matters and the rest can be ignored cleanly.

当你想完整、显式地处理所有可能性时，使用 `match`；当你只关心某一种模式，其余情况可以自然忽略时，使用 `if let`。

For learning, `match` is usually the better teacher because it reveals the full shape of the problem.

对学习来说，`match` 往往是更好的老师，因为它会把问题的整体结构暴露出来。

## Good Modeling Reduces Logic Complexity | 好的建模会降低逻辑复杂度

One of Rust’s biggest lessons is that types are not just containers. They are tools for shaping what kinds of mistakes are even possible.

Rust 很重要的一课是：类型不只是“装数据的容器”，它还是在塑造“哪些错误有机会发生”的工具。

If your model is weak, the logic layer becomes cluttered with checks. If your model is strong, the logic layer becomes shorter and more obvious.

如果建模很弱，逻辑层就会堆满检查条件；如果建模很强，逻辑层就会更短、更直接。

## Key Terms | 术语对照

- field: a named piece of data inside a struct
- variant: one possible case inside an enum
- destructuring: pulling data out of a structured value
- exhaustiveness: covering every possible case
- state space: the full set of allowed possibilities

术语对照：

- field：结构体中的一个命名数据项
- variant：枚举中的一个可能分支
- destructuring：从结构化值中拆出内部数据
- exhaustiveness：覆盖所有可能情况
- state space：被允许的完整状态空间

## Worked Examples | 示例讲解

### Example 1: A Simple Struct | 示例 1：简单结构体

```rust
struct Book {
    title: String,
    author: String,
    pages: u32,
}
```

```rust
struct Book {
    title: String,
    author: String,
    pages: u32,
}
```

This type communicates that these three fields belong to one domain concept rather than living as unrelated variables.

这个类型表达的是：这三个字段属于同一个业务概念，而不是三个彼此无关的变量。

### Example 2: Enum Plus Match | 示例 2：枚举配合匹配

```rust
enum Command {
    Start,
    Stop,
    Restart,
}

fn handle(cmd: Command) {
    match cmd {
        Command::Start => println!("starting"),
        Command::Stop => println!("stopping"),
        Command::Restart => println!("restarting"),
    }
}
```

```rust
enum Command {
    Start,
    Stop,
    Restart,
}

fn handle(cmd: Command) {
    match cmd {
        Command::Start => println!("starting"),
        Command::Stop => println!("stopping"),
        Command::Restart => println!("restarting"),
    }
}
```

This is a classic example of explicit state modeling. The compiler knows exactly what possibilities exist.

这是“显式状态建模”的经典例子。编译器可以确切知道哪些可能性存在。

## Common Compiler Errors | 常见编译器报错

### non-exhaustive patterns

You handled some cases but not all of them. Rust is preventing hidden logic gaps.

你处理了部分情况，但没有覆盖全部分支。Rust 在帮你避免隐藏的逻辑缺口。

### no field ... on type ...

You attempted to access a field that does not exist on the struct you defined.

你试图访问某个结构体上并不存在的字段。

### mismatched types between enum branches

If different branches of a `match` produce incompatible types, Rust will reject the expression.

如果 `match` 的不同分支产出的类型彼此不兼容，Rust 就会拒绝整个表达式。

## Common Mistakes | 常见错误

- using many unrelated variables where a struct should exist
- using booleans where an enum should represent state
- writing `match` only to satisfy the compiler, not to reflect real domain logic
- ignoring the opportunity to encode invariants through types

常见错误包括：

- 明明应该抽成 struct，却把数据拆成很多零散变量
- 明明应该用 enum 表达状态，却用布尔值硬撑
- 写 `match` 时只想着“过编译”，而不是表达真实业务逻辑
- 错过了用类型编码不变量的机会

## A Strong Completion Standard | 一个更高质量的过关标准

By the end of this chapter, you should be able to decide:

- when a concept deserves a struct
- when a finite set of possibilities deserves an enum
- when `match` improves clarity over chained conditionals

学完这一章后，你最好已经能判断：

- 什么时候一个概念值得抽成 struct
- 什么时候一组有限状态值得用 enum 表达
- 什么时候 `match` 会比一串条件判断更清晰

That shift from “writing code” to “designing representational boundaries” is a major step toward real Rust fluency.

从“写代码”转向“设计表达边界”，是 Rust 真正熟练的重要一步。
