# 12 Smart Pointers | 12 智能指针

## Why Basic Ownership Is Not Always Enough | 为什么基础所有权还不够

The basic ownership model is powerful, but real systems sometimes need heap indirection, shared ownership, interior mutability, or thread-safe shared state. Smart pointers exist to express those needs explicitly.

基础所有权模型已经很强大，但真实系统有时还需要堆上间接存储、共享所有权、内部可变性，或者线程安全的共享状态。智能指针正是为了显式表达这些需求而存在的。

## The Main Types | 主要类型

- `Box<T>` for heap allocation and indirection
- `Rc<T>` for shared ownership in single-threaded code
- `RefCell<T>` for runtime-checked interior mutability
- `Arc<T>` for shared ownership across threads
- `Mutex<T>` for synchronized mutable access

主要包括：

- `Box<T>`：堆分配与间接持有
- `Rc<T>`：单线程下的共享所有权
- `RefCell<T>`：运行时检查的内部可变性
- `Arc<T>`：跨线程共享所有权
- `Mutex<T>`：同步的可变访问

## The Real Question Is “What Problem Am I Solving?” | 真正的问题是“我在解决什么问题”

Do not memorize smart pointers as a list. Learn them as answers to distinct pressures:

- recursion and indirection
- multiple owners
- mutation through shared structure
- shared data across threads

不要把智能指针当成一份死记硬背的名单。应该把它们理解成对不同压力场景的回答：

- 递归与间接层
- 多个所有者
- 共享结构中的修改需求
- 跨线程共享数据

## `Box<T>` | `Box<T>`

`Box<T>` is often the first smart pointer learners meet. It gives you heap allocation and is especially useful in recursive structures where a type needs indirection to have a known size.

`Box<T>` 往往是学习者最先接触到的智能指针。它提供堆分配能力，尤其适合递归结构，因为递归类型往往需要一个间接层来让类型大小可确定。

## `Rc<T>` and `Arc<T>` | `Rc<T>` 与 `Arc<T>`

`Rc<T>` uses a single-threaded reference count. `Arc<T>` counts references atomically. Sharing an `Arc<T>` across threads also requires `T` to implement both `Send` and `Sync`.

`Rc<T>` 使用单线程引用计数。`Arc<T>` 通过原子操作维护引用计数。跨线程共享 `Arc<T>` 时，内部的 `T` 还须同时实现 `Send` 和 `Sync`。

Choosing between them is not only an API detail. It is a statement about your concurrency model.

在它们之间做选择，不只是 API 细节，也是你对并发模型做出的声明。

## `RefCell<T>` and Interior Mutability | `RefCell<T>` 与内部可变性

`RefCell<T>` allows mutation through an apparently immutable outer structure, but moves borrow checking from compile time to runtime.

`RefCell<T>` 允许你在表面上不可变的外壳之内进行修改，但代价是：借用检查的一部分从编译期转移到了运行时。

That is powerful, but it should be a deliberate choice rather than a reflexive escape hatch.

这当然很强大，但应该是一个经过思考的选择，而不是默认的逃生通道。

## `Mutex<T>` | `Mutex<T>`

`Mutex<T>` protects shared mutable state in concurrent code by ensuring that only one thread at a time can mutate the guarded data.

`Mutex<T>` 用于在并发代码中保护共享可变状态，它通过确保同一时间只有一个线程能修改被保护数据，来维持安全性。

However, `Mutex<T>` does not remove design complexity. It only makes one class of access discipline explicit.

不过，`Mutex<T>` 并不会自动消除设计复杂度，它只是把一类访问纪律显式化了。

## Key Terms | 术语对照

- indirection: accessing a value through another layer
- shared ownership: multiple handles to the same value
- interior mutability: mutating through an immutable outer reference
- synchronization: controlling access ordering
- heap allocation: storing data on the heap rather than purely on the stack

术语对照：

- indirection：通过间接层访问某个值
- shared ownership：多个句柄共同拥有同一份值
- interior mutability：通过不可变外壳进行内部修改
- synchronization：控制访问顺序的一种协调机制
- heap allocation：把数据放到堆上而不是纯栈上

## Worked Example | 示例讲解

```rust
use std::rc::Rc;

fn main() {
    let value = Rc::new(String::from("shared"));
    let a = Rc::clone(&value);
    let b = Rc::clone(&value);

    println!("{a}");
    println!("{b}");
}
```

This example shows that multiple owners can point to the same allocation, but only within a single-threaded setting.

这个例子展示了：多个所有者可以指向同一份分配数据，但这个共享模型只适用于单线程场景。

## When does each check run? | 这些检查何时发生？

Run `cargo test --doc chapter_12`. Predict which example fails to compile and which one encounters a borrow conflict at runtime.

运行 `cargo test --doc chapter_12`。先猜猜哪段代码会在编译时被拒绝，哪段会在运行时遇到借用冲突。

### Transferring ownership across threads | 跨线程转移所有权

The new thread needs a closure that implements `Send`. Capturing the `Rc` by value prevents this, so the compiler reports E0277.

新线程需要实现了 `Send` 的闭包。闭包按值捕获了 `Rc`，无法满足要求，编译器会报 E0277。

```compile_fail,E0277
use std::rc::Rc;

let text = Rc::new(String::from("shared"));
let handle = std::thread::spawn(move || text.len());
assert_eq!(handle.join().unwrap(), 6);
```

With `Arc<String>`, the child can read one handle while the parent keeps another.

使用 `Arc<String>` 时，子线程可以读取字符串，主线程仍持有自己的引用。

```rust
use std::sync::Arc;

let text = Arc::new(String::from("shared"));
let reader = Arc::clone(&text);
let handle = std::thread::spawn(move || reader.len());
assert_eq!(handle.join().unwrap(), text.len());
```

### Checking a borrow at runtime | 运行时检查借用

The next program compiles. While the read guard is alive, `borrow_mut()` would panic. Use `try_borrow_mut()` to handle the conflict as an error. When the guard leaves scope, a mutable borrow succeeds.

下面的程序可以编译。只读借用仍有效时，调用 `borrow_mut()` 会触发 panic。用 `try_borrow_mut()` 可以接收并处理错误。离开内层作用域后，只读借用结束，可变借用就能成功。

```rust
use std::cell::RefCell;

let count = RefCell::new(1);
{
    let reader = count.borrow();
    assert!(count.try_borrow_mut().is_err());
    assert_eq!(*reader, 1);
}
*count.try_borrow_mut().unwrap() += 1;
assert_eq!(*count.borrow(), 2);
```

## Common Mistakes | 常见错误

- reaching for `RefCell` too quickly
- mixing up `Rc` and `Arc`
- treating `Mutex` as a universal design fix

常见错误包括：

- 过快使用 `RefCell`
- 混淆 `Rc` 和 `Arc`
- 把 `Mutex` 当成万能设计补丁

## What Progress Looks Like | 什么算掌握了

You should be able to explain which ownership limitation a smart pointer is relaxing and what tradeoff that relaxation introduces.

你应该已经能解释：某种智能指针是在放宽哪一类所有权限制，以及这种放宽带来了什么代价或权衡。
