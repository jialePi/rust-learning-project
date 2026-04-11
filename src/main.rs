mod lessons;

use std::env;

fn print_usage() {
    println!("Rust Learning Project");
    println!("=====================");
    println!("用法:");
    println!("  cargo run                # 显示完整学习路线");
    println!("  cargo run -- list        # 列出全部章节");
    println!("  cargo run -- show 03     # 查看指定章节概要");
    println!("  cargo run -- stage       # 显示入门 -> 进阶 -> 精通路径");
    println!();
    println!("可运行示例:");
    println!("  cargo run --example 01_basics");
    println!("  cargo run --example 02_ownership");
    println!("  cargo run --example 03_structs_enums");
    println!("  cargo run --example 04_error_handling");
    println!("  cargo run --example 05_generics_traits");
    println!("  cargo run --example 06_collections_iterators");
    println!("  cargo run --example 07_concurrency");
    println!("  cargo run --example 08_async_intro");
}

fn print_stage_view() {
    println!("学习阶段");
    println!("========");
    println!("阶段 1: 入门");
    println!("  00-05: 环境、基础语法、所有权、数据结构、模式匹配、工程组织");
    println!("阶段 2: 进阶");
    println!("  06-11: 错误处理、泛型、trait、生命周期、集合、迭代器、闭包");
    println!("阶段 3: 高级");
    println!("  12-16: 智能指针、并发、异步、测试、项目工程化、实战项目");
    println!("阶段 4: 辅助强化");
    println!("  17-18: 术语词汇表、常见编译器报错阅读");
    println!();
    println!("建议节奏:");
    println!("  每天 1 章文档 + 1 个 example + 1 个练习");
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.get(1).map(String::as_str) {
        None => {
            print_usage();
            println!();
            lessons::print_roadmap();
        }
        Some("list") => lessons::print_list(),
        Some("show") => {
            if let Some(id) = args.get(2) {
                lessons::print_lesson(id);
            } else {
                println!("请提供章节编号，例如: cargo run -- show 03");
            }
        }
        Some("stage") => print_stage_view(),
        Some("help") | Some("--help") | Some("-h") => print_usage(),
        Some(other) => {
            println!("未知命令: {other}");
            println!();
            print_usage();
        }
    }
}
