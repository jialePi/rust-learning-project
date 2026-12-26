use rust_learning_project::capstone::task_tracker::{
    DueDate, NewTask, Priority, TaskManager, TaskStatus,
};
use rust_learning_project::fundamentals::{
    add, checked_factorial, describe_score, factorial, first_word,
};
use rust_learning_project::intermediate::{
    half_of_even, largest, longest, parse_number, word_frequency,
};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_file(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time before epoch")
        .as_nanos();

    std::env::temp_dir().join(format!("rust_learning_project_{name}_{nanos}.db"))
}

#[test]
fn examples_accept_an_early_pipe_close_and_report_other_output_errors() {
    use rust_learning_project::write_example;
    use std::io::{ErrorKind, Write};

    assert!(write_example(|_| Ok(())).is_ok());
    assert!(write_example(|_| Err(ErrorKind::BrokenPipe.into())).is_ok());
    let mut full = [0_u8; 0];
    let result = write_example(|_| writeln!(&mut full[..], "lesson"));
    assert!(result.unwrap_err().contains("cannot write example output"));
}

#[test]
fn fundamentals_work() {
    assert_eq!(add(2, 3), 5);
    assert_eq!(describe_score(95), "excellent");
    assert_eq!(describe_score(61), "pass");
    assert_eq!(describe_score(10), "fail");
    assert_eq!(first_word("hello rust"), "hello");
    assert_eq!(factorial(0), 1);
    assert_eq!(factorial(5), 120);
}

#[test]
fn addition_preserves_the_signed_limits_and_cancellation() {
    assert_eq!(add(i32::MAX - 1, 1), i32::MAX);
    assert_eq!(add(i32::MIN + 1, -1), i32::MIN);
    assert_eq!(add(i32::MAX, i32::MIN), -1);
}

#[test]
#[should_panic(expected = "sum exceeds i32")]
fn addition_never_wraps_at_the_positive_limit() {
    add(i32::MAX, 1);
}

#[test]
#[should_panic(expected = "sum exceeds i32")]
fn addition_never_wraps_at_the_negative_limit() {
    add(i32::MIN, -1);
}

#[test]
fn factorial_checks_the_u32_boundary_before_multiplying() {
    for (n, exact) in [(0, 1), (1, 1), (5, 120), (12, 479_001_600)] {
        assert_eq!(checked_factorial(n), Some(exact));
        assert_eq!(factorial(n), exact);
    }
    for n in [13, 34, u32::MAX] {
        assert_eq!(checked_factorial(n), None);
    }
}

#[test]
#[should_panic(expected = "factorial exceeds u32")]
fn factorial_never_returns_a_wrapped_value() {
    factorial(34);
}

#[test]
fn intermediate_helpers_work() {
    assert_eq!(parse_number("42").unwrap(), 42);
    assert!(parse_number("xx").is_err());
    assert_eq!(half_of_even("18").unwrap(), 9);
    assert!(half_of_even("9").is_err());
    assert_eq!(largest(&[1, 8, 3]), Some(&8));
    assert_eq!(largest::<i32>(&[]), None);
    assert_eq!(longest("rust", "ownership"), "ownership");
}

#[test]
fn maximum_borrows_the_first_tie_and_rejects_unordered_comparisons() {
    let words = [String::from("rust"), String::from("rust")];
    assert!(std::ptr::eq(largest(&words).unwrap(), &words[0]));
    assert_eq!(largest(&[-3.0, -1.5, -2.0]), Some(&-1.5));
    assert_eq!(largest(&[f64::NAN]), None);
    assert_eq!(largest(&[f64::NAN, 2.0]), None);
    assert_eq!(largest(&[1.0, f64::NAN, 2.0]), None);
}

#[test]
fn maximum_can_follow_two_incomparable_items() {
    use std::cmp::Ordering;

    // A frame fits another frame if both dimensions fit without rotation.
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct Frame(u32, u32);

    impl PartialOrd for Frame {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            if self == other {
                Some(Ordering::Equal)
            } else if self.0 <= other.0 && self.1 <= other.1 {
                Some(Ordering::Less)
            } else if self.0 >= other.0 && self.1 >= other.1 {
                Some(Ordering::Greater)
            } else {
                None
            }
        }
    }

    let wide = Frame(3, 2);
    let tall = Frame(2, 3);
    let square = Frame(3, 3);
    assert_eq!(largest(&[wide, tall]), None);
    for frames in [
        [wide, tall, square],
        [square, tall, wide],
        [tall, square, wide],
    ] {
        assert_eq!(largest(&frames), Some(&square));
    }
}

#[test]
fn word_frequency_is_case_insensitive() {
    let frequency = word_frequency("Rust rust ownership Borrow");
    assert_eq!(frequency.get("rust"), Some(&2));
    assert_eq!(frequency.get("ownership"), Some(&1));
    assert_eq!(frequency.get("borrow"), Some(&1));
}

#[test]
fn task_manager_add_complete_remove_and_stats() {
    let mut manager = TaskManager::new();
    manager
        .add_task(
            NewTask::new("学习所有权")
                .with_priority(Priority::High)
                .with_due_date(Some(DueDate::parse("2026-05-01").unwrap())),
        )
        .unwrap();
    manager.add_task(NewTask::new("完成第一个项目")).unwrap();
    manager.complete_task(1).unwrap();

    let stats = manager.stats();
    assert_eq!(stats.total, 2);
    assert_eq!(stats.completed, 1);
    assert_eq!(stats.pending, 1);
    assert_eq!(stats.high_priority_pending, 0);
    assert_eq!(manager.tasks()[0].status, TaskStatus::Done);
    assert_eq!(manager.tasks()[0].priority, Priority::High);

    let removed = manager.remove_task(2).unwrap();
    assert_eq!(removed.title, "完成第一个项目");
    assert_eq!(manager.tasks().len(), 1);
}

#[test]
fn task_manager_persists_to_disk() {
    let path = temp_file("tasks");
    let mut manager = TaskManager::new();
    manager
        .add_task(
            NewTask::new("写 README")
                .with_priority(Priority::Low)
                .with_due_date(Some(DueDate::parse("2026-04-30").unwrap())),
        )
        .unwrap();
    manager.complete_task(1).unwrap();
    manager.save_to_path(&path).unwrap();

    let loaded = TaskManager::load_from_path(&path).unwrap();
    assert_eq!(loaded.tasks().len(), 1);
    assert_eq!(loaded.tasks()[0].status, TaskStatus::Done);
    assert_eq!(loaded.tasks()[0].title, "写 README");
    assert_eq!(loaded.tasks()[0].priority, Priority::Low);
    assert_eq!(
        loaded.tasks()[0].due_date.as_ref().unwrap().as_str(),
        "2026-04-30"
    );

    std::fs::remove_file(path).ok();
}

#[test]
fn task_manager_search_and_export_json_work() {
    let mut manager = TaskManager::new();
    manager
        .add_task(NewTask::new("learn rust ownership").with_priority(Priority::High))
        .unwrap();
    manager
        .add_task(NewTask::new("build cli project").with_priority(Priority::Medium))
        .unwrap();

    let search_results = manager.search("ownership");
    assert_eq!(search_results.len(), 1);
    assert_eq!(search_results[0].title, "learn rust ownership");

    let json = manager.export_json();
    assert!(json.contains("\"tasks\""));
    assert!(json.contains("\"priority\":\"high\""));
    assert!(json.contains("\"title\":\"learn rust ownership\""));
}
