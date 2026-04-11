# 05 Exercises: Modules and Project Structure | 05 练习：模块与项目结构

## Learning Goal | 练习目标

These tasks help you move from single-file code to organized code.

这些练习帮助你从“单文件代码”进入“有组织的代码”。

## Core Tasks | 核心任务

1. Explain `package`, `crate`, and `module` in practical terms.
2. Move one function from a file into a new module.
3. Use `use` to simplify a module path.

1. 用实用语言解释 `package`、`crate` 和 `module`。
2. 把一个文件中的函数拆到新模块中。
3. 使用 `use` 简化模块路径。

## Stretch Task | 挑战题

Design a directory structure for a medium-sized Rust exercise project.

为一个中型 Rust 练习项目设计目录结构。

## Hints | 提示

- split by responsibility, not by file count
- keep internal details private unless they truly belong in the public API
- prefer clarity over deep hierarchies

提示：

- 按职责拆分，而不是为了多文件而多文件
- 除非真要成为公共接口，否则优先保持私有
- 优先追求清晰，而不是过深层级
