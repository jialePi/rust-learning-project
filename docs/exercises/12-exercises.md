# 12 Exercises: Smart Pointers | 12 练习：智能指针

## Learning Goal | 练习目标

These tasks help you connect each smart pointer with the ownership pressure it solves.

这些练习帮助你把每种智能指针与它所解决的所有权压力场景对应起来。

## Core Tasks | 核心任务

1. Explain a typical use of `Box<T>`.
2. Explain why `Rc<T>` is not suitable for multi-threading.
3. Explain what interior mutability means in the context of `RefCell<T>`.

1. 解释 `Box<T>` 的典型用途。
2. 解释为什么 `Rc<T>` 不适合多线程。
3. 解释 `RefCell<T>` 中“内部可变性”的含义。

## Stretch Task | 挑战题

Design a tree node and explain why it may need `Rc<RefCell<T>>`.

设计一个树节点结构，并解释为什么它可能需要 `Rc<RefCell<T>>`。

## Hints | 提示

- ask what ordinary ownership rule is getting in the way
- shared ownership and mutation are separate concerns
- every relaxation introduces a tradeoff

提示：

- 先问：是哪条普通所有权规则挡住了你
- 共享所有权和可变性是两个不同问题
- 每一次放宽限制都会带来代价
