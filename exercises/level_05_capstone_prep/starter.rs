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
        todo!("构造一个默认待办状态的任务")
    }

    fn is_done(&self) -> bool {
        todo!("当 status 为 Done 时返回 true")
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
