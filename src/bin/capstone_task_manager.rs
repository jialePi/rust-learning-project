use rust_learning_project::capstone::task_tracker::{DueDate, NewTask, Priority, TaskManager};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};
use std::{fs, io, thread};

const DATA_DIR: &str = "data";
const DATABASE: &str = "tasks.db";
const LOCK_FILE: &str = "data/tasks.db.lock";

// Atomic replacement prevents torn files. The lock also prevents two writers
// from reading the same old snapshot and then replacing one another's changes.
struct WriteLock;

impl WriteLock {
    fn acquire() -> io::Result<Self> {
        fs::create_dir_all(DATA_DIR)?;
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            match fs::File::create_new(LOCK_FILE) {
                Ok(_) => return Ok(Self),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                    if Instant::now() >= deadline {
                        return Err(io::Error::new(
                            io::ErrorKind::TimedOut,
                            format!(
                                "another writer may hold {LOCK_FILE}. Retry after it finishes."
                            ),
                        ));
                    }
                    thread::sleep(Duration::from_millis(10));
                }
                Err(error) => return Err(error),
            }
        }
    }
}

impl Drop for WriteLock {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_file(LOCK_FILE) {
            eprintln!("could not release {LOCK_FILE}: {error}");
        }
    }
}

fn default_export_path() -> PathBuf {
    PathBuf::from(DATA_DIR).join("tasks.json")
}

fn print_help() {
    println!("Capstone Project: CLI Task Manager");
    println!("=================================");
    println!("Commands · 命令");
    println!("  Use -- before a title starting with -- · 标题以 -- 开头时，先输入单独的 --");
    println!("  cargo run --bin capstone_task_manager -- add \"Learn ownership\"");
    println!(
        "  cargo run --bin capstone_task_manager -- add \"Build capstone\" --priority high --due 2026-05-01"
    );
    println!("  cargo run --bin capstone_task_manager -- list");
    println!("  cargo run --bin capstone_task_manager -- search ownership");
    println!("  cargo run --bin capstone_task_manager -- done 1");
    println!("  cargo run --bin capstone_task_manager -- remove 1");
    println!("  cargo run --bin capstone_task_manager -- stats");
    println!("  cargo run --bin capstone_task_manager -- export-json");
    println!("  cargo run --bin capstone_task_manager -- export-json data/custom_tasks.json");
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let args = rust_learning_project::cli_args()?;
    let Some((command, args)) = args.split_first() else {
        print_help();
        return Ok(());
    };
    if matches!(command.as_str(), "help" | "--help" | "-h") {
        print_help();
        return Ok(());
    }

    // Keep the guard alive from before loading through the final save, even on error.
    let _lock = match command.as_str() {
        "add" | "done" | "remove" | "export-json" => Some(
            WriteLock::acquire().map_err(|error| format!("cannot lock task database: {error}"))?,
        ),
        _ => None,
    };
    let path = Path::new(DATA_DIR).join(DATABASE);
    let mut manager = TaskManager::load_from_path(&path)
        .map_err(|error| format!("failed to load {}: {error}", path.display()))?;
    let save = |manager: &TaskManager| {
        manager
            .save_to_path(&path)
            .map_err(|error| format!("failed to save {}: {error}", path.display()))
    };

    match command.as_str() {
        "add" => {
            let task = manager.add_task(parse_add_command(args)?)?;
            let message = format!("Added task #{}: {}", task.id, task.title);
            save(&manager)?;
            println!("{message}");
        }
        "search" => println!("{}", manager.render_search(&args.join(" "))),
        "done" | "remove" => {
            let [raw] = args else {
                return Err(format!("{command} requires exactly one task ID"));
            };
            let id = raw
                .parse::<u32>()
                .ok()
                .filter(|id| *id > 0)
                .ok_or("task ID must be a positive integer")?;
            let message = if command == "done" {
                manager.complete_task(id)?;
                "Task marked as done"
            } else {
                manager.remove_task(id)?;
                "Task removed"
            };
            save(&manager)?;
            println!("{message}");
        }
        "export-json" if args.len() <= 1 => {
            let export_path = args
                .first()
                .map(PathBuf::from)
                .unwrap_or_else(default_export_path);
            prepare_export_path(&export_path, &path).map_err(|error| error.to_string())?;
            manager
                .export_json_to_path(&export_path)
                .map_err(|error| format!("failed to export JSON: {error}"))?;
            println!("Exported JSON to {}", export_path.display());
        }
        "list" if args.is_empty() => println!("{}", manager.render()),
        "stats" if args.is_empty() => {
            let stats = manager.stats();
            println!("Total tasks: {}", stats.total);
            println!("Completed: {}", stats.completed);
            println!("Pending: {}", stats.pending);
            println!("High priority pending: {}", stats.high_priority_pending);
        }
        "list" | "stats" | "export-json" => return Err(format!("too many arguments to {command}")),
        other => {
            return Err(format!(
                "unknown command: {other}. Run with --help for usage."
            ));
        }
    }
    Ok(())
}

fn prepare_export_path(output: &Path, database: &Path) -> io::Result<()> {
    let conflict = io::Error::new(
        io::ErrorKind::InvalidInput,
        "export would overwrite the task database",
    );
    if !database.try_exists()? {
        // Before the first save, also avoid creating tasks.db as a directory.
        let data = Path::new(DATA_DIR);
        let mut parent = PathBuf::from(".");
        for component in output.components() {
            if component.as_os_str().eq_ignore_ascii_case(DATABASE) {
                fs::create_dir_all(&parent)?;
                if data.try_exists()? && parent.canonicalize()? == data.canonicalize()? {
                    return Err(conflict);
                }
            }
            parent.push(component);
        }
    }
    // A missing directory in "new/../tasks.db" initially hides the destination.
    // Create parents before resolving aliases, including a symlinked database.
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent)?;
    }
    if output.try_exists()? {
        let target = output.canonicalize()?;
        if database.try_exists()? && target == database.canonicalize()? {
            return Err(conflict);
        }
        if target == Path::new(LOCK_FILE).canonicalize()? {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "export would overwrite the write lock",
            ));
        }
    }
    Ok(())
}

fn parse_add_command(args: &[String]) -> Result<NewTask, String> {
    let mut title_parts = Vec::new();
    let mut priority = Priority::Medium;
    let mut due_date = None;
    let mut args = args.iter().map(String::as_str);

    while let Some(value) = args.next() {
        match value {
            "--priority" => {
                priority = parse_priority(args.next().ok_or("missing value after --priority")?)?
            }
            "--due" => {
                due_date = Some(DueDate::parse(
                    args.next().ok_or("missing value after --due")?,
                )?)
            }
            "--" => {
                title_parts.extend(args);
                break;
            }
            option if option.starts_with("--") => return Err(format!("unknown option: {option}")),
            word => title_parts.push(word),
        }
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
