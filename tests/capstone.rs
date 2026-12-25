use rust_learning_project::capstone::task_tracker::{
    DueDate, NewTask, Priority, Task, TaskManager,
};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

// Each test invokes the real binary in its own directory, away from the sample database.
struct Sandbox(PathBuf);

impl Sandbox {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("rust_tasks_{}_{name}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn db(&self) -> PathBuf {
        self.0.join("data/tasks.db")
    }

    fn run(&self, args: &[&str], success: bool) -> String {
        let output = Command::new(env!("CARGO_BIN_EXE_capstone_task_manager"))
            .args(args)
            .current_dir(&self.0)
            .output()
            .unwrap();
        let stdout = String::from_utf8(output.stdout).unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert_eq!(
            output.status.success(),
            success,
            "{args:?}: {stdout} {stderr}"
        );
        if success {
            assert!(stderr.is_empty(), "{stderr}");
            stdout
        } else {
            assert_eq!(output.status.code(), Some(1), "{stderr}");
            assert!(
                stdout.is_empty() && !stderr.is_empty(),
                "{args:?}: {stdout} {stderr}"
            );
            stderr
        }
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn dates_observe_calendar_boundaries() {
    for date in [
        "0001-01-01",
        "2000-02-29",
        "2024-02-29",
        "2026-11-30",
        "9999-12-31",
    ] {
        assert_eq!(DueDate::parse(date).unwrap().as_str(), date);
    }
    for date in [
        "",
        "0000-01-01",
        "2026-2-01",
        "2026/02/01",
        "2026-01-01 ",
        "年6-01-01",
        "2026-00-01",
        "2026-13-01",
        "2026-12-00",
        "2026-01-32",
        "2026-04-31",
        "1900-02-29",
        "2026-02-29",
        "2024-02-30",
        "2100-02-29",
    ] {
        assert!(DueDate::parse(date).is_err(), "{date}");
    }
}

#[test]
fn ids_start_at_one_and_never_wrap() {
    let mut manager = TaskManager::default();
    assert_eq!(manager.add_task(NewTask::new("first")).unwrap().id, 1);
    let task = Task::new(u32::MAX - 1, "penultimate", Priority::Low, None);
    let mut manager = TaskManager::from_tasks(vec![task]);
    assert_eq!(manager.add_task(NewTask::new("last")).unwrap().id, u32::MAX);
    assert!(manager.add_task(NewTask::new("overflow")).is_err());
    let mut loaded = TaskManager::from_tasks(manager.tasks().to_vec());
    assert!(loaded.add_task(NewTask::new("overflow")).is_err());
    assert_eq!(loaded.tasks(), manager.tasks());
}

#[test]
fn json_escapes_control_characters_and_keeps_unicode() {
    let task = Task::new(7, "甲\0\"\\\t\n\r\u{1f}乙", Priority::High, None);
    let json = TaskManager::from_tasks(vec![task]).export_json();
    assert_eq!(
        json,
        r#"{"tasks":[{"id":7,"title":"甲\u0000\"\\\u0009\u000a\u000d\u001f乙","status":"todo","priority":"high","due_date":null}]}"#
    );
}

#[test]
fn commands_persist_across_processes() {
    let cli = Sandbox::new("workflow");
    assert!(cli.run(&["list"], true).contains("No tasks"));
    cli.run(
        &[
            "add",
            "Learn",
            "Rust",
            "--priority",
            "high",
            "--due",
            "2024-02-29",
        ],
        true,
    );
    cli.run(&["add", "--", "--测试"], true);
    let search = cli.run(&["search", "learn", "RUST"], true);
    assert!(search.contains("#1 [TODO] (High) due:2024-02-29 Learn Rust"));
    assert!(!search.contains("#2"));
    assert!(
        cli.run(&["stats"], true)
            .contains("High priority pending: 1")
    );
    cli.run(&["done", "1"], true);
    assert!(
        cli.run(&["stats"], true)
            .contains("High priority pending: 0")
    );
    cli.run(&["remove", "2"], true);
    cli.run(&["export-json"], true);
    cli.run(&["export-json", "backup.json"], true);
    let json = fs::read_to_string(cli.0.join("data/tasks.json")).unwrap();
    assert_eq!(json, fs::read_to_string(cli.0.join("backup.json")).unwrap());
    assert_eq!(
        json,
        r#"{"tasks":[{"id":1,"title":"Learn Rust","status":"done","priority":"high","due_date":"2024-02-29"}]}"#
    );
}

#[test]
fn invalid_commands_leave_database_untouched() {
    let cli = Sandbox::new("invalid");
    cli.run(&["add", "keep"], true);
    let before = fs::read(cli.db()).unwrap();
    for args in [
        &["add"][..],
        &["add", "  "],
        &["add", "broken\nline"],
        &["add", "a\tb"],
        &["add", "x", "--priority", "urgent"],
        &["add", "x", "--due", "2026-02-30"],
        &["add", "x", "--due"],
        &["add", "x", "--duedate", "2026-01-01"],
        &["done", "0"],
        &["done", "2"],
        &["remove"],
        &["remove", "1", "2"],
        &["remove", "wrong"],
        &["list", "unexpected"],
        &["stats", "extra"],
        &["export-json", "a", "b"],
        &["export-json", "data"],
        &["typo"],
    ] {
        cli.run(args, false);
        assert_eq!(fs::read(cli.db()).unwrap(), before, "{args:?}");
    }
}

#[test]
fn exporting_cannot_replace_the_database() {
    let cli = Sandbox::new("export");
    cli.run(&["export-json", "data/tasks.db"], false);
    cli.run(&["export-json", "data/tasks.db/sub.json"], false);
    assert!(!cli.db().exists());
    cli.run(&["add", "keep"], true);
    let before = fs::read(cli.db()).unwrap();
    for path in [
        "data/tasks.db",
        "data/../data/tasks.db",
        cli.db().to_str().unwrap(),
    ] {
        assert!(cli.run(&["export-json", path], false).contains("database"));
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(cli.db(), cli.0.join("alias.json")).unwrap();
        cli.run(&["export-json", "alias.json"], false);
    }
    fs::hard_link(cli.db(), cli.0.join("copy.json")).unwrap();
    cli.run(&["export-json", "copy.json"], true);
    assert_eq!(fs::read(cli.db()).unwrap(), before);
    assert!(cli.run(&["list"], true).contains("keep"));
}

#[test]
fn malformed_files_are_preserved_and_help_remains_available() {
    let cli = Sandbox::new("corrupt");
    fs::create_dir(cli.0.join("data")).unwrap();
    for contents in [
        "1\ttodo\thigh\t\tfirst\n1\tdone\tlow\t\tsecond",
        "0\ttodo\tmedium\t\tzero",
        "1\ttodo\tmedium\t\t   ",
        "1\ttodo\tmedium\t2026-02-30\tdate",
        "1\ttodo\tmedium\t\textra\tcolumn",
        "not a database",
    ] {
        fs::write(cli.db(), contents).unwrap();
        assert!(cli.run(&["add", "x"], false).contains("failed to load"));
        assert_eq!(fs::read_to_string(cli.db()).unwrap(), contents);
        assert!(cli.run(&["help"], true).contains("Commands"));
    }
}

#[test]
fn failed_save_reports_an_error_without_replacing_a_read_only_file() {
    let cli = Sandbox::new("readonly");
    cli.run(&["add", "keep"], true);
    let before = fs::read(cli.db()).unwrap();
    let original = fs::metadata(cli.db()).unwrap().permissions();
    let mut readonly = original.clone();
    readonly.set_readonly(true);
    fs::set_permissions(cli.db(), readonly).unwrap();
    assert!(cli.run(&["remove", "1"], false).contains("failed to save"));
    fs::set_permissions(cli.db(), original).unwrap();
    assert_eq!(fs::read(cli.db()).unwrap(), before);
}
