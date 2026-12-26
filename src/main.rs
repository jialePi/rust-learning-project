use rust_learning_project::lessons;
use std::io::{self, Write};
use std::process::ExitCode;

const USAGE: &str = "Rust Learning Project · Rust 学习项目
  cargo run               Roadmap · 学习路线
  cargo run -- list       All chapters · 全部章节
  cargo run -- show 03    One chapter · 单章概要与练习
  cargo run -- stage      Learning stages · 学习阶段
  cargo run --bin capstone_task_manager -- help

Examples · 可运行示例
  cargo run --example 01_basics
  cargo run --example 02_ownership
  cargo run --example 03_structs_enums
  cargo run --example 04_error_handling
  cargo run --example 05_generics_traits
  cargo run --example 06_collections_iterators
  cargo run --example 07_concurrency
  cargo run --example 08_async_intro";

const STAGES: &str = "Learning stages · 学习阶段
  00–05  Foundations · 环境、基础语法、所有权、数据结构、模式匹配、工程组织
  06–11  Intermediate · 错误处理、泛型、trait、生命周期、集合、迭代器、闭包、测试
  12–16  Advanced · 智能指针、并发、异步、项目工程化、实战项目
  17–18  Reference · 术语词汇表、常见编译器报错阅读

Daily plan · 每日计划  docs/30-day-plan.md";

fn invalid_command(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}

fn run(args: &[String], mut out: impl Write) -> io::Result<()> {
    match args {
        [] => {
            writeln!(out, "{USAGE}\n")?;
            lessons::write_roadmap(out)
        }
        [command] if command == "list" => lessons::write_list(out),
        [command, id] if command == "show" => lessons::write_lesson(id, out),
        [command] if command == "stage" => writeln!(out, "{STAGES}"),
        [command] if matches!(command.as_str(), "help" | "--help" | "-h") => {
            writeln!(out, "{USAGE}")
        }
        [command, ..] if command == "show" => Err(invalid_command(
            "Choose one chapter · 请输入一个章节编号，例如 cargo run -- show 03",
        )),
        _ => Err(invalid_command(
            "Check the command · 请检查命令，运行 cargo run -- help 查看用法",
        )),
    }
}

fn main() -> ExitCode {
    let result = rust_learning_project::cli_args()
        .map_err(invalid_command)
        .and_then(|args| run(&args, io::stdout().lock()));
    match result {
        Ok(()) => ExitCode::SUCCESS,
        // Commands like head may close the pipe after reading just a few lines.
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => {
            let _ = writeln!(io::stderr(), "{error}");
            if error.kind() == io::ErrorKind::InvalidInput {
                ExitCode::from(2)
            } else {
                ExitCode::FAILURE
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_output_sink_is_a_write_error_on_every_page() {
        for args in [&[][..], &["list"], &["show", "03"], &["stage"], &["--help"]] {
            let args: Vec<_> = args.iter().map(|arg| String::from(*arg)).collect();
            let mut full = [0_u8; 0];
            let error = run(&args, &mut full[..]).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::WriteZero, "{args:?}");
        }
    }
}
