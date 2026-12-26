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
fn stale_commands_cannot_change_a_new_task_after_removing_the_last_one() {
    let cli = Sandbox::new("retired");
    cli.run(&["add", "old title"], true);
    cli.run(&["remove", "1"], true);
    assert_eq!(cli.run(&["list"], true), "No tasks found\n");
    assert!(!fs::read_to_string(cli.db()).unwrap().contains("old title"));
    cli.run(&["export-json"], true);
    assert_eq!(
        fs::read_to_string(cli.0.join("data/tasks.json")).unwrap(),
        r#"{"tasks":[]}"#
    );
    assert!(cli.run(&["add", "new title"], true).contains("#2:"));
    let before = fs::read(cli.db()).unwrap();
    for command in ["done", "remove"] {
        assert!(cli.run(&[command, "1"], false).contains("not found"));
        assert_eq!(fs::read(cli.db()).unwrap(), before);
    }
    assert!(cli.run(&["list"], true).contains("#2 [TODO]"));
}

#[test]
fn old_rows_keep_their_ids_and_a_deleted_maximum_survives_other_updates() {
    let cli = Sandbox::new("legacy_ids");
    fs::create_dir(cli.0.join("data")).unwrap();
    let old = "17\ttodo\tmedium\t\tremove me\r\n3\ttodo\thigh\t\tkeep\r\n";
    fs::write(cli.db(), old).unwrap();
    assert!(cli.run(&["list"], true).contains("#17 [TODO]"));
    assert_eq!(fs::read_to_string(cli.db()).unwrap(), old);
    cli.run(&["remove", "17"], true);
    cli.run(&["done", "3"], true);
    assert!(cli.run(&["add", "next"], true).contains("#18:"));
    assert!(cli.run(&["list"], true).contains("#3 [DONE]"));
    // Once the newest ID is in a task row again, no extra metadata is needed.
    assert_eq!(
        fs::read_to_string(cli.db()).unwrap(),
        "3\tdone\thigh\t\tkeep\n18\ttodo\tmedium\t\tnext"
    );
}

