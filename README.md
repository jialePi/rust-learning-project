# Rust 学习项目：从入门到精通

这是一个面向中文学习者的 Rust 系统学习项目。它不是单纯的笔记仓库，而是一个“文档 + 可运行代码 + 练习路线 + 毕业项目”的完整学习脚手架。

## 你会学到什么

这个项目覆盖以下路径：

1. 入门阶段
   - 安装 Rust、使用 `cargo`
   - 变量、函数、控制流、基本类型
   - 所有权、借用、引用、切片
   - 结构体、枚举、模式匹配
   - 模块和工程组织
2. 进阶阶段
   - `Option` / `Result`
   - 错误处理与 `?`
   - 泛型、trait、生命周期
   - 集合、字符串、迭代器、闭包
   - 测试、文档、格式化、静态检查
3. 高级阶段
   - 智能指针与内部可变性
   - 并发与共享状态
   - 异步 `async/await`
   - Rust 工程化与常见生态
4. 精通阶段
   - 做完整项目
   - 理解性能、抽象、可维护性
   - 阅读库源码、形成自己的代码风格

## 项目结构

```text
rust_learning_project/
├─ docs/                    # 章节文档
│  ├─ exercises/            # 每章练习题
│  └─ solutions/            # 每章参考答案
├─ exercises/               # 代码闯关目录
├─ examples/                # 可运行示例
├─ src/
│  ├─ bin/                  # 毕业项目可执行程序
│  ├─ capstone/             # 毕业项目核心模块
│  ├─ fundamentals.rs       # 入门可测试函数
│  ├─ intermediate.rs       # 进阶可测试函数
│  ├─ lib.rs                # 库入口
│  ├─ main.rs               # 学习导航入口
│  └─ lessons.rs            # 章节索引
├─ tests/                   # 自动测试
├─ Cargo.toml
└─ README.md
```

## 如何使用

### 1. 查看学习路线

```bash
cargo run
```

### 2. 查看全部章节

```bash
cargo run -- list
```

### 3. 查看某一章概要

```bash
cargo run -- show 03
```

### 4. 运行示例

```bash
cargo run --example 01_basics
cargo run --example 02_ownership
cargo run --example 03_structs_enums
cargo run --example 04_error_handling
cargo run --example 05_generics_traits
cargo run --example 06_collections_iterators
cargo run --example 07_concurrency
cargo run --example 08_async_intro
cargo test
cargo run --bin capstone_task_manager -- help
```

## 新增内容

### 1. 每章配套练习题和参考答案

- 练习题目录: [docs/exercises](C:\Users\Pokel\Documents\codex\rust_learning_project\docs\exercises)
- 参考答案目录: [docs/solutions](C:\Users\Pokel\Documents\codex\rust_learning_project\docs\solutions)

### 2. `exercises/` 实战闯关目录

- 闯关入口: [exercises/README.md](C:\Users\Pokel\Documents\codex\rust_learning_project\exercises\README.md)
- 每关都带 `starter.rs`，适合你亲手补完
- 每关也新增了 `solution.rs`，适合做完后对照标准实现

### 3. `tests/` 自动测试

- 集成测试文件: [tests/integration_tests.rs](C:\Users\Pokel\Documents\codex\rust_learning_project\tests\integration_tests.rs)
- 覆盖基础函数、进阶函数和毕业项目核心逻辑

### 4. 真正的毕业项目实战源码

项目名称：命令行任务管理器

- 核心模块: [src/capstone/task_tracker.rs](C:\Users\Pokel\Documents\codex\rust_learning_project\src\capstone\task_tracker.rs)
- 可执行程序: [src/bin/capstone_task_manager.rs](C:\Users\Pokel\Documents\codex\rust_learning_project\src\bin\capstone_task_manager.rs)

支持能力：

- 添加任务
- 列出任务
- 搜索任务
- 完成任务
- 删除任务
- 统计任务
- 设置优先级
- 设置截止日期
- 导出 JSON
- 自动保存到 `data/tasks.db`

## 30 天计划

- 学习计划: [docs/30-day-plan.md](C:\Users\Pokel\Documents\codex\rust_learning_project\docs\30-day-plan.md)
- 每日打卡表: [docs/daily-checklist.md](C:\Users\Pokel\Documents\codex\rust_learning_project\docs\daily-checklist.md)

## 推荐学习顺序

### 第 1 周：建立 Rust 基础认知

- 阅读 `docs/00-roadmap.md`
- 学 `01` 到 `04`
- 把 `01_basics` 和 `02_ownership` 里的代码全部自己敲一遍

### 第 2 周：开始像 Rust 程序员一样思考

- 学 `05` 到 `08`
- 熟悉 `Option` / `Result`
- 反复练生命周期和 trait

### 第 3 周：工程能力提升

- 学 `09` 到 `11`
- 开始自己写小模块
- 为代码补测试

### 第 4 周：进阶与实战

- 学 `12` 到 `16`
- 选择一个毕业项目完成
- 做一次重构和一次文档整理

## 学习方法建议

### 不要只看

Rust 是“理解了概念，不代表写得出来”的语言。每一章至少做三件事：

1. 阅读文档
2. 运行示例
3. 自己改一遍

### 所有权是第一道坎

如果你在第 3 章卡住，这是正常的。Rust 最核心的门槛不是语法，而是所有权与借用模型。这里值得反复练习。

### 把错误当朋友

Rust 编译器报错很多，但它通常是在保护你。建议你认真读错误信息，并尝试自己解释报错原因。

## 毕业项目建议

### 项目 1：命令行任务管理器

能力覆盖：

- 结构体与枚举建模
- 文件读写
- `Result` 错误处理
- 模块拆分
- 单元测试

### 项目 2：多线程日志分析器

能力覆盖：

- 字符串解析
- `HashMap`
- 迭代器
- 多线程
- `Arc<Mutex<T>>`

### 项目 3：迷你异步爬虫或 API 客户端

能力覆盖：

- `async/await`
- trait 抽象
- 工程结构设计
- 错误封装

## 进阶建议

当你完成本项目后，可以继续：

- 用 `serde` 处理序列化
- 用 `tokio` 进入真实异步开发
- 用 `axum` 或 `actix-web` 写 Web 服务
- 用 `sqlx` 或 `diesel` 连接数据库
- 阅读 `std`、`tokio`、`serde` 的部分源码

## 每日最小行动

如果你时间不多，可以执行这个最小闭环：

1. 学 1 个章节
2. 跑 1 个 example
3. 改 1 处代码
4. 写 3 句总结

只要你持续 30 天，Rust 会从“很难”变成“很有手感”。
