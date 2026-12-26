# 08 Lifetimes | 08 生命周期

## Lifetimes Are About Valid References | 生命周期在讨论“引用何时有效”

Lifetimes are not about measuring how long objects exist in wall-clock time. They are about expressing and checking how long references remain valid relative to one another.

生命周期并不是在计算对象“真实世界里活了多久”。它讨论的是：不同引用之间，谁在谁的有效期之内保持有效。

## Why Lifetimes Exist | 为什么生命周期存在

Rust needs a way to prove that references never outlive the data they point to. In many simple cases, the compiler can infer this. In more ambiguous cases, lifetime annotations explain the relationship explicitly.

Rust 需要一种方式来证明：引用绝不会比它指向的数据活得更久。在很多简单情况下，编译器可以自动推断；在更模糊的场景里，生命周期标注就是用来显式说明这种关系的。

## The Right Mental Model | 正确的心智模型

Do not start with syntax. Start with questions:

- where does this reference come from?
- how long is that data guaranteed to live?
- if this reference is returned, what input is it tied to?

不要从语法本身开始。先问这几个问题：

- 这个引用来自哪里？
- 这份数据保证会活多久？
- 如果这个引用被返回，它和哪个输入绑定在一起？

Once those answers are clear, the annotations become much less mysterious.

当这些问题先想清楚之后，生命周期标注就不会那么神秘。

## Common Mistakes | 常见错误

- returning references to local values
- copying `'a` around without understanding what it constrains
- thinking lifetime syntax itself is the goal

常见错误包括：

- 返回对局部值的引用
- 不理解约束关系，就机械到处写 `'a`
- 误以为生命周期语法本身才是学习目标

## What You Should Be Able to Explain | 学完后你应该能解释什么

You should be able to explain lifetimes in plain language: they describe the relationship between references and the data they borrow, and they help Rust reject invalid reference flows before runtime.

你应该已经能用自然语言解释生命周期：它描述的是引用与被借用数据之间的有效关系，并帮助 Rust 在运行前拒绝无效引用流。

## Key Terms | 术语对照

- lifetime: the valid scope relationship of a reference
- lifetime annotation: explicit syntax such as `'a`
- elision: compiler rules that infer lifetimes automatically
- borrowed data: data accessed through a reference

术语对照：

- lifetime：引用有效范围之间的关系
- lifetime annotation：像 `'a` 这样的显式标注
- elision：编译器自动省略并推断生命周期的规则
- borrowed data：通过引用访问的数据

## Worked Example | 示例讲解

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() {
        x
    } else {
        y
    }
}

assert_eq!(longest("rust", "学习"), "学习");
assert_eq!(longest("abc", "xyz"), "abc");
```

`str::len` counts UTF-8 bytes. The two characters in `学习` occupy six bytes. A tie returns the first argument.

`str::len` 按 UTF-8 字节数计算长度。“学习”两个字占六个字节。长度相等时返回第一个参数。

This does not make either input live longer. It only tells Rust that the returned reference is tied to the lifetime shared by the inputs.

这个标注不会让任何输入“活得更久”。它只是在告诉 Rust：返回的引用与输入之间共享同一个生命周期约束关系。

### How long can we use the result? | 返回的引用能用多久？

Run `cargo test --doc chapter_08` to check both versions below against the library. In the first, `outer` is longer, but the caller must allow for either input to be returned. The last use of `word` comes after `inner` has been dropped, so the compiler reports E0597.

运行 `cargo test --doc chapter_08`，用库里的函数验证下面两种写法。第一段里，虽然 `outer` 更长，调用者仍须按函数签名考虑返回任一输入的可能性。最后使用 `word` 时，`inner` 已被释放，因此编译器报 E0597。

```compile_fail,E0597
use rust_learning_project::intermediate::longest;

let outer = String::from("ownership");
let word;
{
    let inner = String::from("rust");
    word = longest(&outer, &inner);
}
assert_eq!(word, "ownership");
```

Move the assertion inside the block. Both inputs are still alive when the result is used.

把断言移到内层代码块，使用返回值时两个输入都还有效。

```rust
use rust_learning_project::intermediate::longest;

let outer = String::from("ownership");
{
    let inner = String::from("rust");
    let word = longest(&outer, &inner);
    assert_eq!(word, "ownership");
}
assert_eq!(outer, "ownership");
```

## Common Compiler Errors | 常见编译器报错

### `missing lifetime specifier`

Rust cannot infer which input reference the output should be tied to.

Rust 无法推断输出引用到底应该和哪个输入引用建立关系。

### `borrowed value does not live long enough`

The referenced data may be dropped before the borrow is finished.

这说明被引用的数据可能会先于借用结束而被释放。
