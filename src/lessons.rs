pub struct Lesson {
    pub id: &'static str,
    pub title: &'static str,
    pub level: &'static str,
    pub goal: &'static str,
    pub practice: &'static str,
}

pub fn all_lessons() -> Vec<Lesson> {
    vec![
        Lesson {
            id: "00",
            title: "学习地图与方法",
            level: "入门",
            goal: "理解 Rust 学什么、为什么难、如何高效学。",
            practice: "阅读 README 和 docs/00-roadmap.md，制定 30 天计划。",
        },
        Lesson {
            id: "01",
            title: "环境安装与第一个程序",
            level: "入门",
            goal: "学会 rustup、cargo、rustc 的基本使用。",
            practice: "运行 cargo run 和 cargo run --example 01_basics。",
        },
        Lesson {
            id: "02",
            title: "变量、标量、复合类型、控制流",
            level: "入门",
            goal: "掌握 Rust 基础语法和表达式风格。",
            practice: "修改 examples/01_basics.rs 中的流程控制逻辑。",
        },
        Lesson {
            id: "03",
            title: "所有权、借用、引用、切片",
            level: "核心",
            goal: "真正理解 Rust 的内存安全模型。",
            practice: "运行 examples/02_ownership.rs，尝试改写为可变借用版本。",
        },
        Lesson {
            id: "04",
            title: "结构体、枚举、模式匹配",
            level: "核心",
            goal: "构建类型建模能力。",
            practice: "扩展 examples/03_structs_enums.rs，新增一个消息类型。",
        },
        Lesson {
            id: "05",
            title: "模块、包、crate、use",
            level: "入门",
            goal: "学会组织工程结构。",
            practice: "为项目新增一个 `utils` 模块。",
        },
        Lesson {
            id: "06",
            title: "错误处理 Result、Option、? 操作符",
            level: "进阶",
            goal: "形成 Rust 式错误处理习惯。",
            practice: "运行 examples/04_error_handling.rs 并增加一个自定义错误场景。",
        },
        Lesson {
            id: "07",
            title: "泛型、trait、trait bounds",
            level: "进阶",
            goal: "学会写可复用抽象。",
            practice: "运行 examples/05_generics_traits.rs 并增加新的 trait 实现。",
        },
        Lesson {
            id: "08",
            title: "生命周期",
            level: "进阶",
            goal: "理解借用检查器背后的约束。",
            practice: "手写 `longest` 函数并解释为何需要生命周期标注。",
        },
        Lesson {
            id: "09",
            title: "集合、字符串、HashMap",
            level: "进阶",
            goal: "掌握常用标准库容器。",
            practice: "修改 examples/06_collections_iterators.rs 统计单词频率。",
        },
        Lesson {
            id: "10",
            title: "迭代器、闭包、函数式风格",
            level: "进阶",
            goal: "写出更简洁的数据处理逻辑。",
            practice: "把 for 循环重构为 iterator chain。",
        },
        Lesson {
            id: "11",
            title: "测试、文档、clippy、fmt",
            level: "进阶",
            goal: "建立工程化质量习惯。",
            practice: "为一个 example 中的辅助函数补测试。",
        },
        Lesson {
            id: "12",
            title: "智能指针 Box、Rc、RefCell",
            level: "高级",
            goal: "理解堆分配、共享所有权和内部可变性。",
            practice: "手写一个简化版树结构。",
        },
        Lesson {
            id: "13",
            title: "并发 thread、channel、Arc、Mutex",
            level: "高级",
            goal: "掌握安全并发模型。",
            practice: "运行 examples/07_concurrency.rs 并增加多线程计数器。",
        },
        Lesson {
            id: "14",
            title: "异步 async/await 基础",
            level: "高级",
            goal: "理解 Future 与 async 语法。",
            practice: "运行 examples/08_async_intro.rs，阅读极简 executor 实现。",
        },
        Lesson {
            id: "15",
            title: "项目工程化与生态",
            level: "高级",
            goal: "认识 serde、tokio、axum、sqlx、tracing 等常见生态。",
            practice: "设计一个你自己的 CLI / Web / 爬虫 / 工具项目。",
        },
        Lesson {
            id: "16",
            title: "毕业实战与深入源码",
            level: "精通",
            goal: "完成完整作品并开始形成自己的 Rust 工程观。",
            practice: "实现 README 中的 3 个毕业项目之一。",
        },
        Lesson {
            id: "17",
            title: "Rust 术语与双语词汇表",
            level: "辅助",
            goal: "建立稳定、精确的 Rust 中英术语映射。",
            practice: "复习术语并尝试用自己的话解释 10 个核心概念。",
        },
        Lesson {
            id: "18",
            title: "常见编译器报错与阅读方法",
            level: "辅助",
            goal: "学会把编译器错误当成结构化反馈来阅读。",
            practice: "挑 3 条常见错误，写出原因、修复思路和心智模型。",
        },
    ]
}

pub fn print_list() {
    println!("章节列表");
    println!("========");
    for lesson in all_lessons() {
        println!(
            "{} | {} | {} | {}",
            lesson.id, lesson.level, lesson.title, lesson.goal
        );
    }
}

pub fn print_lesson(id: &str) {
    match all_lessons().into_iter().find(|lesson| lesson.id == id) {
        Some(lesson) => {
            println!("章节 {}", lesson.id);
            println!("标题: {}", lesson.title);
            println!("级别: {}", lesson.level);
            println!("目标: {}", lesson.goal);
            println!("练习: {}", lesson.practice);
            println!("文档: docs/{}-*.md", lesson.id);
        }
        None => println!("未找到章节: {id}"),
    }
}

pub fn print_roadmap() {
    println!("学习路线总览");
    println!("============");
    for lesson in all_lessons() {
        println!(
            "[{}] {} ({})\n  目标: {}\n  练习: {}",
            lesson.id, lesson.title, lesson.level, lesson.goal, lesson.practice
        );
    }
}
