# 16 Capstone Project | 16 毕业实战项目

## Integration Is the Final Lesson | 整合能力才是最后一课

The capstone is where Rust knowledge becomes engineering practice. It is not about showing off how many features you can fit into one repository. It is about building something coherent, readable, and complete.

毕业项目是 Rust 知识转化为工程实践的地方。它不是比谁能在一个仓库里塞进更多功能，而是看你能否做出一个结构连贯、可读、完整的项目。

## What a Good Capstone Demonstrates | 一个好的毕业项目应该体现什么

A strong project demonstrates:

- clear data modeling
- sensible module boundaries
- explicit error handling
- tests for important behavior
- usable documentation

一个好的项目通常应该体现：

- 清晰的数据建模
- 合理的模块边界
- 显式的错误处理
- 对关键行为的测试
- 可用的文档说明

## Keep the Scope Honest | 保持范围诚实可控

Overscoping is one of the biggest capstone risks. A smaller finished project teaches more than a larger abandoned one.

范围失控是毕业项目里最常见的风险之一。一个更小但真正完成的项目，往往比一个更大但半途而废的项目更有学习价值。

## Design Before Implementation | 先设计，再实现

Before writing code, define:

- what problem the project solves
- what the main data structures are
- what the module boundaries should be
- what the minimal viable version includes

在真正写代码之前，先定义清楚：

- 项目在解决什么问题
- 核心数据结构是什么
- 模块边界如何划分
- 最小可用版本包含哪些内容

## A Good Capstone Process | 一个更合理的毕业项目过程

A healthy project flow is usually:

1. define the problem
2. pick the smallest useful version
3. model the core data
4. split responsibilities into modules
5. implement the happy path
6. add tests and error handling
7. improve documentation and polish

一个更健康的项目推进过程通常是：

1. 定义问题
2. 选出最小可用版本
3. 建模核心数据
4. 按职责拆模块
5. 先实现主流程
6. 再补测试和错误处理
7. 最后补文档与整理

## What Completion Really Means | 什么叫真正完成

A project is not complete just because the happy path runs once. Completion means someone else can understand it, run it, and see that the internal structure makes sense.

一个项目不是“主流程跑通一次”就算完成。真正的完成意味着：别人可以理解它、运行它，并且看得出内部结构是讲得通的。

## Key Terms | 术语对照

- MVP: minimum viable product
- capstone: a culminating integrative project
- module boundary: a separation between responsibilities
- deliverable: something concrete you can hand over
- polish: improvements that make the project more usable and understandable

术语对照：

- MVP：最小可用产品
- capstone：用于整合能力的收尾项目
- module boundary：职责之间的边界
- deliverable：可以明确交付的成果
- polish：让项目更可用、更易理解的整理与打磨

## Common Mistakes | 常见错误

- choosing a scope that is too large
- adding features before stabilizing the core model
- postponing documentation until motivation is gone

常见错误包括：

- 选题范围过大
- 核心模型还没稳定，就不断往上堆功能
- 一直拖着不写文档，最后也没精力补齐

## What You Should Gain | 做完之后你应该得到什么

By the end, you should feel that Rust is no longer a list of chapters. It has become a tool you can use to build a real, structured program.

完成之后，你应该会感觉：Rust 不再是一串章节标题，而已经变成你可以拿来构建真实、结构化程序的工具。

## Try the task manager

### 运行任务管理器

Start in the repository root with a POSIX shell. The binary stores tasks under the current working directory, so this example uses an empty temporary directory. The first ID there is 1. The absolute manifest path lets Cargo find the project from that directory and run the current build even if you set `CARGO_TARGET_DIR`.

在仓库根目录用兼容 POSIX 的终端执行。程序在当前目录下保存数据。下例进入空的临时目录，第一条任务的 ID 为 1，不会改动仓库中的示例数据。通过 `Cargo.toml` 的绝对路径，Cargo 可以在临时目录中找到项目。即使你设置了 `CARGO_TARGET_DIR`，它也能运行最新构建的程序。

```sh
(
  set -e
  manifest="$PWD/Cargo.toml"
  work=$(mktemp -d) || exit 1
  cd "$work" || exit 1
  run_task_manager() {
    cargo run --quiet --manifest-path "$manifest" --bin capstone_task_manager -- "$@"
  }
  run_task_manager add "Learn Rust" --priority high --due 2028-02-29
  run_task_manager list
  run_task_manager search rust
  run_task_manager done 1
  run_task_manager stats
  run_task_manager export-json
  cat data/tasks.json
  run_task_manager remove 1
  run_task_manager list
)
```

