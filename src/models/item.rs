use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;

/// The type of item being tracked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ItemKind {
    Todo,
    Task,
    Idea,
}

impl fmt::Display for ItemKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ItemKind::Todo => write!(f, "todo"),
            ItemKind::Task => write!(f, "task"),
            ItemKind::Idea => write!(f, "idea"),
        }
    }
}

impl std::str::FromStr for ItemKind {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "todo" => Ok(ItemKind::Todo),
            "task" => Ok(ItemKind::Task),
            "idea" => Ok(ItemKind::Idea),
            _ => Err(format!("Unknown item kind: {}", s)),
        }
    }
}

/// The current status of an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ItemStatus {
    Pending,
    InProgress,
    Completed,
    Archived,
}

impl fmt::Display for ItemStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ItemStatus::Pending => write!(f, "pending"),
            ItemStatus::InProgress => write!(f, "in-progress"),
            ItemStatus::Completed => write!(f, "completed"),
            ItemStatus::Archived => write!(f, "archived"),
        }
    }
}

impl std::str::FromStr for ItemStatus {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "pending" => Ok(ItemStatus::Pending),
            "in-progress" | "inprogress" | "in_progress" => Ok(ItemStatus::InProgress),
            "completed" | "done" => Ok(ItemStatus::Completed),
            "archived" => Ok(ItemStatus::Archived),
            _ => Err(format!("Unknown status: {}", s)),
        }
    }
}

/// Priority level for items.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Priority {
    Low,
    #[default]
    Medium,
    High,
    Critical,
}

impl fmt::Display for Priority {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Priority::Low => write!(f, "low"),
            Priority::Medium => write!(f, "medium"),
            Priority::High => write!(f, "high"),
            Priority::Critical => write!(f, "critical"),
        }
    }
}

impl std::str::FromStr for Priority {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "low" | "l" => Ok(Priority::Low),
            "medium" | "med" | "m" => Ok(Priority::Medium),
            "high" | "h" => Ok(Priority::High),
            "critical" | "crit" | "c" => Ok(Priority::Critical),
            _ => Err(format!("Unknown priority: {}", s)),
        }
    }
}


/// Represents a trackable item (todo, task, or idea).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Item {
    pub id: Option<i64>,
    pub project_id: Option<i64>,
    pub kind: ItemKind,
    pub title: String,
    pub description: Option<String>,
    pub status: ItemStatus,
    pub priority: Priority,
    pub due_date: Option<NaiveDate>,
    pub tags: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
}

impl Item {
    /// Creates a new item with the given kind and title.
    pub fn new(kind: ItemKind, title: impl Into<String>) -> Self {
        let now = Utc::now();
        Self {
            id: None,
            project_id: None,
            kind,
            title: title.into(),
            description: None,
            status: ItemStatus::Pending,
            priority: Priority::default(),
            due_date: None,
            tags: Vec::new(),
            created_at: now,
            updated_at: now,
            completed_at: None,
        }
    }

    /// Creates a new todo item.
    pub fn todo(title: impl Into<String>) -> Self {
        Self::new(ItemKind::Todo, title)
    }

    /// Creates a new task item.
    pub fn task(title: impl Into<String>) -> Self {
        Self::new(ItemKind::Task, title)
    }

    /// Creates a new idea item.
    pub fn idea(title: impl Into<String>) -> Self {
        Self::new(ItemKind::Idea, title)
    }

    /// Sets the description for the item.
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets the priority for the item.
    pub fn with_priority(mut self, priority: Priority) -> Self {
        self.priority = priority;
        self
    }

    /// Sets the due date for the item.
    pub fn with_due_date(mut self, due_date: NaiveDate) -> Self {
        self.due_date = Some(due_date);
        self
    }

    /// Associates the item with a project.
    pub fn with_project(mut self, project_id: i64) -> Self {
        self.project_id = Some(project_id);
        self
    }

    /// Adds tags to the item.
    pub fn with_tags(mut self, tags: Vec<String>) -> Self {
        self.tags = tags;
        self
    }

    /// Marks the item as completed.
    pub fn complete(&mut self) {
        self.status = ItemStatus::Completed;
        self.completed_at = Some(Utc::now());
        self.updated_at = Utc::now();
    }

    /// Checks if the item is overdue.
    pub fn is_overdue(&self) -> bool {
        if let Some(due) = self.due_date
            && self.status != ItemStatus::Completed
        {
            return due < Utc::now().date_naive();
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_todo() {
        let item = Item::todo("Write tests");
        assert_eq!(item.kind, ItemKind::Todo);
        assert_eq!(item.title, "Write tests");
        assert_eq!(item.status, ItemStatus::Pending);
        assert_eq!(item.priority, Priority::Medium);
    }

    #[test]
    fn test_item_with_priority() {
        let item = Item::task("Important task").with_priority(Priority::High);
        assert_eq!(item.priority, Priority::High);
    }

    #[test]
    fn test_complete_item() {
        let mut item = Item::todo("Test");
        item.complete();
        assert_eq!(item.status, ItemStatus::Completed);
        assert!(item.completed_at.is_some());
    }

    #[test]
    fn test_item_kind_display() {
        assert_eq!(ItemKind::Todo.to_string(), "todo");
        assert_eq!(ItemKind::Task.to_string(), "task");
        assert_eq!(ItemKind::Idea.to_string(), "idea");
    }

    #[test]
    fn test_priority_ordering() {
        assert!(Priority::Low < Priority::Medium);
        assert!(Priority::Medium < Priority::High);
        assert!(Priority::High < Priority::Critical);
    }

    #[test]
    fn test_status_parsing() {
        assert_eq!(
            "pending".parse::<ItemStatus>().unwrap(),
            ItemStatus::Pending
        );
        assert_eq!(
            "in-progress".parse::<ItemStatus>().unwrap(),
            ItemStatus::InProgress
        );
        assert_eq!("done".parse::<ItemStatus>().unwrap(), ItemStatus::Completed);
    }
}
