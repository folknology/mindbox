use anyhow::{Context, Result};
use chrono::{DateTime, NaiveDate, Utc};
use rusqlite::{Connection, OptionalExtension, params};
use std::path::PathBuf;

use crate::models::{Item, ItemKind, ItemStatus, Priority, Project};

/// Repository for database operations.
pub struct Repository {
    conn: Connection,
}

impl Repository {
    /// Opens or creates the database at the default location.
    pub fn open_default() -> Result<Self> {
        let db_path = Self::default_db_path()?;
        Self::open(&db_path)
    }

    /// Opens or creates the database at the specified path.
    pub fn open(path: &PathBuf) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).context("Failed to create database directory")?;
        }

        let conn = Connection::open(path).context("Failed to open database")?;

        crate::db::init_db(&conn)?;

        Ok(Self { conn })
    }

    /// Creates an in-memory repository for testing.
    #[cfg(test)]
    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        crate::db::init_db(&conn)?;
        Ok(Self { conn })
    }

    /// Returns the default database path.
    pub fn default_db_path() -> Result<PathBuf> {
        let data_dir = dirs::data_dir().context("Could not determine data directory")?;
        Ok(data_dir.join("mindbox").join("mindbox.db"))
    }

    // ========== Project Operations ==========

    /// Creates a new project.
    pub fn create_project(&self, project: &Project) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO projects (name, description, created_at, updated_at, archived)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                project.name,
                project.description,
                project.created_at.to_rfc3339(),
                project.updated_at.to_rfc3339(),
                project.archived as i32,
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Gets a project by ID.
    pub fn get_project(&self, id: i64) -> Result<Option<Project>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, description, created_at, updated_at, archived
             FROM projects WHERE id = ?1",
        )?;

        let project = stmt
            .query_row([id], |row| {
                Ok(Project {
                    id: Some(row.get(0)?),
                    name: row.get(1)?,
                    description: row.get(2)?,
                    created_at: parse_datetime(row.get::<_, String>(3)?),
                    updated_at: parse_datetime(row.get::<_, String>(4)?),
                    archived: row.get::<_, i32>(5)? != 0,
                })
            })
            .optional()?;

        Ok(project)
    }

    /// Lists all projects.
    pub fn list_projects(&self, include_archived: bool) -> Result<Vec<Project>> {
        let sql = if include_archived {
            "SELECT id, name, description, created_at, updated_at, archived FROM projects ORDER BY name"
        } else {
            "SELECT id, name, description, created_at, updated_at, archived FROM projects WHERE archived = 0 ORDER BY name"
        };

        let mut stmt = self.conn.prepare(sql)?;
        let projects = stmt
            .query_map([], |row| {
                Ok(Project {
                    id: Some(row.get(0)?),
                    name: row.get(1)?,
                    description: row.get(2)?,
                    created_at: parse_datetime(row.get::<_, String>(3)?),
                    updated_at: parse_datetime(row.get::<_, String>(4)?),
                    archived: row.get::<_, i32>(5)? != 0,
                })
            })?
            .filter_map(|r| r.ok())
            .collect();

        Ok(projects)
    }

    /// Updates a project.
    pub fn update_project(&self, project: &Project) -> Result<()> {
        let id = project.id.context("Project must have an ID to update")?;
        self.conn.execute(
            "UPDATE projects SET name = ?1, description = ?2, updated_at = ?3, archived = ?4
             WHERE id = ?5",
            params![
                project.name,
                project.description,
                Utc::now().to_rfc3339(),
                project.archived as i32,
                id,
            ],
        )?;
        Ok(())
    }

    /// Deletes a project.
    pub fn delete_project(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM projects WHERE id = ?1", [id])?;
        Ok(())
    }

    // ========== Item Operations ==========

    /// Creates a new item.
    pub fn create_item(&self, item: &Item) -> Result<i64> {
        let tags_json = serde_json::to_string(&item.tags)?;

        self.conn.execute(
            "INSERT INTO items (project_id, kind, title, description, status, priority, due_date, tags, created_at, updated_at, completed_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                item.project_id,
                item.kind.to_string(),
                item.title,
                item.description,
                item.status.to_string(),
                item.priority.to_string(),
                item.due_date.map(|d| d.to_string()),
                tags_json,
                item.created_at.to_rfc3339(),
                item.updated_at.to_rfc3339(),
                item.completed_at.map(|d| d.to_rfc3339()),
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Gets an item by ID.
    pub fn get_item(&self, id: i64) -> Result<Option<Item>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, project_id, kind, title, description, status, priority, due_date, tags, created_at, updated_at, completed_at
             FROM items WHERE id = ?1"
        )?;

        let item = stmt.query_row([id], Self::row_to_item).optional()?;
        Ok(item)
    }

    /// Lists items with optional filters.
    pub fn list_items(&self, filters: &ItemFilters) -> Result<Vec<Item>> {
        let mut sql = String::from(
            "SELECT id, project_id, kind, title, description, status, priority, due_date, tags, created_at, updated_at, completed_at FROM items WHERE 1=1",
        );
        let mut params_vec: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

        if let Some(kind) = &filters.kind {
            sql.push_str(&format!(" AND kind = ?{}", params_vec.len() + 1));
            params_vec.push(Box::new(kind.to_string()));
        }

        if let Some(status) = &filters.status {
            sql.push_str(&format!(" AND status = ?{}", params_vec.len() + 1));
            params_vec.push(Box::new(status.to_string()));
        }

        if let Some(project_id) = filters.project_id {
            sql.push_str(&format!(" AND project_id = ?{}", params_vec.len() + 1));
            params_vec.push(Box::new(project_id));
        }

        if let Some(priority) = &filters.priority {
            sql.push_str(&format!(" AND priority = ?{}", params_vec.len() + 1));
            params_vec.push(Box::new(priority.to_string()));
        }

        if !filters.include_archived {
            sql.push_str(" AND status != 'archived'");
        }

        sql.push_str(" ORDER BY CASE priority WHEN 'critical' THEN 1 WHEN 'high' THEN 2 WHEN 'medium' THEN 3 WHEN 'low' THEN 4 END, due_date ASC NULLS LAST, created_at DESC");

        let mut stmt = self.conn.prepare(&sql)?;
        let params_refs: Vec<&dyn rusqlite::ToSql> =
            params_vec.iter().map(|p| p.as_ref()).collect();

        let items = stmt
            .query_map(params_refs.as_slice(), Self::row_to_item)?
            .filter_map(|r| r.ok())
            .collect();

        Ok(items)
    }

    /// Updates an item.
    pub fn update_item(&self, item: &Item) -> Result<()> {
        let id = item.id.context("Item must have an ID to update")?;
        let tags_json = serde_json::to_string(&item.tags)?;

        self.conn.execute(
            "UPDATE items SET project_id = ?1, kind = ?2, title = ?3, description = ?4, status = ?5, priority = ?6, due_date = ?7, tags = ?8, updated_at = ?9, completed_at = ?10
             WHERE id = ?11",
            params![
                item.project_id,
                item.kind.to_string(),
                item.title,
                item.description,
                item.status.to_string(),
                item.priority.to_string(),
                item.due_date.map(|d| d.to_string()),
                tags_json,
                Utc::now().to_rfc3339(),
                item.completed_at.map(|d| d.to_rfc3339()),
                id,
            ],
        )?;
        Ok(())
    }

    /// Deletes an item.
    pub fn delete_item(&self, id: i64) -> Result<()> {
        self.conn.execute("DELETE FROM items WHERE id = ?1", [id])?;
        Ok(())
    }

    /// Marks an item as completed.
    pub fn complete_item(&self, id: i64) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        self.conn.execute(
            "UPDATE items SET status = 'completed', completed_at = ?1, updated_at = ?1 WHERE id = ?2",
            params![now, id],
        )?;
        Ok(())
    }

    /// Gets statistics about items.
    pub fn get_stats(&self) -> Result<Stats> {
        let total: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM items WHERE status != 'archived'",
            [],
            |row| row.get(0),
        )?;

        let completed: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM items WHERE status = 'completed'",
            [],
            |row| row.get(0),
        )?;

        let pending: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM items WHERE status = 'pending'",
            [],
            |row| row.get(0),
        )?;

        let in_progress: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM items WHERE status = 'in-progress'",
            [],
            |row| row.get(0),
        )?;

        let overdue: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM items WHERE due_date < date('now') AND status NOT IN ('completed', 'archived')",
            [],
            |row| row.get(0),
        )?;

        let by_kind = vec![
            ("todos".to_string(), self.count_by_kind(ItemKind::Todo)?),
            ("tasks".to_string(), self.count_by_kind(ItemKind::Task)?),
            ("ideas".to_string(), self.count_by_kind(ItemKind::Idea)?),
        ];

        Ok(Stats {
            total,
            completed,
            pending,
            in_progress,
            overdue,
            by_kind,
        })
    }

    fn count_by_kind(&self, kind: ItemKind) -> Result<i64> {
        Ok(self.conn.query_row(
            "SELECT COUNT(*) FROM items WHERE kind = ?1 AND status != 'archived'",
            [kind.to_string()],
            |row| row.get(0),
        )?)
    }

    fn row_to_item(row: &rusqlite::Row) -> rusqlite::Result<Item> {
        let tags_json: String = row.get(8)?;
        let tags: Vec<String> = serde_json::from_str(&tags_json).unwrap_or_default();

        Ok(Item {
            id: Some(row.get(0)?),
            project_id: row.get(1)?,
            kind: row.get::<_, String>(2)?.parse().unwrap_or(ItemKind::Todo),
            title: row.get(3)?,
            description: row.get(4)?,
            status: row
                .get::<_, String>(5)?
                .parse()
                .unwrap_or(ItemStatus::Pending),
            priority: row.get::<_, String>(6)?.parse().unwrap_or(Priority::Medium),
            due_date: row
                .get::<_, Option<String>>(7)?
                .and_then(|s| s.parse::<NaiveDate>().ok()),
            tags,
            created_at: parse_datetime(row.get::<_, String>(9)?),
            updated_at: parse_datetime(row.get::<_, String>(10)?),
            completed_at: row.get::<_, Option<String>>(11)?.map(parse_datetime),
        })
    }
}

