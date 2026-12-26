use crate::TerminalText;
use std::io::{self, Write};

pub struct Lesson {
    pub id: &'static str,
    pub title: &'static str,
    pub title_en: &'static str,
    pub document: &'static str,
    pub level: &'static str,
    pub goal: &'static str,
    pub practice: &'static str,
}

pub fn all_lessons() -> Vec<Lesson> {
    vec![
        Lesson {
            id: "00",
            title_en: "Roadmap and Study Method",
            document: "docs/00-roadmap.md",
            title: "学习地图与方法",
            level: "入门",
            goal: "理解 Rust 学什么、为什么难、如何高效学。",
            practice: "阅读 README 和 docs/00-roadmap.md，制定 30 天计划。",
        },
        Lesson {
            id: "01",
            title_en: "Environment Setup and Your First Program",
            document: "docs/01-environment.md",
            title: "环境安装与第一个程序",
            level: "入门",
            goal: "学会 rustup、cargo、rustc 的基本使用。",
            practice: "运行 cargo run 和 cargo run --example 01_basics。",
        },
        Lesson {
            id: "02",
            title_en: "Basic Syntax",
            document: "docs/02-basics.md",
            title: "变量、标量、复合类型、控制流",
            level: "入门",
            goal: "掌握 Rust 基础语法和表达式风格。",
            practice: "修改 examples/01_basics.rs 中的流程控制逻辑。",
        },
        Lesson {
            id: "03",
            title_en: "Ownership, Borrowing, References, and Slices",
            document: "docs/03-ownership.md",
            title: "所有权、借用、引用、切片",
            level: "核心",
            goal: "真正理解 Rust 的内存安全模型。",
            practice: "找出移动、共享借用和可变借用发生的位置。",
        },
        Lesson {
            id: "04",
            title_en: "Structs, Enums, and Pattern Matching",
            document: "docs/04-structs-enums-match.md",
            title: "结构体、枚举、模式匹配",
            level: "核心",
            goal: "构建类型建模能力。",
            practice: "扩展 examples/03_structs_enums.rs，新增一个消息类型。",
        },
        Lesson {
            id: "05",
            title_en: "Modules, Packages, Crates, and use",
            document: "docs/05-modules-crates.md",
            title: "模块、包、crate、use",
            level: "入门",
            goal: "学会组织工程结构。",
            practice: "为项目新增一个 `utils` 模块。",
        },
        Lesson {
            id: "06",
            title_en: "Error Handling",
            document: "docs/06-error-handling.md",
            title: "错误处理 Result、Option、? 操作符",
            level: "进阶",
            goal: "形成 Rust 式错误处理习惯。",
            practice: "运行 examples/04_error_handling.rs 并增加一个自定义错误场景。",
        },
        Lesson {
            id: "07",
            title_en: "Generics and Traits",
            document: "docs/07-generics-traits.md",
            title: "泛型、trait、trait bounds",
            level: "进阶",
            goal: "学会写可复用抽象。",
            practice: "运行 examples/05_generics_traits.rs 并增加新的 trait 实现。",
        },
        Lesson {
            id: "08",
            title_en: "Lifetimes",
            document: "docs/08-lifetimes.md",
            title: "生命周期",
            level: "进阶",
            goal: "理解借用检查器背后的约束。",
            practice: "手写 `longest` 函数并解释为何需要生命周期标注。",
        },
        Lesson {
            id: "09",
            title_en: "Collections and Strings",
            document: "docs/09-collections.md",
            title: "集合、字符串、HashMap",
            level: "进阶",
            goal: "掌握常用标准库容器。",
            practice: "先预测 Rust rust 的两种计数，再解释为什么小写转换后的键使用 String。",
        },
        Lesson {
            id: "10",
            title_en: "Iterators and Closures",
            document: "docs/10-iterators-closures.md",
            title: "迭代器、闭包、函数式风格",
            level: "进阶",
            goal: "写出更简洁的数据处理逻辑。",
            practice: "把 for 循环重构为 iterator chain。",
        },
        Lesson {
            id: "11",
            title_en: "Testing and Tooling",
            document: "docs/11-testing-tooling.md",
            title: "测试、文档、clippy、fmt",
            level: "进阶",
            goal: "建立工程化质量习惯。",
            practice: "为一个 example 中的辅助函数补测试。",
        },
        Lesson {
            id: "12",
            title_en: "Smart Pointers",
            document: "docs/12-smart-pointers.md",
            title: "智能指针 Box、Rc、RefCell",
            level: "高级",
            goal: "理解堆分配、共享所有权和内部可变性。",
            practice: "手写一个简化版树结构。",
        },
        Lesson {
            id: "13",
            title_en: "Concurrency",
            document: "docs/13-concurrency.md",
            title: "并发 thread、channel、Arc、Mutex",
            level: "高级",
            goal: "掌握安全并发模型。",
            practice: "调整工作线程数并核对共享计数器的最终值。",
        },
        Lesson {
            id: "14",
            title_en: "Async",
            document: "docs/14-async.md",
            title: "异步 async/await 基础",
            level: "高级",
            goal: "理解 Future 与 async 语法。",
            practice: "对比三种 Future，解释哪一个会收到唤醒并再次轮询。",
        },
        Lesson {
            id: "15",
            title_en: "Engineering Practice and Ecosystem",
            document: "docs/15-ecosystem.md",
            title: "项目工程化与生态",
            level: "高级",
            goal: "认识 serde、tokio、axum、sqlx、tracing 等常见生态。",
            practice: "设计一个你自己的 CLI / Web / 爬虫 / 工具项目。",
        },
        Lesson {
            id: "16",
            title_en: "Capstone Project",
            document: "docs/16-capstone.md",
            title: "毕业实战与深入源码",
            level: "精通",
            goal: "完成完整作品并开始形成自己的 Rust 工程观。",
            practice: "实现 README 中的 3 个毕业项目之一。",
        },
        Lesson {
            id: "17",
            title_en: "Rust Terminology and Bilingual Glossary",
            document: "docs/17-rust-terminology.md",
            title: "Rust 术语与双语词汇表",
            level: "辅助",
            goal: "建立稳定、精确的 Rust 中英术语映射。",
            practice: "复习术语并尝试用自己的话解释 10 个核心概念。",
        },
        Lesson {
            id: "18",
            title_en: "Common Compiler Errors and How to Read Them",
            document: "docs/18-common-compiler-errors.md",
            title: "常见编译器报错与阅读方法",
            level: "辅助",
            goal: "学会把编译器错误当成结构化反馈来阅读。",
            practice: "挑 3 条常见错误，写出原因、修复思路和心智模型。",
        },
    ]
}

