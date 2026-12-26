use rust_learning_project::capstone::task_tracker::{
    DueDate, NewTask, Priority, TaskManager, TerminalText,
};
use std::io::Write;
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
            let _ = writeln!(io::stderr(), "could not release {LOCK_FILE}: {error}");
        }
    }
}

fn default_export_path() -> PathBuf {
    PathBuf::from(DATA_DIR).join("tasks.json")
}

const HELP: &str = r#"Capstone Project: CLI Task Manager
=================================
Commands · 命令
  Use -- before a title starting with -- · 标题以 -- 开头时，先输入单独的 --
  cargo run --bin capstone_task_manager -- add "Learn ownership"
  cargo run --bin capstone_task_manager -- add "Build capstone" --priority high --due 2026-05-01
  cargo run --bin capstone_task_manager -- list
  cargo run --bin capstone_task_manager -- search ownership
  cargo run --bin capstone_task_manager -- done 1
  cargo run --bin capstone_task_manager -- remove 1
  cargo run --bin capstone_task_manager -- stats
  cargo run --bin capstone_task_manager -- export-json
  cargo run --bin capstone_task_manager -- export-json data/custom_tasks.json"#;

enum Reply {
    Display(String),
    Saved(String),
}

impl Reply {
    fn send(self, mut out: impl Write, mut err: impl Write) -> Result<(), String> {
        let message = match &self {
            Self::Display(text) | Self::Saved(text) => text,
        };
        match writeln!(out, "{message}") {
            Ok(()) => Ok(()),
            // A consumer such as head may already have all the lines it needs.
            Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(()),
            Err(error) if matches!(self, Self::Saved(_)) => {
                // A failure exit could cause callers to repeat an already saved add.
                let _ = writeln!(err, "Change saved, but confirmation failed: {error}");
                Ok(())
            }
            Err(error) => Err(format!("cannot write command output: {error}")),
        }
    }
}

fn main() -> ExitCode {
    // run releases its write lock before a slow output stream can block.
    match run().and_then(|reply| reply.send(io::stdout().lock(), io::stderr())) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let _ = writeln!(io::stderr(), "{error}");
            ExitCode::FAILURE
        }
    }
}

enum Command {
    Add(NewTask),
    List,
    Search(String),
    Done(u32),
    Remove(u32),
    Stats,
    ExportJson(PathBuf),
}

fn parse_command(name: &str, args: &[String]) -> Result<Command, String> {
    match name {
        "add" => {
            let task = parse_add_command(args)?;
            task.validate()?;
            Ok(Command::Add(task))
        }
        "search" => Ok(Command::Search(args.join(" "))),
        "done" | "remove" => {
            let [raw] = args else {
                return Err(format!("{name} requires exactly one task ID"));
            };
            let id = raw
                .parse::<u32>()
                .ok()
                .filter(|id| *id > 0)
                .ok_or("task ID must be a positive integer")?;
            Ok(if name == "done" {
                Command::Done(id)
            } else {
                Command::Remove(id)
            })
        }
        "export-json" if args.len() <= 1 => {
            let output = args
                .first()
                .map(PathBuf::from)
                .unwrap_or_else(default_export_path);
            if output.as_os_str().is_empty() {
                return Err("export path cannot be empty".into());
            }
            Ok(Command::ExportJson(output))
        }
        "list" if args.is_empty() => Ok(Command::List),
        "stats" if args.is_empty() => Ok(Command::Stats),
        "list" | "stats" | "export-json" => Err(format!("too many arguments to {name}")),
        other => Err(format!(
            "unknown command: {}. Run with --help for usage.",
            TerminalText(other)
        )),
    }
}