After `done 1`, look for `Completed: 1` and `High priority pending: 0`. After `remove 1`, expect `No tasks found`. The default export is a snapshot of the tasks at export time.

执行 `done 1` 后，统计应显示 `Completed: 1` 和 `High priority pending: 0`。执行 `remove 1` 后，列表应显示 `No tasks found`。默认导出文件保留导出时的任务快照。

### Data and errors · 数据与错误处理

- Task rows in `data/tasks.db` use tabs between fields. A line containing only tabs is a malformed row. Titles may contain spaces, but no tabs or line breaks, even at the ends. Use `add -- "--example"` for a title starting with `--`.
- A missing database starts an empty list. An existing database must be a regular file. The CLI can read a link to a regular file, but refuses to save through the link. Devices, named pipes and broken links cause a load error before export.
- Use a valid calendar date from year 0001 through 9999 in `YYYY-MM-DD` format. Try `2026-02-29` and check the exit status with `echo $?`.
- `export-json` defaults to `data/tasks.json` and can update a snapshot after you remove the last task. If the database is missing, empty or contains only blank lines, use a new export path. This protects previous backups if the database was accidentally truncated. The CLI never exports over its database or write lock.
- On failure, read the message on standard error. If the database has an invalid record, back up the file before editing it. Run `cargo test --test capstone` from the repository root to check these cases in temporary directories.

- `data/tasks.db` 中的任务记录用制表符分隔各字段。只有制表符的行属于无效记录。标题可以包含空格，不能包含制表符或换行符，首尾也一样。以 `--` 开头的标题可用 `add -- "--example"`。
- 数据库不存在时从空列表开始。已有数据库须为普通文件。程序能读取指向普通文件的符号链接，但拒绝通过该链接保存。遇到设备文件、命名管道或失效链接时，加载会报错，导出不会覆盖旧备份。
- 日期格式为 `YYYY-MM-DD`，使用 0001 至 9999 年间真实存在的日期。试着输入 `2026-02-29`，再用 `echo $?` 查看退出状态。
- `export-json` 默认写入 `data/tasks.json`，用 `remove` 删除最后一项后仍能更新快照。数据库缺失、文件为空或只有空白行时，请导出到新文件，以免意外截断数据库后又丢失旧备份。程序会阻止导出到任务数据库或写锁文件。
- 操作失败时查看标准错误输出。遇到无效记录时，先备份数据库再修正。在仓库根目录执行 `cargo test --test capstone`，可在临时目录复测这些情况。

### Searching a substring · 搜索标题片段

Insert `run_task_manager add "ΟΣ"` and then `run_task_manager search Σ` before the final `)` in the walkthrough. Lowercasing the whole word produces `ος`, while lowercasing the last letter on its own produces `σ`. The search compares both forms as `σ` and keeps the original spelling for display and export.

在上面示例最后一个 `)` 之前依次插入 `run_task_manager add "ΟΣ"` 和 `run_task_manager search Σ`。整个词转为小写会得到 `ος`，单独把最后一个字母转为小写会得到 `σ`。搜索时程序把这两种写法都当作 `σ` 来比较，显示和导出时保留原标题。

### Task IDs after deletion · 删除任务后的编号

Try inserting `run_task_manager add "Review borrowing"` just before the final `)` in the walkthrough. It gets ID 2. Repeating `done 1` or `remove 1` now reports a missing task and leaves task 2 untouched.

试着在上面示例最后一个 `)` 之前插入 `run_task_manager add "Review borrowing"`。它会得到编号 2。此时重复执行 `done 1` 或 `remove 1` 会提示找不到原任务，编号 2 的任务保持不变。

When the highest assigned ID has been deleted, the first line of `tasks.db` stores `#last-id`, a tab and that number. The next addition puts the new highest ID in a task row, so the extra line disappears. JSON exports contain only tasks.

删除已分配的最大编号后，`tasks.db` 首行会保存 `#last-id`、一个制表符和该编号。下次添加时，新任务行已包含新的最大编号，这一行就会消失。JSON 导出只包含任务。

The current CLI reads older files using the largest ID still present. IDs deleted before the upgrade cannot be recovered. Older CLIs reject files with the extra line, so use the current CLI for every writer sharing this database.

