# Changes · 更新记录

[Course · 课程首页](README.md) · [Commit history · 提交历史](https://github.com/jialePi/rust-learning-project/commits/main/)

## 2026-12-26

### Task manager · 任务管理器

- The CLI and the library protect existing snapshots when the source history is missing. Explicitly deleting the last task can still save an empty list.
- 源历史缺失时，空清单不能覆盖已有快照。主动删除最后一项仍可正常保存。首次在无历史的情况下创建空快照，需要目标文件系统支持硬链接。
- See [chapter 16](docs/16-capstone.md#try-the-task-manager) for safe exports, ID reuse and concurrent writes. 第 16 章增加了独立目录演练和并发写入说明。

### Lessons · 课程

- Chapters 08 and 12 now check lifetime and shared-ownership examples as executable documentation. All eight examples handle a reader closing a pipe early.
- [生命周期](docs/08-lifetimes.md)和[智能指针](docs/12-smart-pointers.md)新增文档测试，分别演示编译期检查和运行时借用冲突。八个示例都能处理管道读取端提前关闭。

[Review the code changes · 查看代码差异](https://github.com/jialePi/rust-learning-project/compare/fe242674d3823cbaadf372f025895fe187e873cb...b4302011e6eba9e16f754913b09c843824c5c408)
