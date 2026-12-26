# 03 Ownership, Borrowing, References, and Slices | 03 所有权、借用、引用与切片

## Why This Chapter Is the Turning Point | 为什么这一章是分水岭

This is the chapter where Rust stops being “a language with some unusual syntax” and becomes “a language with a different resource model.” Ownership is the core idea that explains why Rust can provide memory safety without a garbage collector.

这一章是 Rust 的真正分水岭。从这里开始，Rust 不再只是“语法有些特别的语言”，而是“资源模型完全不同的语言”。所有权正是 Rust 在没有垃圾回收器的前提下仍能保证内存安全的核心原因。

If you struggle here, that is normal. Many learners experience a temporary slowdown when moving from syntax to semantics. The important thing is not to memorize the rules mechanically, but to see what problem the rules are solving.

如果你在这里感到困难，这是完全正常的。很多学习者都会在“从语法进入语义”的阶段短暂变慢。关键不是机械背规则，而是先看清这些规则到底在解决什么问题。

## The Three Ownership Rules | 所有权三条规则

Rust’s ownership model is often introduced with three rules:

1. every value has an owner
2. there can only be one owner at a time
3. when the owner goes out of scope, the value is dropped

Rust 的所有权模型通常从三条规则开始：

1. 每个值都有一个所有者
2. 同一时刻只能有一个所有者
3. 当所有者离开作用域时，值会被释放

These rules are simple to say, but their consequences are far-reaching. They influence function signatures, variable assignment, data structure design, iteration style, and even how you split code across modules.

这三条规则说起来很简单，但影响范围极大。它们会影响函数签名、变量赋值、数据结构设计、迭代方式，甚至会影响你如何拆分模块。

## Moves: Why Assignment Sometimes Transfers Ownership | Move：为什么赋值有时会转移所有权

For simple stack-friendly types, assignment often behaves like copying. But for types such as `String`, assigning to another variable typically moves ownership:

对于简单、适合按值复制的栈上类型，赋值常常像复制；但对于 `String` 这类类型，把值赋给另一个变量时通常会发生所有权转移：

```rust
let s1 = String::from("hello");
let s2 = s1;
```

After this, `s1` is no longer valid. Rust does this to avoid ambiguity about who should free the heap allocation.

在这之后，`s1` 就不再有效了。Rust 这么做，是为了避免“到底由谁来释放堆内存”的歧义。

The move model protects you from double free bugs and from hidden expensive copies. It also forces you to make data transfer explicit.

move 模型可以避免双重释放问题，也避免隐式的高成本深拷贝。同时，它还迫使你把数据转移这件事显式地想清楚。

## `Copy` and `Clone` | `Copy` 与 `Clone`

Some types implement `Copy`, meaning assignment duplicates the value cheaply and implicitly. Others do not, and you must use `clone()` if you really want a second owned value.

有些类型实现了 `Copy`，这意味着赋值会进行廉价且隐式的复制。另一些类型则没有实现 `Copy`，如果你真的想获得第二份拥有所有权的值，就必须显式调用 `clone()`。

This distinction matters:

- `Copy` is cheap and implicit
- `Clone` is explicit and may be expensive

这个区分非常重要：

- `Copy` 是廉价、隐式的
- `Clone` 是显式的，而且可能代价较高

Using `clone()` is not automatically wrong, but overusing it is often a sign that ownership boundaries are still unclear.

使用 `clone()` 本身并不一定是错的，但如果大量依赖它，通常意味着所有权边界还没有真正想清楚。

## Borrowing | 借用

Borrowing lets you use a value without taking ownership of it.

借用允许你在不接管所有权的前提下使用一个值。

There are two main forms:

- `&T` for shared, immutable access
- `&mut T` for exclusive, mutable access

主要有两种形式：

- `&T` 用于共享的、不可变访问
- `&mut T` 用于独占的、可变访问

