# 02 Basic Syntax | 02 基础语法

## What This Chapter Covers | 本章覆盖什么

This chapter introduces the syntax you need in order to think clearly in Rust: variables, mutability, constants, scalar and compound types, functions, expressions, statements, and control flow. The goal is not just to write valid code, but to understand the style of reasoning Rust encourages.

本章介绍 Rust 中最基础、但也最关键的一批语法：变量、可变性、常量、标量与复合类型、函数、表达式、语句和控制流。目标不只是“写出合法代码”，而是开始理解 Rust 鼓励什么样的思考方式。

Rust syntax may look familiar if you have seen C-like languages before, but several habits are different in ways that matter later. In particular, mutability is explicit, expressions are everywhere, and types play a stronger role in shaping code.

如果你接触过 C 风格语言，Rust 语法表面上看起来并不陌生，但其中有几个习惯会在后面产生很大影响。尤其是：可变性必须显式声明、表达式几乎无处不在、类型在代码设计中的影响力更强。

## Variables and Mutability | 变量与可变性

By default, Rust variables are immutable:

默认情况下，Rust 变量是不可变的：

```rust
let x = 5;
```

If a value needs to change, you must mark the binding as mutable:

如果一个值之后需要被修改，你必须显式把绑定声明成可变：

```rust
let mut count = 0;
count += 1;
```

This design is not cosmetic. It helps you see, at the level of syntax, which parts of the program are intended to vary and which parts are meant to stay stable.

这种设计不是表面文章。它让你在语法层面就能看出：程序中哪些部分会变化，哪些部分应该保持稳定。

### Shadowing | 变量遮蔽

Rust also supports shadowing:

Rust 还支持变量遮蔽：

```rust
let spaces = "   ";
let spaces = spaces.len();
```

Shadowing creates a new binding with the same name. It is different from mutability. With `mut`, the same variable changes. With shadowing, a new variable replaces the old name in the current scope.

遮蔽会创建一个同名但新的绑定，它和可变性不是一回事。使用 `mut` 时，是同一个变量在变化；使用遮蔽时，则是在当前作用域里用新的变量覆盖旧名字。

Shadowing is especially useful when transforming data step by step while preserving a clear variable name.

遮蔽尤其适合“分步骤转换数据，但想保留同一个变量名”的场景。

## Constants | 常量

Constants use `const`, require an explicit type, and must be known at compile time:

常量使用 `const`，必须显式写出类型，而且值必须在编译期可确定：

```rust
const MAX_POINTS: u32 = 100_000;
```

Constants are appropriate for fixed configuration values, protocol limits, and domain rules that should never change during execution.

常量适合表示固定配置、协议上限，以及运行期间绝不应该变化的业务规则。

## Primitive and Compound Types | 基本类型与复合类型

### Scalar Types | 标量类型

Rust has four main scalar categories:

- integers such as `i32`, `u64`
- floating-point numbers such as `f32`, `f64`
- `bool`
- `char`

Rust 有四大类标量类型：

- 整数，例如 `i32`、`u64`
- 浮点数，例如 `f32`、`f64`
- `bool`
- `char`

Type inference is powerful, but beginners should still try to remain aware of what kind of value they are working with. Rust’s type system is not there to annoy you; it is there to keep meaning precise.

Rust 的类型推导很强，但初学者仍然应该尽量有意识地知道自己当前处理的是什么类型。类型系统不是来“找你麻烦”的，它是在帮你保持语义精确。

### Compound Types | 复合类型

The two core compound types introduced early are tuples and arrays.

本阶段最早接触到的两个核心复合类型是元组和数组。

Tuples allow mixed types:

元组允许组合不同类型：

```rust
let user = ("Alice", 20, true);
```

Arrays store values of the same type and fixed length:

数组则存储同一类型、固定长度的值：

```rust
let nums = [1, 2, 3, 4, 5];
```

Arrays are useful when size is known and stable. Tuples are useful when you need to bundle a few heterogeneous values temporarily.

当长度已知且稳定时，数组非常适合；当你只是想临时组合几个不同类型的值时，元组则更合适。

## Functions | 函数

Functions are declared with `fn`:

函数使用 `fn` 定义：

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

There are two important details here:

