# 07 Generics and Traits | 07 泛型与 Trait

## Abstraction Without Giving Up Types | 在不放弃类型信息的前提下做抽象

Generics let one implementation work across multiple types. Traits let different types present a common behavior interface. Together, they form the heart of reusable abstraction in Rust.

泛型允许一份实现适配多种类型。trait 允许不同类型呈现共同的行为接口。二者一起构成了 Rust 中可复用抽象的核心。

## Why Generics Matter | 为什么需要泛型

Without generics, you repeat similar logic for each concrete type. With generics, you can abstract common structure while preserving compile-time guarantees.

没有泛型时，你需要为每个具体类型重复写相似逻辑；有了泛型之后，你可以把公共结构抽象出来，同时保留编译期保证。

But abstraction is not free. A good generic API should make code simpler overall, not merely more abstract.

但抽象不是免费的。一个好的泛型 API 应该让整体代码更简单，而不是只是看起来更“高级”。

## Why Traits Matter | 为什么需要 Trait

Traits define capabilities. They are the language of shared behavior in Rust.

trait 用来定义能力，它们是 Rust 中表达“共享行为”的语言。

Examples from the standard ecosystem include formatting, cloning, comparison, iteration, and conversion. Once you start noticing traits, you begin seeing Rust less as “types plus functions” and more as “types plus capabilities.”

标准库和生态里大量能力都建立在 trait 之上，例如格式化、克隆、比较、迭代和转换。当你开始真正看见 trait 时，你就会逐渐从“类型加函数”的视角，进入“类型加能力”的视角。

## Trait Bounds and Design Intent | Trait Bound 与设计意图

A trait bound communicates what your generic code actually needs. It tells the compiler what operations are valid and tells the reader what assumptions the abstraction depends on.

trait bound 表达的是“你的泛型代码真正需要什么能力”。它既告诉编译器哪些操作合法，也告诉读者这个抽象依赖哪些前提。

That makes trait bounds both technical and communicative.

因此 trait bound 既是技术约束，也是沟通手段。

## `where` Clauses and Readability | `where` 子句与可读性

As constraints become more complex, `where` clauses often improve readability. Rust gives you a powerful type system, but it is your job to keep the interface understandable.

当约束逐渐复杂时，`where` 子句通常能提升可读性。Rust 给了你强大的类型系统，但让接口保持可理解，是你的责任。

## Common Mistakes | 常见错误

- generalizing too early
- adding trait bounds without a clear need
- treating traits as a direct copy of interfaces from other languages
- forgetting that abstraction should reduce repetition and confusion, not increase them

常见错误包括：

- 过早抽象
- 在没有清晰需求时就堆很多 trait bound
- 把 trait 生硬地当成其他语言 interface 的照搬版
- 忘记抽象的目标是减少重复和混乱，而不是制造它们

## What Good Progress Looks Like | 什么算学得不错

You should be able to write a generic function, implement a trait for a custom type, and explain how trait bounds make generic code both safer and more expressive.

你应该已经能写泛型函数、为自定义类型实现 trait，并解释 trait bound 如何让泛型代码既安全又有表现力。

## Key Terms | 术语对照

- generic parameter: a placeholder type such as `T`
- trait: a named set of capabilities or behavior contracts
- implementation: code that provides trait behavior for a type
- trait bound: a constraint saying what abilities a generic type must have
- `where` clause: an alternate syntax for expressing constraints

术语对照：

- generic parameter：像 `T` 这样的占位类型参数
- trait：一组能力或行为约定的名称
- implementation：为某个类型提供 trait 行为的实现
- trait bound：对泛型类型能力的约束
- `where` clause：表达约束的另一种语法形式

## Worked Example | 示例讲解

```rust
fn largest<T: PartialOrd>(items: &[T]) -> Option<&T> {
    let (mut candidate, rest) = items.split_first()?;
    for item in rest {
        if item > candidate {
            candidate = item;
        }
    }

    items.iter().all(|item| item <= candidate).then_some(candidate)
}

assert_eq!(largest(&[3, 8, 2, 13, 5]), Some(&13));
assert_eq!(largest::<i32>(&[]), None);
assert_eq!(largest(&[1.0, f64::NAN]), None);
```

Run `cargo run --example 05_generics_traits` to try all three cases. The `?` returns `None` for an empty slice. The first pass changes the candidate only for a strictly larger item, keeping the first reference on a tie. The second pass checks every item against the candidate. Even a single `NaN` fails this check because `NaN <= NaN` is false.

运行 `cargo run --example 05_generics_traits` 试试这三种输入。遇到空切片时，`?` 会让函数直接返回 `None`。第一遍只在遇到更大的元素时更换候选值，因此相等时会保留第一个引用。第二遍检查每个元素是否都小于或等于候选值。即使切片中只有一个 `NaN`，也无法通过检查，因为 `NaN <= NaN` 为假。

Why wait until the second pass? Imagine comparing rectangular frames by whether one fits inside another without rotating. Neither a 3×2 frame nor a 2×3 frame fits inside the other. A 3×3 frame fits both inside it. Returning early for the first incomparable pair would miss that maximum. Run `cargo test --test integration_tests maximum_can_follow` to check different orders.

为什么要等到第二遍再判断？假设用“无需旋转就能放进另一个画框”来比较画框尺寸。3×2 和 2×3 的画框彼此都放不进去，但 3×3 的画框能容纳它们。遇到前两个无法比较的元素就返回，会错过后面的最大值。运行 `cargo test --test integration_tests maximum_can_follow`，可以检验不同排列下的结果。

## Common Compiler Errors | 常见编译器报错

### `no method named ... found for type parameter T`

You are using an operation on a generic type without declaring the trait bound that makes it legal.

这说明你在泛型类型上使用了某种操作，但没有声明使之合法的 trait bound。

### `the trait bound ... is not satisfied`

The type you supplied does not implement the capability your abstraction requires.

你传入的类型没有实现抽象所要求的能力。
