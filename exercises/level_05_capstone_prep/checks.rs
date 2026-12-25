use super::*;

#[test]
fn new_task_keeps_its_id_and_owns_the_title() {
    let task = {
        let title = String::from("学习 Rust");
        Task::new(42, &title)
    };
    assert_eq!(task.id, 42);
    assert_eq!(task.title, "学习 Rust");
    assert_eq!(task.status, TaskStatus::Todo);
}

#[test]
fn is_done_tracks_the_current_status() {
    let mut task = Task::new(7, "Review");
    assert!(!task.is_done());
    task.status = TaskStatus::Done;
    assert!(task.is_done());
}
