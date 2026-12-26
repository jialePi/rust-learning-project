use std::collections::HashSet;
use std::fmt::{Display, Formatter, Write as _};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const LAST_ID_PREFIX: &str = "#last-id\t";

// Keep the original import path available to task manager clients.
pub use crate::TerminalText;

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
            Err(String::from(
                "due date must be a valid date in YYYY-MM-DD format",
            ))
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

    // Every byte is now an ASCII digit or one of the two separators.
    let year = raw[..4].parse::<u32>().unwrap();
    let month = raw[5..7].parse::<u32>().unwrap();
    let day = raw[8..].parse::<u32>().unwrap();
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let last_day = match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        _ => return false,
    };
    year > 0 && (1..=last_day).contains(&day)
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

    /// Check input before opening a database. The manager also applies these
    /// checks when adding the task because callers can change the public fields.
    pub fn validate(&self) -> Result<(), String> {
        if self.title.trim().is_empty() {
            return Err(String::from("task title cannot be empty"));
        }
        if self.title.contains(['\t', '\n', '\r']) {
            return Err(String::from(
                "task title cannot contain tabs or line breaks",
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskStats {
    pub total: usize,
    pub completed: usize,
    pub pending: usize,
    pub high_priority_pending: usize,
}

#[derive(Debug)]
pub struct TaskManager {
    tasks: Vec<Task>,
    last_id: u32,
}

impl Default for TaskManager {
    fn default() -> Self {
        Self::new()
    }
}

impl TaskManager {
    pub fn new() -> Self {
        Self {
            tasks: Vec::new(),
            last_id: 0,
        }
    }

    /// Starts a new ID sequence from the largest supplied ID. Use
    /// [`Self::load_from_path`] to retain the IDs of previously deleted tasks.
    pub fn from_tasks(tasks: Vec<Task>) -> Self {
        let last_id = tasks.iter().map(|task| task.id).max().unwrap_or(0);
        Self { tasks, last_id }
    }

    pub fn tasks(&self) -> &[Task] {
        &self.tasks
    }

    /// A deleted last task still leaves an assigned ID. A new or blank
    /// database has no such evidence that its empty list was intentional.
    pub fn has_task_history(&self) -> bool {
        self.last_id != 0
    }

    pub fn add_task(&mut self, new_task: NewTask) -> Result<&Task, String> {
        new_task.validate()?;
        let trimmed = new_task.title.trim();
        let id = self
            .last_id
            .checked_add(1)
            .ok_or("no more task IDs available")?;
        let task = Task::new(id, trimmed, new_task.priority, new_task.due_date);
        self.tasks.push(task);
        self.last_id = id;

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

    /// Match a trimmed substring using Unicode lowercase and treating the two
    /// lowercase forms of Greek sigma alike. An empty query returns all tasks.
    pub fn search(&self, keyword: &str) -> Vec<&Task> {
        let keyword = search_key(keyword.trim());
        if keyword.is_empty() {
            return self.tasks.iter().collect();
        }

        self.tasks
            .iter()
            .filter(|task| search_key(&task.title).contains(&keyword))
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
                    task.id,
                    task.status,
                    task.priority,
                    due,
                    TerminalText(&task.title)
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Serialize in-memory values as JSON, including any unchecked records
    /// supplied to [`Self::from_tasks`]. Use [`Self::export_json_to_path`] to
    /// validate the records before replacing a snapshot.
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

    // Both file formats need the same valid titles and unique, positive IDs.
    fn validated_ids(&self) -> io::Result<HashSet<u32>> {
        let mut ids = HashSet::new();
        for task in &self.tasks {
            validate_record(task.id, &task.title, &mut ids, io::ErrorKind::InvalidInput)?;
        }
        Ok(ids)
    }

    /// Export a snapshot using the same record checks as [`Self::save_to_path`].
    /// Invalid records return [`io::ErrorKind::InvalidInput`] before any file I/O.
    /// A manager without [task history](Self::has_task_history) can only create
    /// a new snapshot. This requires hard links on the destination filesystem.
    /// Removing the last task explicitly still allows replacing an old snapshot.
    pub fn export_json_to_path(&self, path: &Path) -> io::Result<()> {
        self.validated_ids()?;
        let mode = if self.has_task_history() {
            WriteMode::Replace
        } else {
            WriteMode::CreateNew
        };
        write_file(path, &self.export_json(), mode)
    }

    pub fn save_to_path(&self, path: &Path) -> io::Result<()> {
        let ids = self.validated_ids()?;
        let mut rows = self
            .tasks
            .iter()
            .map(|task| {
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
                    task.title
                )
            })
            .collect::<Vec<_>>();

        // Keep ordinary task files unchanged. Only a deleted maximum needs
        // extra state, saved in the same atomic replacement as the rows.
        if self.last_id != 0 && !ids.contains(&self.last_id) {
            rows.insert(0, format!("{LAST_ID_PREFIX}{}", self.last_id));
        }
        write_file(path, &rows.join("\n"), WriteMode::Replace)
    }

    pub fn load_from_path(path: &Path) -> io::Result<Self> {
        // Follow links to regular files, but never treat a device as an empty
        // database or wait for a named pipe while holding the CLI write lock.
        match fs::metadata(path) {
            Ok(metadata) if metadata.is_file() => {}
            Ok(_) => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "expected a regular file for the task database",
                ));
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound && !path.is_symlink() => {
                return Ok(Self::new());
            }
            Err(error) => return Err(error),
        }
        let content = fs::read_to_string(path)?;
        let mut ids = HashSet::new();
        let mut tasks = Vec::new();

        let mut lines = content
            .lines()
            // Even a row of empty fields has tab separators and must be validated.
            .filter(|line| !line.trim().is_empty() || line.contains('\t'))
            .peekable();
        let mut saved_last_id = None;
        if let Some(raw) = lines
            .peek()
            .and_then(|line| line.strip_prefix(LAST_ID_PREFIX))
        {
            let id = raw
                .parse::<u32>()
                .ok()
                .filter(|&id| id > 0 && raw.bytes().all(|c| c.is_ascii_digit()))
                .ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidData, "invalid last task id")
                })?;
            saved_last_id = Some(id);
            lines.next();
        }
        for line in lines {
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
                    ));
                }
            };
            let title = parts
                .next()
                .map(str::to_string)
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid task title"))?;

            validate_record(id, &title, &mut ids, io::ErrorKind::InvalidData)?;
            tasks.push(Task {
                id,
                title,
                status,
                priority,
                due_date,
            });
        }

        let mut manager = Self::from_tasks(tasks);
        if let Some(id) = saved_last_id {
            if id < manager.last_id {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "last task id is smaller than an existing task id",
                ));
            }
            manager.last_id = id;
        }
        Ok(manager)
    }
}