fn parse_datetime(s: String) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(&s)
        .map(|dt| dt.with_timezone(&Utc))
        .unwrap_or_else(|_| Utc::now())
}

/// Filters for listing items.
#[derive(Debug, Default)]
pub struct ItemFilters {
    pub kind: Option<ItemKind>,
    pub status: Option<ItemStatus>,
    pub project_id: Option<i64>,
    pub priority: Option<Priority>,
    pub include_archived: bool,
}

/// Statistics about items.
#[derive(Debug)]
pub struct Stats {
    pub total: i64,
    pub completed: i64,
    pub pending: i64,
    pub in_progress: i64,
    pub overdue: i64,
    pub by_kind: Vec<(String, i64)>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_and_get_project() {
        let repo = Repository::open_in_memory().unwrap();
        let project = Project::new("Test Project").with_description("A test");

        let id = repo.create_project(&project).unwrap();
        let retrieved = repo.get_project(id).unwrap().unwrap();

        assert_eq!(retrieved.name, "Test Project");
        assert_eq!(retrieved.description, Some("A test".to_string()));
    }

    #[test]
    fn test_create_and_get_item() {
        let repo = Repository::open_in_memory().unwrap();
        let item = Item::todo("Write tests")
            .with_priority(Priority::High)
            .with_description("Important");

        let id = repo.create_item(&item).unwrap();
        let retrieved = repo.get_item(id).unwrap().unwrap();

        assert_eq!(retrieved.title, "Write tests");
        assert_eq!(retrieved.priority, Priority::High);
        assert_eq!(retrieved.kind, ItemKind::Todo);
    }

