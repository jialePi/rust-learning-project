use std::fmt::{Display, Formatter};
use std::fs;
use std::io;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskStatus {
    Todo,
    Done,
}

impl TaskStatus {
    pub fn from_storage(value: &str) -> Option<Self> {
        match value {
            "todo" => Some(Self::Todo),
            "done" => Some(Self::Done),
            _ => None,
        }
    }

    pub fn as_storage(&self) -> &'static str {
        match self {
            Self::Todo => "todo",
            Self::Done => "done",
        }
    }
}

impl Display for TaskStatus {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Todo => write!(f, "TODO"),
            Self::Done => write!(f, "DONE"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Priority {
    Low,
    Medium,
    High,
}

impl Priority {
    pub fn from_storage(value: &str) -> Option<Self> {
        match value {
            "low" => Some(Self::Low),
            "medium" => Some(Self::Medium),
            "high" => Some(Self::High),
            _ => None,
        }
    }

    pub fn as_storage(&self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
        }
    }
}

impl Display for Priority {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Low => write!(f, "Low"),
            Self::Medium => write!(f, "Medium"),
            Self::High => write!(f, "High"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DueDate(String);

impl DueDate {
    pub fn parse(raw: &str) -> Result<Self, String> {
        if is_valid_due_date(raw) {
            Ok(Self(raw.to_string()))
        } else {
            Err(String::from("due date must be in YYYY-MM-DD format"))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Display for DueDate {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

fn is_valid_due_date(raw: &str) -> bool {
    let bytes = raw.as_bytes();
    if bytes.len() != 10 {
        return false;
    }

    for (index, byte) in bytes.iter().enumerate() {
        let should_be_dash = index == 4 || index == 7;
        if should_be_dash {
            if *byte != b'-' {
                return false;
            }
        } else if !byte.is_ascii_digit() {
            return false;
        }
    }

    let month = raw[5..7].parse::<u32>().ok();
    let day = raw[8..10].parse::<u32>().ok();

    matches!(month, Some(1..=12)) && matches!(day, Some(1..=31))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub status: TaskStatus,
    pub priority: Priority,
    pub due_date: Option<DueDate>,
}

impl Task {
    pub fn new(
        id: u32,
        title: impl Into<String>,
        priority: Priority,
        due_date: Option<DueDate>,
    ) -> Self {
        Self {
            id,
            title: title.into(),
            status: TaskStatus::Todo,
            priority,
            due_date,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewTask {
    pub title: String,
    pub priority: Priority,
    pub due_date: Option<DueDate>,
}

impl NewTask {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            priority: Priority::Medium,
            due_date: None,
        }
    }

    pub fn with_priority(mut self, priority: Priority) -> Self {
        self.priority = priority;
        self
    }

    pub fn with_due_date(mut self, due_date: Option<DueDate>) -> Self {
        self.due_date = due_date;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskStats {
    pub total: usize,
    pub completed: usize,
    pub pending: usize,
    pub high_priority_pending: usize,
}

#[derive(Debug, Default)]
pub struct TaskManager {
    tasks: Vec<Task>,
    next_id: u32,
}

impl TaskManager {
    pub fn new() -> Self {
        Self {
            tasks: Vec::new(),
            next_id: 1,
        }
    }

    pub fn from_tasks(tasks: Vec<Task>) -> Self {
        let next_id = tasks.iter().map(|task| task.id).max().unwrap_or(0) + 1;
        Self { tasks, next_id }
    }

    pub fn tasks(&self) -> &[Task] {
        &self.tasks
    }

    pub fn add_task(&mut self, new_task: NewTask) -> Result<&Task, String> {
        let trimmed = new_task.title.trim();
        if trimmed.is_empty() {
            return Err(String::from("task title cannot be empty"));
        }

        let task = Task::new(
            self.next_id,
            trimmed,
            new_task.priority,
            new_task.due_date,
        );
        self.tasks.push(task);
        self.next_id += 1;

        Ok(self.tasks.last().expect("task was just pushed"))
    }

    pub fn complete_task(&mut self, id: u32) -> Result<(), String> {
        match self.tasks.iter_mut().find(|task| task.id == id) {
            Some(task) => {
                task.status = TaskStatus::Done;
                Ok(())
            }
            None => Err(format!("task with id={id} not found")),
        }
    }

    pub fn remove_task(&mut self, id: u32) -> Result<Task, String> {
        let index = self
            .tasks
            .iter()
            .position(|task| task.id == id)
            .ok_or_else(|| format!("task with id={id} not found"))?;

        Ok(self.tasks.remove(index))
    }

    pub fn search(&self, keyword: &str) -> Vec<&Task> {
        let keyword = keyword.trim().to_lowercase();
        if keyword.is_empty() {
            return self.tasks.iter().collect();
        }

        self.tasks
            .iter()
            .filter(|task| task.title.to_lowercase().contains(&keyword))
            .collect()
    }

    pub fn stats(&self) -> TaskStats {
        let completed = self
            .tasks
            .iter()
            .filter(|task| task.status == TaskStatus::Done)
            .count();
        let high_priority_pending = self
            .tasks
            .iter()
            .filter(|task| task.status == TaskStatus::Todo && task.priority == Priority::High)
            .count();

        TaskStats {
            total: self.tasks.len(),
            completed,
            pending: self.tasks.len().saturating_sub(completed),
            high_priority_pending,
        }
    }

    pub fn render(&self) -> String {
        self.render_tasks(self.tasks.iter().collect())
    }

    pub fn render_search(&self, keyword: &str) -> String {
        self.render_tasks(self.search(keyword))
    }

    fn render_tasks(&self, tasks: Vec<&Task>) -> String {
        if tasks.is_empty() {
            return String::from("No tasks found");
        }

        tasks
            .iter()
            .map(|task| {
                let due = task
                    .due_date
                    .as_ref()
                    .map(|date| date.as_str())
                    .unwrap_or("-");
                format!(
                    "#{} [{}] ({}) due:{} {}",
                    task.id, task.status, task.priority, due, task.title
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn export_json(&self) -> String {
        let items = self
            .tasks
            .iter()
            .map(|task| {
                let due = match &task.due_date {
                    Some(date) => format!("\"{}\"", escape_json(date.as_str())),
                    None => String::from("null"),
                };
                format!(
                    "{{\"id\":{},\"title\":\"{}\",\"status\":\"{}\",\"priority\":\"{}\",\"due_date\":{}}}",
                    task.id,
                    escape_json(&task.title),
                    task.status.as_storage(),
                    task.priority.as_storage(),
                    due
                )
            })
            .collect::<Vec<_>>()
            .join(",");

        format!("{{\"tasks\":[{items}]}}")
    }

    pub fn export_json_to_path(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, self.export_json())
    }

    pub fn save_to_path(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let content = self
            .tasks
            .iter()
            .map(|task| {
                let title = task.title.replace('\t', "    ").replace('\n', " ");
                let due = task
                    .due_date
                    .as_ref()
                    .map(|date| date.as_str())
                    .unwrap_or("");
                format!(
                    "{}\t{}\t{}\t{}\t{}",
                    task.id,
                    task.status.as_storage(),
                    task.priority.as_storage(),
                    due,
                    title
                )
            })
            .collect::<Vec<_>>()
            .join("\n");

        fs::write(path, content)
    }

    pub fn load_from_path(path: &Path) -> io::Result<Self> {
        if !path.exists() {
            return Ok(Self::new());
        }

        let content = fs::read_to_string(path)?;
        let mut tasks = Vec::new();

        for line in content.lines().filter(|line| !line.trim().is_empty()) {
            let mut parts = line.splitn(5, '\t');
            let id = parts
                .next()
                .and_then(|raw| raw.parse::<u32>().ok())
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid task id"))?;
            let status = parts
                .next()
                .and_then(TaskStatus::from_storage)
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid task status"))?;
            let priority = parts
                .next()
                .and_then(Priority::from_storage)
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid priority"))?;
            let due_date = match parts.next() {
                Some("") => None,
                Some(value) => Some(
                    DueDate::parse(value)
                        .map_err(|message| io::Error::new(io::ErrorKind::InvalidData, message))?,
                ),
                None => {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "missing due date field",
                    ))
                }
            };
            let title = parts
                .next()
                .map(str::to_string)
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "missing task title"))?;

            tasks.push(Task {
                id,
                title,
                status,
                priority,
                due_date,
            });
        }

        Ok(Self::from_tasks(tasks))
    }
}

fn escape_json(raw: &str) -> String {
    raw.replace('\\', "\\\\").replace('"', "\\\"")
}