新版程序读取旧文件时，从文件里仍保留的最大编号接着分配。升级前已经删掉的编号无法追溯。旧版程序会拒绝带有编号标记的文件，共用同一数据库时请统一使用新版程序。

### Concurrent writers · 并发写入

Try `add "notes" --due 2025-02-29`. The CLI reports an invalid date before opening the database or waiting for another writer. In contrast, `remove 99` is valid input. The CLI must acquire the lock and load the latest list to find out whether task 99 exists.

试试 `add "notes" --due 2025-02-29`。程序会先提示日期无效，不用打开数据库或等待其他写入进程。再看 `remove 99`，它的参数合法，程序需要先取得写锁并读取最新列表，才能判断任务 99 是否存在。

Two processes can both load the same task list. If each appends a task and replaces the file, the second save can silently discard the first addition. The CLI uses `File::create_new` to claim `data/tasks.db.lock` **before reading** for `add`, `done`, `remove` and `export-json`. Only one writer can claim the file. The `Drop` implementation releases it on success or error. Other writers wait for up to two seconds and then report a failure. Readers can still inspect the last saved snapshot.

两个进程可能读到同一份任务列表。如果各自追加一项再覆盖文件，后保存的进程就会悄悄丢掉先保存的修改。CLI 执行 `add`、`done`、`remove` 和 `export-json` 时，先用 `File::create_new` 独占创建 `data/tasks.db.lock`，再读取数据库。成功或出错返回时，`Drop` 负责释放写锁。其他写入进程最多等待两秒，超时会明确报错。读取命令仍可查看上一次保存的内容。

A forced termination may leave the lock behind. Retry first. Only remove a leftover lock after confirming that no writer is running. This convention coordinates CLI processes in one working directory. Other editors and direct library callers must coordinate their own writes.

强制终止进程可能留下锁文件。先重试，确认没有任何写入进程运行后才可清理残留锁文件。这一约定协调同一工作目录中的 CLI 进程。外部编辑器和直接调用库的程序需要自行协调写入。

```sh
cargo test --test capstone concurrent_adds
```

### Saving and printing · 保存与输出

Text pasted into a title can include a backspace or an escape character. The `TerminalText` wrapper implements `Display` to show these as visible sequences such as `\u{8}` and `\u{1b}`. Searching still uses the original title. JSON has its own escaping rules.

粘贴的标题可能包含退格或转义字符。`TerminalText` 包装类型实现了 `Display`，在终端中将它们显示为 `\u{8}` 和 `\u{1b}`。搜索时仍使用原始标题，导出时按 JSON 的规则转义。

The program writes and syncs a temporary file in the destination directory. A short independent name lets you use long backup names. If a temporary name is taken, the program tries another without deleting the existing file. If all 64 candidates are unavailable, the previous snapshot stays in place.

保存数据库或导出 JSON 时，程序先在目标目录中写入临时文件并同步。临时文件使用独立的短名称，长备份名也能使用。遇到同名文件会换一个名称重试，保留原文件。若 64 个候选名称都不可用，原快照保持不变。

Database saves and exports with a task history use a rename. For a new manager or a missing or blank database, `export_json_to_path` uses a hard link to claim a new destination atomically, then removes the temporary name. This protects a backup created by another writer during the export. If the filesystem lacks hard link support, choose a directory on a filesystem that supports it for this first empty export.

保存数据库或导出有任务历史的快照时，程序用重命名完成写入。新建管理器或从缺失、空白的数据库加载后，`export_json_to_path` 通过硬链接一次性创建目标文件，再清理临时文件名。即使另一进程在导出期间创建了备份，该备份也会保留。首次导出这类空快照时，请选择支持硬链接的文件系统。

The CLI releases the lock before printing, so a slow reader cannot block the next writer. If a pipe reader closes early, the command exits normally. Other output failures make read-only commands fail. Once a change or export is on disk, the CLI keeps its success status and warns on standard error if it cannot print the confirmation. Check the list or the exported file before retrying.

CLI 在输出前释放写锁，慢速读取不会阻塞下一次保存。管道的读取端提前关闭时，命令正常退出。其他输出错误会使只读命令失败。任务变更或导出已经写入磁盘后，若确认信息输出失败，程序仍返回成功，并在标准错误中发出警告。重试前请先查看任务列表或导出文件。