    #[test]
    fn test_complete_item() {
        let repo = Repository::open_in_memory().unwrap();
        let item = Item::task("Complete me");
        let id = repo.create_item(&item).unwrap();

        repo.complete_item(id).unwrap();

        let retrieved = repo.get_item(id).unwrap().unwrap();
        assert_eq!(retrieved.status, ItemStatus::Completed);
        assert!(retrieved.completed_at.is_some());
    }

    #[test]
    fn test_list_items_with_filters() {
        let repo = Repository::open_in_memory().unwrap();

        repo.create_item(&Item::todo("Todo 1")).unwrap();
        repo.create_item(&Item::task("Task 1")).unwrap();
        repo.create_item(&Item::idea("Idea 1")).unwrap();

        let todos = repo
            .list_items(&ItemFilters {
                kind: Some(ItemKind::Todo),
                ..Default::default()
            })
            .unwrap();

        assert_eq!(todos.len(), 1);
        assert_eq!(todos[0].title, "Todo 1");
    }

    #[test]
    fn test_get_stats() {
        let repo = Repository::open_in_memory().unwrap();

        let id = repo.create_item(&Item::todo("Todo 1")).unwrap();
        repo.create_item(&Item::task("Task 1")).unwrap();
        repo.complete_item(id).unwrap();

        let stats = repo.get_stats().unwrap();

        assert_eq!(stats.total, 2);
        assert_eq!(stats.completed, 1);
        assert_eq!(stats.pending, 1);
    }
}