fn run() -> Result<Reply, String> {
    let args = rust_learning_project::cli_args()?;
    let Some((command, args)) = args.split_first() else {
        return Ok(Reply::Display(HELP.into()));
    };
    if matches!(command.as_str(), "help" | "--help" | "-h") {
        return Ok(Reply::Display(HELP.into()));
    }

    // Reject bad arguments before touching data. Keep the guard alive from
    // before loading through the final save, even on error.
    let command = parse_command(command, args)?;
    let _lock = match &command {
        Command::Add(_) | Command::Done(_) | Command::Remove(_) | Command::ExportJson(_) => Some(
            WriteLock::acquire().map_err(|error| format!("cannot lock task database: {error}"))?,
        ),
        Command::List | Command::Stats | Command::Search(_) => None,
    };
    let path = Path::new(DATA_DIR).join(DATABASE);
    let mut manager = TaskManager::load_from_path(&path)
        .map_err(|error| format!("failed to load {}: {error}", path.display()))?;
    let save = |manager: &TaskManager| {
        manager
            .save_to_path(&path)
            .map_err(|error| format!("failed to save {}: {error}", path.display()))
    };

    match command {
        Command::Add(input) => {
            let task = manager.add_task(input)?;
            let message = format!("Added task #{}: {}", task.id, TerminalText(&task.title));
            save(&manager)?;
            Ok(Reply::Saved(message))
        }
        Command::Search(keyword) => Ok(Reply::Display(manager.render_search(&keyword))),
        Command::Done(id) => {
            manager.complete_task(id)?;
            save(&manager)?;
            Ok(Reply::Saved("Task marked as done".into()))
        }
        Command::Remove(id) => {
            manager.remove_task(id)?;
            save(&manager)?;
            Ok(Reply::Saved("Task removed".into()))
        }
        Command::ExportJson(export_path) => {
            prepare_export_path(&export_path, &path, &manager)
                .map_err(|error| error.to_string())?;
            manager
                .export_json_to_path(&export_path)
                .map_err(|error| format!("failed to export JSON: {error}"))?;
            Ok(Reply::Saved(format!(
                "Exported JSON to {}",
                TerminalText(&export_path.to_string_lossy())
            )))
        }
        Command::List => Ok(Reply::Display(manager.render())),
        Command::Stats => {
            let stats = manager.stats();
            Ok(Reply::Display(format!(
                "Total tasks: {}\nCompleted: {}\nPending: {}\nHigh priority pending: {}",
                stats.total, stats.completed, stats.pending, stats.high_priority_pending
            )))
        }
    }
}

fn prepare_export_path(output: &Path, database: &Path, manager: &TaskManager) -> io::Result<()> {
    let conflict = io::Error::new(
        io::ErrorKind::InvalidInput,
        "export would overwrite the task database",
    );
    let database_exists = database.try_exists()?;
    if !database_exists {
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
        if database_exists && target == database.canonicalize()? {
            return Err(conflict);
        }
        if target == Path::new(LOCK_FILE).canonicalize()? {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "export would overwrite the write lock",
            ));
        }
        // An old blank file and a truncated database look alike. An explicit
        // removal of the last task leaves its ID and can still update a backup.
        if !database_exists || !manager.has_task_history() {
            let reason = if database_exists {
                "has no task history"
            } else {
                "is missing"
            };
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                format!(
                    "{} {reason}. Restore it or choose a new export path to keep {} intact.",
                    database.display(),
                    TerminalText(&output.to_string_lossy())
                ),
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
            option if option.starts_with("--") => {
                return Err(format!("unknown option: {}", TerminalText(option)));
            }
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

#[cfg(test)]
mod tests {
    use super::Reply;

    #[test]
    fn a_full_output_sink_does_not_invalidate_a_completed_save() {
        let mut warning = Vec::new();
        let mut full = [0_u8; 0];
        let status = Reply::Saved("Added task #1".into()).send(&mut full[..], &mut warning);
        assert!(status.is_ok());
        assert!(warning.starts_with(b"Change saved"));

        let list = Reply::Display("No tasks found".into());
        let message = list.send(&mut full[..], &mut warning).unwrap_err();
        assert!(message.contains("cannot write command output"));
    }
}