1. parameter types must be explicit
2. the return type follows `->`

这里有两个重要细节：

1. 参数类型必须显式写出
2. 返回类型写在 `->` 后面

Function signatures are part of how Rust encourages clarity. A signature should tell you not only what goes in and what comes out, but also hint at the role the function plays in the larger system.

函数签名本身就是 Rust 用来强化清晰性的工具之一。一个好的签名不仅要说明输入输出，还应该让人对这个函数在系统中的角色有初步判断。

## Expressions and Statements | 表达式与语句

One of the most important syntactic ideas in Rust is that many constructs are expressions. Expressions produce values. Statements primarily do work.

Rust 里最重要的语法思想之一，就是很多结构本身都是表达式。表达式会产生值；语句主要负责执行动作。

For example:

例如：

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

The final expression supplies the return value. Try adding a semicolon and look for error `E0308`.

最后一个表达式提供返回值。试着加一个分号，观察编译器的 `E0308` 报错。

```compile_fail,E0308
fn add(a: i32, b: i32) -> i32 {
    a + b;
}
```

The semicolon turns the expression into a statement. The block now evaluates to `()`, while the signature promises `i32`.

分号把表达式变成了语句，整个代码块的值变成 `()`，与函数签名中声明的 `i32` 不符。

This expression-oriented style becomes increasingly important later when you write `match`, closures, iterator chains, and block-based initialization code.

这种“表达式导向”的风格在后面会越来越重要，尤其当你写 `match`、闭包、迭代器链和基于代码块的初始化逻辑时。

### What if the sum is too large? | 如果结果超出整数范围

The short `a + b` examples above assume the sum fits in `i32`. With Cargo’s default profiles, overflow panics in debug builds and wraps in release builds. The [runnable example](../examples/01_basics.rs) uses the library’s `add`, which checks the sum in both profiles and panics on overflow.

上面的 `a + b` 假定结果能用 `i32` 表示。在 Cargo 的默认配置下，溢出会让调试版触发 panic，发布版则会发生回绕。[可运行示例](../examples/01_basics.rs) 调用库里的 `add`，两种构建都会检查范围，溢出时触发 panic。

For user input, use `checked_add` directly. A sum that fits is returned as `Some(sum)`. If it falls outside either limit, you receive `None` and can ask for a new value.

处理用户输入时，可以直接用 `checked_add`。结果在范围内时会得到 `Some(sum)`，超出上限或下限时会得到 `None`，此时可以提示用户重新输入。

```rust
use rust_learning_project::fundamentals::add;

assert_eq!(add(i32::MAX, -1), 2_147_483_646);
assert_eq!(i32::MAX.checked_add(-1), Some(2_147_483_646));
assert_eq!(i32::MAX.checked_add(1), None);
assert_eq!(i32::MIN.checked_add(-1), None);
```

## Control Flow | 控制流

### `if`

Rust requires the condition of `if` to be a boolean. It does not silently convert integers or other values into truthiness.

Rust 要求 `if` 的条件必须是布尔值。它不会像某些语言那样，把整数或其他值悄悄转换成真假。

This is a small rule with a big benefit: your intent stays explicit.

这是一个“小规则，大收益”的设计：你的意图始终保持明确。

### `loop`

`loop` creates an infinite loop:

`loop` 会创建一个无限循环：

```rust
let mut n = 0;
loop {
    n += 1;
    if n == 3 {
        break;
    }
}
```

It is useful when the repetition pattern is open-ended and termination is controlled from inside the block.

当重复模式本身没有固定边界，而结束时机需要在循环体内部决定时，它会很有用。

### `while`

Use `while` when repetition depends on a condition checked before each iteration.

当循环是否继续，取决于每轮之前的某个条件判断时，使用 `while`。

### `for`

Use `for` for iterating over ranges and collections:

`for` 最适合遍历区间和集合：

```rust
for i in 1..=5 {
    println!("{i}");
}
```

In idiomatic Rust, `for` is often preferred over manual indexing when possible, because it is safer and clearer.

在更地道的 Rust 写法中，只要合适，通常都会优先使用 `for`，而不是手动下标循环，因为它更安全，也更清晰。

## Common Beginner Mistakes | 初学者常见错误

