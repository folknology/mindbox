use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Represents a project that can contain multiple items (todos, tasks, ideas).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: Option<i64>,
    pub name: String,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub archived: bool,
}

impl Project {
    /// Creates a new project with the given name.
    pub fn new(name: impl Into<String>) -> Self {
        let now = Utc::now();
        Self {
            id: None,
            name: name.into(),
            description: None,
            created_at: now,
            updated_at: now,
            archived: false,
        }
    }

    /// Sets the description for the project.
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_project() {
        let project = Project::new("Test Project");
        assert_eq!(project.name, "Test Project");
        assert!(project.id.is_none());
        assert!(project.description.is_none());
        assert!(!project.archived);
    }

    #[test]
    fn test_project_with_description() {
        let project = Project::new("Test").with_description("A test project");
        assert_eq!(project.description, Some("A test project".to_string()));
    }
}
