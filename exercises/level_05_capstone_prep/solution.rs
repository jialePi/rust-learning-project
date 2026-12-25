#[derive(Debug, Clone, PartialEq, Eq)]
enum TaskStatus {
    Todo,
    Done,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Task {
    id: u32,
    title: String,
    status: TaskStatus,
}

impl Task {
    fn new(id: u32, title: &str) -> Self {
        Self {
            id,
            title: title.to_string(),
            status: TaskStatus::Todo,
        }
    }

    fn is_done(&self) -> bool {
        self.status == TaskStatus::Done
    }
}

#[cfg(not(test))]
fn main() {
    let task = Task::new(1, "finish rust capstone");
    println!("{task:?}");
    println!("done? {}", task.is_done());
}

#[cfg(test)]
mod checks;
