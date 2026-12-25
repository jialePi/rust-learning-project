use rust_learning_project::lessons;
use std::{env, process::ExitCode};

fn print_usage() {
    println!("Rust Learning Project · Rust 学习项目");
    println!("  cargo run               Roadmap · 学习路线");
    println!("  cargo run -- list       All chapters · 全部章节");
    println!("  cargo run -- show 03    One chapter · 单章概要与练习");
    println!("  cargo run -- stage      Learning stages · 学习阶段");
    println!("  cargo run --bin capstone_task_manager -- help");
    println!();
    println!("Examples · 可运行示例");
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
    println!("Learning stages · 学习阶段");
    println!("  00–05  Foundations · 环境、基础语法、所有权、数据结构、模式匹配、工程组织");
    println!("  06–11  Intermediate · 错误处理、泛型、trait、生命周期、集合、迭代器、闭包、测试");
    println!("  12–16  Advanced · 智能指针、并发、异步、项目工程化、实战项目");
    println!("  17–18  Reference · 术语词汇表、常见编译器报错阅读");
    println!();
    println!("Daily plan · 每日计划  docs/30-day-plan.md");
}

fn run(args: &[String]) -> Result<(), String> {
    match args {
        [] => {
            print_usage();
            println!();
            lessons::print_roadmap();
        }
        [command] if command == "list" => lessons::print_list(),
        [command, id] if command == "show" => return lessons::print_lesson(id),
        [command] if command == "stage" => print_stage_view(),
        [command] if matches!(command.as_str(), "help" | "--help" | "-h") => print_usage(),
        [command, ..] if command == "show" => {
            return Err(
                "Choose one chapter · 请输入一个章节编号，例如 cargo run -- show 03".into(),
            );
        }
        _ => return Err("Check the command · 请检查命令，运行 cargo run -- help 查看用法".into()),
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}