- forgetting `mut` when a value must change
- confusing shadowing with mutation
- adding a semicolon to the final expression in a function
- assuming tuples and arrays behave the same
- trying to rely on implicit type conversions that Rust does not provide

常见错误包括：

- 需要修改值时却忘了加 `mut`
- 把遮蔽和可变性混为一谈
- 在函数最后的返回表达式后多写了分号
- 误以为元组和数组行为一致
- 试图依赖 Rust 并不会提供的隐式类型转换

## What Good Progress Looks Like | 什么算学得不错

By the end of this chapter, you should be able to:

1. write small functions with parameters and return values
2. explain the difference between expressions and statements
3. choose between `loop`, `while`, and `for`
4. use arrays and tuples appropriately
5. read a short Rust program without feeling lost in the syntax

学完这一章后，你最好已经能：

1. 写带参数和返回值的小函数
2. 解释表达式和语句的区别
3. 在 `loop`、`while` 和 `for` 之间做出基本选择
4. 合理使用数组和元组
5. 阅读一小段 Rust 程序时，不再被语法本身绊住

This chapter looks basic, but it is load-bearing. If your syntax intuition is unstable here, ownership and borrowing will feel much harder than they need to later.

这一章看起来基础，但它实际上是承重结构。如果这里的语法直觉不稳，后面的所有权与借用就会比本来更难。

## Key Terms | 术语对照

- binding: the association between a name and a value
- mutability: whether a binding may change
- shadowing: creating a new binding with the same name
- expression: code that evaluates to a value
- statement: code that performs an action

术语对照：

- binding：名字和值之间的绑定关系
- mutability：一个绑定是否允许变化
- shadowing：用同名创建一个新的绑定
- expression：会求值并产生结果的代码
- statement：主要执行动作的代码

## Worked Examples | 示例讲解

### Example 1: Expression-Based Return | 示例 1：表达式风格返回

```rust
fn grade(score: i32) -> &'static str {
    if score >= 90 {
        "A"
    } else if score >= 75 {
        "B"
    } else {
        "C"
    }
}

assert_eq!(grade(74), "C");
assert_eq!(grade(75), "B");
assert_eq!(grade(90), "A");
```

This example matters because `if` is being used as an expression. Each branch yields a value, and the entire `if` expression becomes the function result.

这个例子很重要，因为这里的 `if` 被当成了表达式来使用。每个分支都会产出值，而整个 `if` 表达式就成了函数结果。

### Example 2: `for` Over a Range | 示例 2：用 `for` 遍历区间

```rust
fn sum_to_100() -> i32 {
    let mut total = 0;
    for i in 1..=100 {
        total += i;
    }
    total
}

assert_eq!(sum_to_100(), 5050);
```

This demonstrates explicit mutation inside a loop while still using an expression as the final return value.

这个例子展示了：你可以在循环内部进行显式修改，同时仍然用表达式作为最终返回值。

Run [the basics example](../examples/01_basics.rs) with `cargo run --example 01_basics -- 10`. The optional number sets the inclusive endpoint for `counter`. The default is 5. Try 0 and 100, then edit the loop to use `..` in place of `..=`. Which values change? The example uses `checked_add` to stop if a sum exceeds `u32`.

运行 `cargo run --example 01_basics -- 10`，查看[基础示例](../examples/01_basics.rs)中的 `counter`。参数指定区间终点，默认是 5，循环包含终点。试试 0 和 100，再自己把循环里的 `..=` 改成 `..`，观察哪些结果会变化。求和超出 `u32` 范围时，示例会通过 `checked_add` 检测到溢出并停止。

## Common Compiler Errors | 常见编译器报错

### `cannot assign twice to immutable variable`

You tried to change a binding that was not declared with `mut`.

你试图修改一个没有用 `mut` 声明的绑定。

### `mismatched types`

This usually means the value you returned or assigned does not match the type Rust inferred or expected.

这通常表示你返回或赋值的值，与 Rust 推断或要求的类型不一致。

### `expected ';'` or return-type mismatch caused by a semicolon

If the final line of a function has a semicolon, it becomes a statement instead of an expression, which often breaks the expected return type.

如果函数最后一行带了分号，它就会变成语句而不是表达式，这常常会导致返回类型不匹配。