// Lowercasing "ΟΣ" yields "ος", but lowercasing the substring "Σ" yields "σ".
// Keep the comparison independent of whether the letter ends a word.
fn search_key(text: &str) -> String {
    let lower = text.to_lowercase();
    if lower.contains('ς') {
        lower.replace('ς', "σ")
    } else {
        lower
    }
}

// Apply the same record rules to parsed rows and values supplied through from_tasks.
fn validate_record(
    id: u32,
    title: &str,
    ids: &mut HashSet<u32>,
    kind: io::ErrorKind,
) -> io::Result<()> {
    if id == 0 || !ids.insert(id) {
        return Err(io::Error::new(kind, "invalid or duplicate task id"));
    }
    if title.trim().is_empty() || title.contains(['\t', '\r', '\n']) {
        return Err(io::Error::new(kind, "invalid task title"));
    }
    Ok(())
}

fn create_temporary_file(path: &Path) -> io::Result<(PathBuf, fs::File)> {
    // Appending a suffix can exceed the filesystem's limit for a valid filename.
    // Keep the temporary file on the same filesystem as the destination.
    let pid = std::process::id();
    for attempt in 0..64 {
        let name = format!(".tasks-{pid}-{attempt}.tmp");
        if path
            .file_name()
            .is_some_and(|target| target.eq_ignore_ascii_case(&name))
        {
            continue;
        }
        let temp = path.with_file_name(name);
        match fs::File::create_new(&temp) {
            Ok(file) => return Ok((temp, file)),
            // Never truncate a leftover file or a concurrent caller's pending write.
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "no available temporary filename for saving tasks",
    ))
}

enum WriteMode {
    Replace,
    CreateNew,
}

// Write next to the destination so a failed write leaves the old file intact.
fn write_file(path: &Path, content: &str, mode: WriteMode) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let permissions = match fs::symlink_metadata(path) {
        Ok(_) if matches!(mode, WriteMode::CreateNew) => {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "no task history, choose a new snapshot path",
            ));
        }
        Ok(metadata) if metadata.is_file() && !metadata.permissions().readonly() => {
            Some(metadata.permissions())
        }
        Ok(_) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "expected a writable regular file",
            ));
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(error),
    };

    let (temp, mut file) = create_temporary_file(path)?;
    let result = (|| {
        if let Some(permissions) = permissions {
            file.set_permissions(permissions)?;
        }
        file.write_all(content.as_bytes())?;
        file.sync_all()?;
        drop(file);
        match mode {
            WriteMode::Replace => fs::rename(&temp, path),
            // Another process can publish a backup after the metadata check.
            // A hard link makes the complete file visible only if the name is free.
            WriteMode::CreateNew => fs::hard_link(&temp, path),
        }
    })();
    if result.is_err() || matches!(mode, WriteMode::CreateNew) {
        let _ = fs::remove_file(&temp);
    }
    result
}

fn escape_json(raw: &str) -> String {
    let mut escaped = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '\\' => escaped.push_str("\\\\"),
            '"' => escaped.push_str("\\\""),
            '\0'..='\u{1f}' => write!(escaped, "\\u{:04x}", ch as u32).unwrap(),
            _ => escaped.push(ch),
        }
    }
    escaped
}
