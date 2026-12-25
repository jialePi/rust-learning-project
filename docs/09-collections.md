# 09 Collections and Strings | 09 集合与字符串

## Real Programs Need Data Structures | 真实程序离不开数据结构

Once you move beyond toy examples, your programs need places to store, group, search, and transform data. In Rust, collections are where ownership rules become concrete in everyday programming.

一旦你离开玩具示例，程序就必须具备存储、组织、查找和变换数据的能力。在 Rust 里，集合正是让所有权规则在日常代码中落地的地方。

## `Vec<T>`, `String`, and `HashMap<K, V>` | `Vec<T>`、`String` 与 `HashMap<K, V>`

These three are foundational:

- `Vec<T>` for ordered growable sequences
- `String` for owned UTF-8 text
- `HashMap<K, V>` for key-value storage

这三个几乎是基础中的基础：

- `Vec<T>` 表示可增长的有序序列
- `String` 表示拥有所有权的 UTF-8 文本
- `HashMap<K, V>` 表示键值存储

## Collections and Ownership | 集合与所有权

Collections are not just containers. They make ownership choices visible.

集合不只是容器，它们会让所有权决策直接暴露出来。

When you push a value, iterate over a collection, mutate an element, or extract an entry, ownership and borrowing rules determine what is allowed.

当你把值放进集合、遍历集合、修改元素或取出某个条目时，真正决定哪些写法合法的，就是所有权和借用规则。

## Strings Need Special Respect | 字符串需要特别认真对待

Rust strings are UTF-8. That means bytes, characters, and user-visible grapheme clusters are not always the same thing.

Rust 字符串是 UTF-8 编码的。这意味着字节、字符，以及用户真正看到的字形簇，并不总是一回事。

That is why string indexing is not treated like array indexing. Rust is protecting you from making invalid assumptions about text boundaries.

这也是为什么字符串索引不会像数组那样简单直接。Rust 是在防止你对文本边界做出错误假设。

## Common Mistakes | 常见错误

- confusing `String` with `&str`
- indexing strings as if every byte were a character
- cloning collections too eagerly to avoid ownership questions

常见错误包括：

- 把 `String` 和 `&str` 混为一谈
- 把字符串当数组一样按字节位置索引字符
- 为了逃避所有权问题而过早大量复制集合

## What Good Progress Looks Like | 什么算掌握得不错

You should be able to choose a collection based on the job, explain the ownership implications of common operations, and treat strings as structured text rather than just “arrays of characters.”

你应该已经能根据任务选择合适集合，解释常见操作的所有权影响，并把字符串看作“结构化文本”，而不只是“字符数组”。

## Key Terms | 术语对照

- collection: a data structure that stores multiple values
- owned string: a `String` value that owns its text data
- string slice: a borrowed string view, usually `&str`
- key-value store: a structure mapping keys to values

术语对照：

- collection：存储多个值的数据结构
- owned string：拥有文本数据所有权的 `String`
- string slice：被借用的字符串视图，通常是 `&str`
- key-value store：把键映射到值的结构

## Worked Example | 示例讲解

```rust
use std::collections::HashMap;

fn word_count(text: &str) -> HashMap<&str, usize> {
    let mut map = HashMap::new();
    for word in text.split_whitespace() {
        *map.entry(word).or_insert(0) += 1;
    }
    map
}

let counts = word_count("Rust rust\t学习 学习");
assert_eq!(counts.get("Rust"), Some(&1));
assert_eq!(counts.get("学习"), Some(&2));
```

This example combines iteration, string processing, and a frequency map in one realistic pattern.

这个例子把迭代、字符串处理和词频统计三件事结合在了一起，是非常典型的真实模式。

### Compare the keys · 比较两种计数方式

```sh
cargo run --example 06_collections_iterators -- Rust rust
cargo run --example 06_collections_iterators -- "Rust rust! 学习 学习"
```

Predict both word counts before running the commands. The first command produces these lines after the even squares.

先预测两种计数结果，再运行命令。第一条命令打印偶数平方后会显示以下两行。

```text
exact = {"Rust": 1, "rust": 1}
lowercase = {"rust": 2}
```

`exact` borrows each spelling as a slice, following the counting rule from level 04. The library function `intermediate::word_frequency` stores the result of `to_lowercase` in an owned `String`. Both split at whitespace and keep punctuation, so `rust!` remains a different key from `rust`. Both count in a `HashMap`. The example uses a `BTreeMap` for display to keep the order stable across runs.

`exact` 借用原文切片作键，计数规则与第 4 关一致。库函数 `intermediate::word_frequency` 把 `to_lowercase` 生成的 `String` 存为键。两种方法都按空白字符分词并保留标点，所以 `rust!` 和 `rust` 仍是两个键。两者都使用 `HashMap` 计数。示例在显示时才转为 `BTreeMap`，便于多次运行时按同一顺序对照结果。

## Common Compiler Errors | 常见编译器报错

### `cannot borrow ... as mutable more than once at a time`

This often appears when you are mutating a collection while still holding another active borrow into it.

这个错误常出现在：你还持有集合内部某个借用时，又试图再次可变借用整个集合。

### string-slice boundary panic or invalid UTF-8 assumptions

Not always a compiler error, but a very common conceptual bug: slicing strings at arbitrary byte positions may break UTF-8 boundaries.

这不一定是编译期报错，但却是非常常见的概念性错误：随意按字节位置切字符串，可能破坏 UTF-8 边界。
