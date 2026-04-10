use rust_learning_project::capstone::task_tracker::{DueDate, NewTask, Priority, TaskManager};
use std::env;
use std::path::PathBuf;

fn data_path() -> PathBuf {
    PathBuf::from("data").join("tasks.db")
}

fn default_export_path() -> PathBuf {
    PathBuf::from("data").join("tasks.json")
}

fn print_help() {
    println!("Capstone Project: CLI Task Manager");
    println!("=================================");
    println!("Commands:");
    println!("  cargo run --bin capstone_task_manager -- add \"Learn ownership\"");
    println!("  cargo run --bin capstone_task_manager -- add \"Build capstone\" --priority high --due 2026-05-01");
    println!("  cargo run --bin capstone_task_manager -- list");
    println!("  cargo run --bin capstone_task_manager -- search ownership");
    println!("  cargo run --bin capstone_task_manager -- done 1");
    println!("  cargo run --bin capstone_task_manager -- remove 1");
    println!("  cargo run --bin capstone_task_manager -- stats");
    println!("  cargo run --bin capstone_task_manager -- export-json");
    println!("  cargo run --bin capstone_task_manager -- export-json data/custom_tasks.json");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let path = data_path();
    let mut manager = TaskManager::load_from_path(&path).unwrap_or_else(|error| {
        eprintln!("failed to load tasks: {error}");
        std::process::exit(1);
    });

    match args.get(1).map(String::as_str) {
        None | Some("help") | Some("--help") | Some("-h") => print_help(),
        Some("add") => {
            let input = parse_add_command(&args[2..]);
            match input.and_then(|new_task| manager.add_task(new_task)) {
                Ok(task) => {
                    let task_id = task.id;
                    let task_title = task.title.clone();
                    manager.save_to_path(&path).expect("failed to save tasks");
                    println!("Added task #{task_id}: {task_title}");
                }
                Err(error) => eprintln!("{error}"),
            }
        }
        Some("list") => println!("{}", manager.render()),
        Some("search") => {
            let keyword = args.get(2).map(String::as_str).unwrap_or("");
            println!("{}", manager.render_search(keyword));
        }
        Some("done") => {
            let id = parse_id(args.get(2));
            match id.and_then(|id| manager.complete_task(id)) {
                Ok(()) => {
                    manager.save_to_path(&path).expect("failed to save tasks");
                    println!("Task marked as done");
                }
                Err(error) => eprintln!("{error}"),
            }
        }
        Some("remove") => {
            let id = parse_id(args.get(2));
            match id.and_then(|id| manager.remove_task(id).map(|_| ())) {
                Ok(()) => {
                    manager.save_to_path(&path).expect("failed to save tasks");
                    println!("Task removed");
                }
                Err(error) => eprintln!("{error}"),
            }
        }
        Some("stats") => {
            let stats = manager.stats();
            println!("Total tasks: {}", stats.total);
            println!("Completed: {}", stats.completed);
            println!("Pending: {}", stats.pending);
            println!("High priority pending: {}", stats.high_priority_pending);
        }
        Some("export-json") => {
            let export_path = args
                .get(2)
                .map(PathBuf::from)
                .unwrap_or_else(default_export_path);
            match manager.export_json_to_path(&export_path) {
                Ok(()) => println!("Exported JSON to {}", export_path.display()),
                Err(error) => eprintln!("failed to export json: {error}"),
            }
        }
        Some(other) => {
            eprintln!("unknown command: {other}");
            print_help();
        }
    }
}

fn parse_add_command(args: &[String]) -> Result<NewTask, String> {
    if args.is_empty() {
        return Err(String::from("please provide a task title"));
    }

    let mut title_parts = Vec::new();
    let mut priority = Priority::Medium;
    let mut due_date = None;
    let mut index = 0;

    while index < args.len() {
        match args[index].as_str() {
            "--priority" => {
                let raw = args
                    .get(index + 1)
                    .ok_or_else(|| String::from("missing value after --priority"))?;
                priority = parse_priority(raw)?;
                index += 2;
            }
            "--due" => {
                let raw = args
                    .get(index + 1)
                    .ok_or_else(|| String::from("missing value after --due"))?;
                due_date = Some(DueDate::parse(raw)?);
                index += 2;
            }
            value => {
                title_parts.push(value.to_string());
                index += 1;
            }
        }
    }

    if title_parts.is_empty() {
        return Err(String::from("task title cannot be empty"));
    }

    Ok(NewTask::new(title_parts.join(" "))
        .with_priority(priority)
        .with_due_date(due_date))
}

fn parse_priority(raw: &str) -> Result<Priority, String> {
    match raw.to_lowercase().as_str() {
        "low" => Ok(Priority::Low),
        "medium" => Ok(Priority::Medium),
        "high" => Ok(Priority::High),
        _ => Err(String::from("priority must be one of: low, medium, high")),
    }
}

fn parse_id(raw: Option<&String>) -> Result<u32, String> {
    raw.ok_or_else(|| String::from("please provide a task id"))?
        .parse::<u32>()
        .map_err(|_| String::from("task id must be a positive integer"))
}
