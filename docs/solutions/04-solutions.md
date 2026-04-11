# 04 Solution Notes: Structs, Enums, and `match` | 04 参考答案：结构体、枚举与 `match`

## Key Answers | 关键答案

- use `struct` to model an entity with fields
- use `enum` to model one value with several variants
- use `match` to cover the state space explicitly

- `struct` 适合表达“一个实体有哪些字段”
- `enum` 适合表达“一个值有哪些可能变体”
- `match` 适合显式覆盖状态空间

## What Matters Most | 最重要的理解点

Modeling quality shapes logic quality. Better types usually lead to simpler branches.

建模质量会直接影响逻辑质量。类型越清晰，分支逻辑往往越简单。
