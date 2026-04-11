# 05 Modules, Packages, Crates, and `use` | 05 模块、包、Crate 与 `use`

## Why Organization Matters | 为什么组织结构重要

As your Rust code grows beyond one file, organization becomes part of correctness. Clear structure makes it easier to reason about responsibilities, boundaries, reuse, and visibility.

当 Rust 代码不再只有一个文件时，组织结构本身就开始影响正确性。清晰的结构会让你更容易理解职责边界、复用关系和可见性设计。

Good organization is not cosmetic. It directly affects maintainability and how quickly you can understand or modify a codebase.

好的组织结构并不是“为了看起来专业”，它会直接影响代码是否容易维护，以及你能否快速理解和修改项目。

## Package, Crate, and Module | Package、Crate 与 Module

A package is the Cargo-level project described by `Cargo.toml`. A crate is a compilation unit. A module is a namespace and organization unit inside code.

package 是 Cargo 层面的项目，由 `Cargo.toml` 描述。crate 是编译单元。module 是代码内部的命名空间与组织单元。

You do not need a perfect theoretical model on day one, but you do need a practical one:

- package is the project
- crate is what gets compiled
- module is how code is grouped

第一天并不需要对这些概念有百分之百理论化的掌握，但你至少应该有一个实用理解：

- package 是项目
- crate 是被编译的单元
- module 是组织代码的方式

## Binary Crates and Library Crates | 二进制 Crate 与库 Crate

`src/main.rs` defines a binary crate. `src/lib.rs` defines a library crate. One package can contain both.

`src/main.rs` 定义二进制 crate，`src/lib.rs` 定义库 crate。一个 package 可以同时拥有两者。

This is a very useful pattern: keep reusable logic in the library crate and put executable entry points in `main.rs` or `src/bin/`.

这是一种非常实用的模式：把可复用逻辑放在库 crate 里，把程序入口放在 `main.rs` 或 `src/bin/` 里。

## `mod`, `pub`, and `use` | `mod`、`pub` 与 `use`

`mod` declares a module. `pub` controls visibility. `use` brings a path into scope for convenience and readability.

`mod` 用来声明模块，`pub` 控制可见性，`use` 用来把路径引入当前作用域以提升可读性和使用便利性。

These keywords are not just syntax. They help you answer architectural questions:

- what belongs together
- what should stay private
- what should be exposed as part of the public API

这些关键字并不仅仅是语法，它们在帮助你回答架构问题：

- 哪些代码应该放在一起
- 哪些内容应该保持私有
- 哪些内容应该暴露成公共接口

## Design Modules by Responsibility | 按职责设计模块

One of the most useful habits is to group code by responsibility rather than by accidental chronology.

最有价值的习惯之一，是按“职责”组织模块，而不是按“今天刚好写了什么”组织。

For example, if one module parses input, another stores state, and another executes business rules, that usually creates clearer boundaries than splitting files arbitrarily.

例如，一个模块负责解析输入，一个模块负责存储状态，一个模块负责执行业务逻辑，这通常会比随意拆文件更容易形成清晰边界。

## Public APIs Should Be Smaller Than Internal Detail | 公共 API 应该比内部细节更小

Beginners often make everything `pub`. That works temporarily, but it weakens design. A stronger habit is to expose as little as you need and keep implementation details private.

初学者很容易把所有内容都写成 `pub`。短期看这似乎更省事，但它会削弱设计。更好的习惯是：只暴露必要内容，把实现细节尽量留在内部。

This makes refactoring safer because you are not promising too much to the outside world.

这样做的好处是：重构时更安全，因为你没有对外部承诺过多细节。

## Key Terms | 术语对照

- package: a Cargo project
- crate: a compilation unit
- module: an internal namespace boundary
- visibility: who is allowed to access an item
- public API: the surface intentionally exposed to callers

术语对照：

- package：Cargo 项目
- crate：编译单元
- module：内部命名空间边界
- visibility：谁可以访问某个条目
- public API：刻意暴露给调用方的接口表面

## Worked Example | 示例讲解

Imagine a small calculator project:

```text
src/
├─ main.rs
├─ lib.rs
└─ math/
   ├─ mod.rs
   ├─ add.rs
   └─ stats.rs
```

假设你有一个小型计算器项目：

```text
src/
├─ main.rs
├─ lib.rs
└─ math/
   ├─ mod.rs
   ├─ add.rs
   └─ stats.rs
```

Here, the layout communicates that math-related logic belongs together, while the executable entry stays separate from reusable code.

这里的结构表达了：与数学相关的逻辑应该被放在一起，而可执行入口应与可复用代码分离。

## Common Compiler Errors | 常见编译器报错

### unresolved import

You imported a path that does not exist or is not visible from the current scope.

你导入了一个不存在的路径，或者这个路径在当前作用域里不可见。

### function ... is private

The item exists, but visibility rules prevent external access.

这个条目确实存在，但可见性规则禁止外部访问。

### file not found for module

Rust expected a module file or directory structure that does not match your declaration.

Rust 期待的模块文件或目录结构，与当前声明不匹配。

## Common Mistakes | 常见错误

- confusing file layout with good architecture
- making everything public
- using modules only because the project is “getting bigger,” without a clear responsibility split
- overcomplicating the hierarchy too early

常见错误包括：

- 把“文件变多”误认为“架构变好”
- 把所有内容都暴露成公共接口
- 只是因为项目变大了就拆模块，却没有清晰职责边界
- 过早把层级设计得非常复杂

## What Success Looks Like Here | 这一章学会的标志

You should be able to explain what a package, crate, and module are in practical terms, split a small project into multiple files, and choose what should or should not be public.

你应该已经能用实用语言解释 package、crate 和 module 的区别，能把一个小项目拆成多个文件，并能判断哪些内容应该公开、哪些不应该公开。

At that point, Rust starts feeling less like isolated syntax and more like a serious project language.

到了这一步，Rust 就会开始越来越像一门真正用于项目构建的语言，而不只是若干零散语法点。