Borrowing is the mechanism that keeps Rust code flexible. Without borrowing, functions would need to take ownership far too often, making programs clumsy and difficult to compose.

借用是让 Rust 代码保持灵活性的关键机制。如果没有借用，函数就会过于频繁地接管数据所有权，从而让程序变得笨重、难组合。

## The Borrowing Rules | 借用规则

Rust enforces a famous rule:

- you may have many immutable references
- or one mutable reference
- but not both at the same time

Rust 有一条非常著名的规则：

- 你可以同时拥有多个不可变引用
- 或者只拥有一个可变引用
- 但不能在同一时间两者并存

This rule is fundamentally about preventing data races and invalid reads. It is a compile-time discipline for safe aliasing.

这条规则本质上是在防止数据竞争和无效读取。它是 Rust 在编译期对“安全别名访问”施加的纪律。

## References in Function Design | 函数设计中的引用

When designing a function, ask:

- does this function only read the data?
- does it need to mutate the data?
- does it need to take ownership of the data?

在设计函数时，请先问自己：

- 这个函数只是读取数据吗？
- 它需要修改数据吗？
- 它需要接管数据所有权吗？

Those three questions usually guide you toward `&T`, `&mut T`, or ownership-taking parameters.

这三个问题通常就能引导你决定：参数应当是 `&T`、`&mut T`，还是直接接收所有权。

Thinking at this level is more useful than merely memorizing syntax.

按这个层次去思考，会比单纯背语法更有用。

## Slices | 切片

Slices let you borrow a contiguous portion of data rather than the whole allocation. Common forms include `&str` for strings and `&[T]` for arrays or vectors.

切片允许你借用一段连续数据，而不是整个分配对象。常见形式包括字符串切片 `&str`，以及数组或向量切片 `&[T]`。

Slices are powerful because they provide:

- flexible read access
- zero-copy views
- clearer APIs when only part of data matters

切片很强大，因为它们提供了：

- 灵活的只读访问
- 零拷贝视图
- 当你只关心部分数据时，更清晰的 API

For example, a function returning the first word of a string does not need to allocate a new string. It can return a slice instead.

例如，一个返回字符串首个单词的函数，并不需要分配新的字符串，它可以直接返回一个切片。

### Measure a borrowed slice | 测量借来的切片

Run `cargo run --example 02_ownership -- 学习`. The example first borrows the input to measure it. Then it appends ` Rust` through a mutable borrow and shows the slice before the first ASCII space. Try `"学习 Rust"` or an emoji as input. Multiple arguments are joined with one space.

运行 `cargo run --example 02_ownership -- 学习`。示例先借用输入，测量它的长度，再通过可变借用追加 ` Rust`，最后显示第一个半角空格之前的切片。可以改用 `"学习 Rust"` 或表情符号试一试。多个参数会用一个空格连接。

```rust
use rust_learning_project::fundamentals::first_word;

let message = String::from("学习 Rust");
let word = first_word(&message);
assert_eq!(word, "学习");
assert_eq!(word.len(), 6);
assert_eq!(word.chars().count(), 2);
assert_eq!(message.get(..1), None);
assert_eq!(message.get(..3), Some("学"));
```

`len()` counts UTF-8 bytes. Each of these two characters uses three bytes. A slice must start and end on character boundaries, so `get(..1)` returns `None`. The `chars()` iterator counts Unicode scalar values. Several can combine into one visible symbol.

`len()` 统计 UTF-8 字节数。“学”和“习”各占三个字节。切片的两端都必须在字符边界上，所以 `get(..1)` 返回 `None`。`chars()` 逐个遍历 Unicode 标量值，多个标量值有时会组合成一个可见符号。

Why must the example finish using `word` before moving `message`? This version fails to compile because the slice would still be used after the move.

为什么示例要先用完 `word` 才能移动 `message`？下面这段代码在移动之后还会使用借来的切片，编译器会拒绝它。