#[test]
fn removing_the_largest_possible_id_does_not_reset_the_allocator() {
    let cli = Sandbox::new("exhausted_ids");
    let last = Task::new(u32::MAX, "last", Priority::Low, None);
    let mut manager = TaskManager::from_tasks(vec![last]);
    manager.remove_task(u32::MAX).unwrap();
    manager.save_to_path(&cli.db()).unwrap();
    let before = fs::read(cli.db()).unwrap();
    assert!(
        cli.run(&["add", "overflow"], false)
            .contains("no more task IDs")
    );
    assert_eq!(fs::read(cli.db()).unwrap(), before);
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
fn terminal_controls_are_printed_visibly_but_the_title_round_trips() {
    let cli = Sandbox::new("terminal_text");
    let title = "学习\u{8}\u{1b}[0m\u{7f}\u{85}\u{2028}\u{2029}🦀";
    let shown = r"学习\u{8}\u{1b}[0m\u{7f}\u{85}\u{2028}\u{2029}🦀";
    let added = cli.run(&["add", title], true);
    assert_eq!(added, format!("Added task #1: {shown}\n"));
    let listing = format!("#1 [TODO] (Medium) due:- {shown}\n");
    assert_eq!(cli.run(&["list"], true), listing);
    assert_eq!(cli.run(&["search", title], true), listing);
    let tasks = TaskManager::load_from_path(&cli.db()).unwrap();
    assert_eq!(tasks.tasks()[0].title, title);
    cli.run(&["export-json"], true);
    let snapshot = fs::read_to_string(cli.0.join("data/tasks.json")).unwrap();
    assert!(snapshot.contains("学习\\u0008\\u001b[0m\u{7f}\u{85}\u{2028}\u{2029}🦀"));
}

#[test]
fn echoed_arguments_cannot_insert_extra_lines_in_diagnostics() {
    let cli = Sandbox::new("diagnostic_text");
    for args in [&["typo\nline"][..], &["add", "--typo\nline"]] {
        let error = cli.run(args, false);
        assert_eq!(error.lines().count(), 1);
        assert!(error.contains(r"typo\nline"));
    }
}

#[cfg(unix)]
#[test]
fn export_escapes_the_displayed_path_only() {
    let cli = Sandbox::new("path_text");
    let path = "backup\nfile.json";
    let actual = cli.run(&["export-json", path], true);
    assert_eq!(actual, "Exported JSON to backup\\nfile.json\n");
    assert_eq!(
        fs::read_to_string(cli.0.join(path)).unwrap(),
        r#"{"tasks":[]}"#
    );
    let error = cli.run(&["export-json", path], false);
    assert_eq!(error.lines().count(), 1);
    assert!(error.contains(r"backup\nfile.json"));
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
fn searching_for_a_substring_handles_both_lowercase_forms_of_sigma() {
    let cli = Sandbox::new("sigma");
    for title in ["ΟΣ", "ΟΣΑ", "ος", "οσ", "学习"] {
        cli.run(&["add", title], true);
    }
    let before = fs::read(cli.db()).unwrap();
    let listing = cli.run(&["list"], true);
    let expected: Vec<_> = listing.lines().take(4).collect();
    for query in ["Σ", "σ", "ς", "ΟΣ", "οσ", "ος"] {
        let found = cli.run(&["search", query], true);
        assert_eq!(found.lines().collect::<Vec<_>>(), expected, "{query}");
    }
    assert_eq!(
        cli.run(&["search", "σα"], true),
        "#2 [TODO] (Medium) due:- ΟΣΑ\n"
    );
    assert_eq!(fs::read(cli.db()).unwrap(), before);
}

#[test]
fn malformed_commands_do_not_create_a_data_directory() {
    let cli = Sandbox::new("no_data");
    for args in [
        &["add"][..],
        &["add", "\tbad"],
        &["add", "name", "--priority", "urgent"],
        &["add", "name", "--due", "2025-02-29"],
        &["remove", "0"],
        &["done", "1", "2"],
        &["export-json", "a", "b"],
        &["export-json", ""],
    ] {
        cli.run(args, false);
        assert!(!cli.0.join("data").exists(), "{args:?}");
    }
}

#[test]
fn bad_arguments_are_not_masked_by_a_locked_or_unreadable_database() {
    let cli = Sandbox::new("syntax_first");
    fs::create_dir(cli.0.join("data")).unwrap();
    let lock = cli.0.join("data/tasks.db.lock");
    fs::write(&lock, "writer").unwrap();
    fs::write(cli.db(), "invalid row").unwrap();
    for (args, hint) in [
        (&["add", "task", "--due", "2025-02-29"][..], "YYYY-MM-DD"),
        (&["add", "--priority", "low"], "title"),
        (&["add", "line\nbreak"], "title"),
        (&["done", "0"], "positive integer"),
        (&["remove"], "one task ID"),
        (&["export-json", "a", "b"], "too many"),
        (&["export-json", ""], "path"),
        (&["list", "extra"], "too many"),
        (&["stats", "extra"], "too many"),
        (&["typo"], "unknown command"),
    ] {
        let message = cli.run(args, false);
        assert!(message.contains(hint), "{args:?}: {message}");
    }
    assert_eq!(fs::read_to_string(lock).unwrap(), "writer");
    assert_eq!(fs::read_to_string(cli.db()).unwrap(), "invalid row");
    assert!(cli.run(&["list"], false).contains("failed to load"));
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
        &["add", "\tleading tab"],
        &["add", "trailing newline\n"],
        &["add", "  \rtitle  "],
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

#[cfg(unix)]
#[test]
fn export_accepts_valid_names_near_the_filesystem_limit() {
    let cli = Sandbox::new("long_names");
    cli.run(&["add", "学习"], true);
    let database = fs::read(cli.db()).unwrap();
    let expected = TaskManager::load_from_path(&cli.db())
        .unwrap()
        .export_json();
    for name in [
        format!("{}.json", "读".repeat(83)),
        format!("{}.json", "a".repeat(250)),
    ] {
        let snapshot = cli.0.join(&name);
        fs::write(&snapshot, "older snapshot").unwrap();
        cli.run(&["export-json", &name], true);
        assert_eq!(fs::read_to_string(snapshot).unwrap(), expected);
        assert_eq!(fs::read(cli.db()).unwrap(), database);
    }
}

#[test]
fn a_leftover_temporary_file_is_neither_reused_nor_deleted() {
    let cli = Sandbox::new("leftover");
    let pid = std::process::id();
    let destination = cli.0.join("tasks.db");
    let old = cli.0.join(format!("tasks.db.{pid}.tmp"));
    let sibling = cli.0.join(format!(".tasks-{pid}-0.tmp"));
    for file in [&old, &sibling] {
        fs::write(file, "keep").unwrap();
    }
    let mut manager = TaskManager::new();
    manager.add_task(NewTask::new("one")).unwrap();
    manager.save_to_path(&destination).unwrap();
    assert_eq!(
        TaskManager::load_from_path(&destination).unwrap().tasks(),
        manager.tasks()
    );
    for file in [&old, &sibling] {
        assert_eq!(fs::read_to_string(file).unwrap(), "keep");
    }
    assert_eq!(fs::read_dir(&cli.0).unwrap().count(), 3);
}

#[test]
fn colliding_names_cannot_turn_the_export_destination_into_a_staging_file() {
    let cli = Sandbox::new("collisions");
    let slot = |n| cli.0.join(format!(".tasks-{}-{n}.tmp", std::process::id()));
    let manager = TaskManager::new();
    for n in 1..64 {
        fs::write(slot(n), "keep").unwrap();
    }
    // Only slot 0 is free, but it is the destination itself.
    let error = manager.export_json_to_path(&slot(0)).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::AlreadyExists);
    assert!(!slot(0).exists());
    let backup = cli.0.join("backup.json");
    fs::write(&backup, "original").unwrap();
    fs::write(slot(0), "keep").unwrap();
    assert!(manager.export_json_to_path(&backup).is_err());
    assert_eq!(fs::read_to_string(backup).unwrap(), "original");
    for n in 0..64 {
        assert_eq!(fs::read_to_string(slot(n)).unwrap(), "keep");
    }
}

#[test]
fn blank_lines_are_not_rows_with_empty_fields() {
    let cli = Sandbox::new("empty_fields");
    assert!(cli.run(&["add", "  keep  "], true).contains("#1: keep\n"));
    cli.run(&["export-json"], true);
    let snapshot = cli.0.join("data/tasks.json");
    let previous = fs::read(&snapshot).unwrap();
    let row = fs::read_to_string(cli.db()).unwrap();

    // Unformatted blank lines are harmless, including in older CRLF files.
    fs::write(cli.db(), format!("\r\n  \r\n{row}\r\n")).unwrap();
    assert!(cli.run(&["list"], true).contains("keep"));
    for damaged in ["\t\t\t\t".to_string(), format!("{row}\r\n \t\t\t\t \r\n")] {
        fs::write(cli.db(), &damaged).unwrap();
        for args in [&["export-json"][..], &["add", "new"]] {
            assert!(cli.run(args, false).contains("failed to load"));
            assert_eq!(fs::read_to_string(cli.db()).unwrap(), damaged);
            assert_eq!(fs::read(&snapshot).unwrap(), previous);
        }
    }
}

#[test]
fn malformed_files_are_preserved_and_help_remains_available() {
    let cli = Sandbox::new("corrupt");
    fs::create_dir(cli.0.join("data")).unwrap();
    for contents in [
        "#last-id\t0",
        "#last-id\t+1",
        "#last-id\t4294967296",
        "#last-id\t1\textra",
        "#last-id\t3\n#last-id\t4",
        "#last-id\t1\n2\ttodo\tlow\t\tbad maximum",
        "1\ttodo\thigh\t\tkeep\n#last-id\t3",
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

#[test]
fn direct_export_protects_backups_until_the_manager_has_a_task_history() {
    let cli = Sandbox::new("first_snapshot");
    let backup = cli.0.join("backup.json");
    let mut manager = TaskManager::new();
    manager.add_task(NewTask::new("keep")).unwrap();
    manager.export_json_to_path(&backup).unwrap();
    let original = fs::read(&backup).unwrap();
    fs::create_dir(cli.0.join("data")).unwrap();

    for blank in [None, Some(""), Some("  \r\n"), Some("\u{3000}")] {
        if let Some(content) = blank {
            fs::write(cli.db(), content).unwrap();
        }
        let empty = TaskManager::load_from_path(&cli.db()).unwrap();
        let err = empty.export_json_to_path(&backup).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read(&backup).unwrap(), original);
    }

    manager.remove_task(1).unwrap();
    manager.save_to_path(&cli.db()).unwrap();
    let cleared = TaskManager::load_from_path(&cli.db()).unwrap();
    cleared.export_json_to_path(&backup).unwrap();
    assert_eq!(fs::read_to_string(backup).unwrap(), r#"{"tasks":[]}"#);
}

#[test]
fn concurrent_first_snapshots_claim_a_new_path_only_once() {
    use std::sync::Barrier;
    use std::thread;

    let cli = Sandbox::new("first_writers");
    let path = cli.0.join("new.json");
    let start = Barrier::new(8);
    let mut successes = 0;
    thread::scope(|scope| {
        let writers = (0..8)
            .map(|_| {
                scope.spawn(|| {
                    start.wait();
                    TaskManager::new().export_json_to_path(&path)
                })
            })
            .collect::<Vec<_>>();
        for writer in writers {
            match writer.join().unwrap() {
                Ok(()) => successes += 1,
                Err(error) => assert_eq!(error.kind(), std::io::ErrorKind::AlreadyExists),
            }
        }
    });
    assert_eq!(successes, 1);
    assert_eq!(fs::read_to_string(path).unwrap(), r#"{"tasks":[]}"#);
    assert_eq!(fs::read_dir(&cli.0).unwrap().count(), 1);
}

#[test]
fn a_missing_database_cannot_erase_an_existing_snapshot() {
    let cli = Sandbox::new("missing_database");
    cli.run(&["add", "keep"], true);
    cli.run(&["export-json"], true);
    cli.run(&["export-json", "backup.json"], true);
    let snapshot = cli.0.join("data/tasks.json");
    let backup = cli.0.join("backup.json");
    let previous = fs::read(&snapshot).unwrap();
    let detached = cli.0.join("detached.db");
    fs::rename(cli.db(), &detached).unwrap();

    for args in [
        &["export-json"][..],
        &["export-json", "backup.json"],
        &["export-json", "new/../backup.json"],
    ] {
        let message = cli.run(args, false);
        assert!(message.contains("tasks.db") && message.contains("missing"));
        assert_eq!(fs::read(&snapshot).unwrap(), previous);
        assert_eq!(fs::read(&backup).unwrap(), previous);
        assert!(!cli.db().exists());
        assert!(!cli.0.join("data/tasks.db.lock").exists());
    }

    // A new destination and an intentionally emptied database are still valid.
    cli.run(&["export-json", "first.json"], true);
    let empty = r#"{"tasks":[]}"#;
    assert_eq!(fs::read_to_string(cli.0.join("first.json")).unwrap(), empty);
    fs::rename(detached, cli.db()).unwrap();
    cli.run(&["remove", "1"], true);
    cli.run(&["export-json"], true);
    assert_eq!(fs::read_to_string(snapshot).unwrap(), empty);
}

#[test]
fn a_truncated_database_cannot_erase_an_existing_snapshot() {
    let cli = Sandbox::new("truncated_database");
    cli.run(&["add", "keep"], true);
    cli.run(&["export-json"], true);
    cli.run(&["export-json", "backup.json"], true);
    let snapshot = cli.0.join("data/tasks.json");
    let backup = cli.0.join("backup.json");
    let previous = fs::read(&snapshot).unwrap();

    for blank in ["", "   ", "\r\n \r\n", "\u{3000}\n"] {
        fs::write(cli.db(), blank).unwrap();
        assert_eq!(cli.run(&["list"], true), "No tasks found\n");
        for args in [
            &["export-json"][..],
            &["export-json", "backup.json"],
            &["export-json", "new/../backup.json"],
        ] {
            assert!(cli.run(args, false).contains("no task history"));
            assert_eq!(fs::read(&snapshot).unwrap(), previous);
            assert_eq!(fs::read(&backup).unwrap(), previous);
            assert_eq!(fs::read_to_string(cli.db()).unwrap(), blank);
            assert!(!cli.0.join("data/tasks.db.lock").exists());
        }
    }
    // Old empty files are readable. A fresh path still accepts an empty snapshot.
    cli.run(&["export-json", "new.json"], true);
    assert_eq!(
        fs::read_to_string(cli.0.join("new.json")).unwrap(),
        r#"{"tasks":[]}"#
    );
    // Removing the final task explicitly leaves its ID in the database.
    cli.run(&["add", "replacement"], true);
    cli.run(&["remove", "1"], true);
    cli.run(&["export-json"], true);
    assert_eq!(fs::read_to_string(snapshot).unwrap(), r#"{"tasks":[]}"#);
}

#[test]
fn a_database_directory_cannot_replace_a_previous_export() {
    let cli = Sandbox::new("directory_db");
    fs::create_dir_all(cli.db()).unwrap();
    let backup = cli.0.join("backup.json");
    fs::write(&backup, "last good export").unwrap();
    let message = cli.run(&["export-json", "backup.json"], false);
    assert!(message.contains("regular file"), "{message}");
    assert_eq!(fs::read_to_string(backup).unwrap(), "last good export");
    assert!(!cli.0.join("data/tasks.db.lock").exists());
}

#[cfg(unix)]
#[test]
fn a_device_link_cannot_be_mistaken_for_an_empty_database() {
    use std::os::unix::fs::symlink;

    let cli = Sandbox::new("device_db");
    cli.run(&["add", "keep"], true);
    cli.run(&["export-json"], true);
    let backup = cli.0.join("data/tasks.json");
    let previous = fs::read(&backup).unwrap();
    let original = cli.0.join("original.db");
    fs::rename(cli.db(), &original).unwrap();
    symlink("/dev/null", cli.db()).unwrap();
    for args in [&["list"][..], &["export-json"], &["add", "new"]] {
        let message = cli.run(args, false);
        assert!(message.contains("regular file"), "{message}");
        assert_eq!(fs::read(&backup).unwrap(), previous);
        assert!(!cli.0.join("data/tasks.db.lock").exists());
    }
    assert!(cli.db().is_symlink());
    fs::remove_file(cli.db()).unwrap();
    symlink(original, cli.db()).unwrap();
    cli.run(&["export-json"], true);
    assert_eq!(fs::read(&backup).unwrap(), previous);
}

#[test]
fn newly_created_export_directories_cannot_hide_the_database() {
    let cli = Sandbox::new("new_dir");
    cli.run(&["add", "keep"], true);
    let before = fs::read(cli.db()).unwrap();
    for alias in [
        "data/new_dir/../tasks.db",
        "new/sub/../../data/tasks.db",
        "data/new/../.././data/tasks.db",
    ] {
        assert!(cli.run(&["export-json", alias], false).contains("database"));
        assert_eq!(fs::read(cli.db()).unwrap(), before, "{alias}");
        assert!(cli.run(&["list"], true).contains("keep"));
    }
    cli.run(&["export-json", "data/reports/../snapshot.json"], true);
    assert!(cli.0.join("data/snapshot.json").is_file());
}

#[cfg(unix)]
#[test]
fn database_symlinks_cannot_be_overwritten_via_their_targets() {
    use std::os::unix::fs::symlink;

    let cli = Sandbox::new("linked_db");
    fs::create_dir(cli.0.join("data")).unwrap();
    let target = cli.0.join("tasks.tsv");
    symlink(&target, cli.db()).unwrap();
    cli.run(&["export-json", "tasks.tsv"], false);
    assert!(!target.exists());

    let before = "1\ttodo\tmedium\t\tkeep";
    fs::write(&target, before).unwrap();
    cli.run(&["export-json", "new_dir/../tasks.tsv"], false);
    assert_eq!(fs::read_to_string(&target).unwrap(), before);
    assert!(cli.run(&["list"], true).contains("keep"));
}

#[test]
fn invalid_in_memory_records_cannot_replace_a_valid_file() {
    let cli = Sandbox::new("invalid_records");
    cli.run(&["add", "keep"], true);
    cli.run(&["export-json"], true);
    let before = fs::read(cli.db()).unwrap();
    let snapshot = cli.0.join("data/tasks.json");
    let previous = fs::read(&snapshot).unwrap();
    let new_dir = cli.0.join("new");
    let task = |id, title: &str| Task::new(id, title, Priority::Low, None);
    for records in [
        vec![task(0, "zero")],
        vec![task(1, "first"), task(1, "duplicate")],
        vec![task(1, "")],
        vec![task(1, "   ")],
        vec![task(1, "new\nline")],
        vec![task(1, "extra\tcolumn")],
        vec![task(1, "trailing\r")],
    ] {
        let input = TaskManager::from_tasks(records);
        let error = input.save_to_path(&cli.db()).unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
        assert_eq!(fs::read(cli.db()).unwrap(), before);

        for path in [&snapshot, &new_dir.join("tasks.json")] {
            let error = input.export_json_to_path(path).unwrap_err();
            assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
        }
        assert_eq!(fs::read(&snapshot).unwrap(), previous);
        assert!(!new_dir.exists());
    }
}

#[cfg(unix)]
#[test]
fn a_closed_output_pipe_never_turns_a_saved_change_into_a_failed_command() {
    use std::os::fd::OwnedFd;
    use std::os::unix::net::UnixStream;
    use std::process::Stdio;

    let cli = Sandbox::new("closed_pipe");
    for args in [
        &["add", "one"][..],
        &["done", "1"],
        &["export-json"],
        &["list"],
        &["stats"],
        &["search", "one"],
        &["remove", "1"],
        &["help"],
    ] {
        let (sender, receiver) = UnixStream::pair().unwrap();
        drop(receiver);
        let output = Command::new(env!("CARGO_BIN_EXE_capstone_task_manager"))
            .current_dir(&cli.0)
            .args(args)
            .stdout(Stdio::from(OwnedFd::from(sender)))
            .output()
            .unwrap();
        assert!(
            output.status.success() && output.stderr.is_empty(),
            "{args:?} {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(!cli.0.join("data/tasks.db.lock").exists());
    }
    let snapshot = fs::read_to_string(cli.0.join("data/tasks.json")).unwrap();
    assert!(snapshot.contains(r#""status":"done""#));
    assert_eq!(cli.run(&["list"], true), "No tasks found\n");
    assert!(cli.run(&["add", "two"], true).contains("#2"));
}

#[cfg(unix)]
#[test]
fn non_utf8_arguments_report_errors_without_panicking() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let cli = Sandbox::new("utf8");
    cli.run(&["add", "keep"], true);
    let before = fs::read(cli.db()).unwrap();
    for (binary, command, code) in [
        (
            env!("CARGO_BIN_EXE_capstone_task_manager"),
            "export-json",
            1,
        ),
        (env!("CARGO_BIN_EXE_rust_learning_project"), "show", 2),
    ] {
        let output = Command::new(binary)
            .current_dir(&cli.0)
            .arg(command)
            .arg(OsStr::from_bytes(b"invalid-\xff"))
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(code));
        assert!(String::from_utf8(output.stderr).unwrap().contains("UTF-8"));
    }
    assert_eq!(fs::read(cli.db()).unwrap(), before);
}

#[test]
fn concurrent_adds_keep_every_acknowledged_task_and_unique_ids() {
    use std::sync::Barrier;
    use std::thread;

    let cli = Sandbox::new("writers");
    let writers = 12;
    let gate = Barrier::new(writers);
    thread::scope(|scope| {
        for index in 0..writers {
            let gate = &gate;
            let cli = &cli;
            scope.spawn(move || {
                let title = format!("task-{index}");
                gate.wait();
                cli.run(&["add", &title], true);
            });
        }
    });

    let saved = TaskManager::load_from_path(&cli.db()).unwrap();
    assert_eq!(saved.tasks().len(), writers);
    for (index, task) in saved.tasks().iter().enumerate() {
        assert_eq!(task.id as usize, index + 1);
        let title = format!("task-{index}");
        assert!(saved.tasks().iter().any(|t| t.title == title));
    }
    assert!(!cli.0.join("data/tasks.db.lock").exists());
}

#[test]
fn existing_write_lock_is_respected_and_keeps_reads_available() {
    let cli = Sandbox::new("locked");
    cli.run(&["add", "keep"], true);
    let before = fs::read(cli.db()).unwrap();
    let lock = cli.0.join("data/tasks.db.lock");
    fs::write(&lock, "another writer").unwrap();
    assert!(cli.run(&["list"], true).contains("keep"));
    assert!(cli.run(&["remove", "1"], false).contains("tasks.db.lock"));
    assert_eq!(fs::read(cli.db()).unwrap(), before);
    assert_eq!(fs::read_to_string(&lock).unwrap(), "another writer");

    fs::remove_file(&lock).unwrap();
    cli.run(&["export-json", "data/new/../tasks.db.lock"], false);
    assert!(!lock.exists());
    cli.run(&["done", "99"], false);
    assert!(!lock.exists());
    cli.run(&["done", "1"], true);
    assert!(cli.run(&["list"], true).contains("[DONE]"));
}
