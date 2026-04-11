# 12 Solution Notes: Smart Pointers | 12 参考答案：智能指针

## Key Answers | 关键答案

- `Box<T>` supports heap allocation and recursive shapes
- `Rc<T>` supports shared ownership in single-threaded code
- `RefCell<T>` enables runtime-checked interior mutability
- `Arc<T>` supports thread-safe shared ownership

- `Box<T>` 用于堆分配和递归结构
- `Rc<T>` 用于单线程共享所有权
- `RefCell<T>` 提供运行时检查的内部可变性
- `Arc<T>` 用于线程安全的共享所有权

## What Matters Most | 最重要的理解点

Each smart pointer relaxes a different pressure in the ownership model. Learn the pressure, not just the type name.

每种智能指针都在放宽所有权模型中的一种特定压力。请理解“压力场景”，而不只是记类型名字。