```compile_fail,E0505
use rust_learning_project::fundamentals::first_word;

let message = String::from("学习 Rust");
let word = first_word(&message);
let moved = message;
println!("{word} {moved}");
```

## Why Ownership Is Worth the Pain | 为什么所有权值得花力气啃

Ownership can feel restrictive at first because it asks you to be explicit about who controls data. But that explicitness creates huge long-term benefits:

- fewer memory bugs
- fewer hidden copies
- clearer APIs
- safer concurrency foundations

一开始所有权可能会让人觉得“很受限制”，因为它逼你显式说明到底是谁控制数据。但正是这种显式性，带来了长期收益：

- 更少的内存错误
- 更少的隐式拷贝
- 更清晰的 API
- 更可靠的并发基础

Many later parts of Rust, including lifetimes, iterators, and concurrency, become easier once ownership feels natural.

Rust 后面的很多内容，包括生命周期、迭代器和并发，都会在所有权变成直觉之后明显容易很多。

## Common Mistakes in This Chapter | 本章常见错误

- using a value after it has been moved
- adding `clone()` everywhere instead of understanding ownership flow
- trying to keep mutable and immutable references alive together
- returning references to local data that will be dropped

本章常见错误包括：

- 在值被 move 之后继续使用它
- 遇到问题就到处加 `clone()`，而不是理解所有权流动
- 试图让可变引用和不可变引用同时长期存在
- 返回指向局部数据的引用，而这些数据马上就会被释放

## How to Study This Chapter Well | 如何把这一章学扎实

Draw boxes and arrows. Mark who owns what. Note when a function borrows, mutates, or takes ownership. Treat compiler errors as hints about the data-flow model.

建议多画图：画出数据框、箭头、所有者关系。标注某个函数是在借用、修改，还是接管所有权。把编译器错误当作关于“数据流模型”的提示。

If you can explain ownership with your own small examples, not just with tutorial examples, you are making real progress.

如果你已经能不用教程里的例子，而是用自己写的小例子来解释所有权，那就说明你真的在进步。

## Key Terms | 术语对照

- owner: the binding responsible for a value
- move: ownership transfer from one binding to another
- borrow: temporary access without taking ownership
- mutable borrow: exclusive access that allows mutation
- slice: a borrowed view into part of some data

术语对照：

- owner：对某个值负责的绑定
- move：所有权从一个绑定转移到另一个绑定
- borrow：不接管所有权的临时访问
- mutable borrow：允许修改的独占访问
- slice：对部分数据的借用视图

## Worked Examples | 示例讲解

### Example 1: Borrowing Instead of Moving | 示例 1：用借用避免所有权转移

```rust
fn len_of(text: &str) -> usize {
    text.len()
}

fn main() {
    let name = String::from("Rust");
    let n = len_of(&name);
    println!("{name} has length {n}");
}
```

The function only needs read access, so borrowing is a better fit than taking ownership.

函数只需要读取数据，因此借用比接管所有权更合适。

### Example 2: Mutable Borrow for In-Place Change | 示例 2：用可变借用做原地修改

```rust
fn append_world(text: &mut String) {
    text.push_str(" world");
}
```

This function communicates its intent through the signature: it will modify the original string.

这个函数通过签名本身传达了意图：它会修改原始字符串。

## Common Compiler Errors | 常见编译器报错

### `borrow of moved value`

You used a value after ownership had already been transferred.

这说明你在所有权已经转移之后，又继续使用了原来的值。

### `cannot borrow ... as mutable because it is also borrowed as immutable`

You tried to create a mutable borrow while an immutable borrow was still alive.

你试图在不可变借用还活着的时候，再创建一个可变借用。

### `returns a reference to data owned by the current function`

You attempted to return a reference to local data that will be dropped when the function ends.

你试图返回一个指向局部数据的引用，而这些数据会在函数结束时被释放。