/// Write the chapter index, propagating any error from the destination.
pub fn write_list(mut out: impl Write) -> io::Result<()> {
    writeln!(out, "Chapters · 章节列表")?;
    writeln!(out, "========")?;
    for lesson in all_lessons() {
        writeln!(
            out,
            "{} | {} | {} · {} | {}",
            lesson.id, lesson.level, lesson.title_en, lesson.title, lesson.goal
        )?;
    }
    Ok(())
}

/// Write one chapter summary. An unknown ID returns `InvalidInput` before any output.
pub fn write_lesson(id: &str, mut out: impl Write) -> io::Result<()> {
    let number = format!("{id:0>2}");
    let lesson = all_lessons()
        .into_iter()
        .find(|lesson| !id.is_empty() && lesson.id == number)
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("Unknown chapter · 未找到章节 {} (00–18)", TerminalText(id)),
            )
        })?;

    writeln!(
        out,
        "{} | {} · {}",
        lesson.id, lesson.title_en, lesson.title
    )?;
    writeln!(out, "Level · 级别  {}", lesson.level)?;
    writeln!(out, "Goal · 目标  {}", lesson.goal)?;
    writeln!(out, "Practice · 练习  {}", lesson.practice)?;
    writeln!(out, "Read · 文档  {}", lesson.document)?;
    if ("01"..="16").contains(&lesson.id) {
        writeln!(out, "Try · 动手  docs/exercises/{}-exercises.md", lesson.id)?;
        writeln!(
            out,
            "Review · 对照  docs/solutions/{}-solutions.md",
            lesson.id
        )?;
    }
    let command = match lesson.id {
        "01" => "cargo run --example 01_basics",
        "02" => "cargo run --example 01_basics -- 10",
        "03" => "cargo run --example 02_ownership -- 学习",
        "04" => "cargo run --example 03_structs_enums",
        "06" => "cargo run --example 04_error_handling -- bad-42 9 -24",
        "07" => "cargo run --example 05_generics_traits",
        "08" => "cargo test --doc chapter_08",
        "09" => "cargo run --example 06_collections_iterators -- Rust rust",
        "10" => "cargo run --example 06_collections_iterators",
        "11" => "cargo test --all-targets",
        "12" => "cargo test --doc chapter_12",
        "13" => "cargo run --example 07_concurrency",
        "14" => "cargo run --example 08_async_intro -- --wake",
        "16" => "cargo run --bin capstone_task_manager -- help",
        _ => "cargo check --all-targets",
    };
    writeln!(out, "Run · 运行  {command}")?;
    if lesson.id == "11" {
        writeln!(out, "Chapter examples · 章节示例  cargo test --doc")?;
    }

    let challenge = match lesson.id {
        "02" => Some("level_01"),
        "03" => Some("level_02"),
        "06" => Some("level_03"),
        "09" | "10" => Some("level_04"),
        "16" => Some("level_05"),
        _ => None,
    };
    if let Some(level) = challenge {
        writeln!(out, "Challenge · 闯关  exercises/README.md")?;
        writeln!(
            out,
            "Check your code · 自测  cargo test --manifest-path exercises/Cargo.toml --test {level}"
        )?;
    }
    Ok(())
}

/// Write all learning goals and exercises in chapter order.
pub fn write_roadmap(mut out: impl Write) -> io::Result<()> {
    writeln!(out, "Roadmap · 学习路线总览")?;
    writeln!(out, "============")?;
    for lesson in all_lessons() {
        writeln!(
            out,
            "[{}] {} · {} ({})\n  {}\n  目标  {}\n  练习  {}",
            lesson.id,
            lesson.title_en,
            lesson.title,
            lesson.level,
            lesson.document,
            lesson.goal,
            lesson.practice
        )?;
    }
    Ok(())
}

// Keep the original convenience functions for users of the library.
// The CLI uses the fallible writer functions so it can set an exit status.
fn report_write_error(result: io::Result<()>) {
    if let Err(error) = result {
        if error.kind() != io::ErrorKind::BrokenPipe {
            let _ = writeln!(io::stderr(), "{error}");
        }
    }
}

pub fn print_list() {
    report_write_error(write_list(io::stdout().lock()));
}

pub fn print_lesson(id: &str) -> Result<(), String> {
    write_lesson(id, io::stdout().lock()).map_err(|error| error.to_string())
}

pub fn print_roadmap() {
    report_write_error(write_roadmap(io::stdout().lock()));
}
