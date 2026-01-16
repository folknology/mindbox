//! MCP server implementation with tool definitions.

use anyhow::Result;
use chrono::NaiveDate;
use rmcp::{
    ServerHandler,
    handler::server::wrapper::Parameters,
    model::{Implementation, ProtocolVersion, ServerCapabilities, ServerInfo},
    schemars::JsonSchema,
    tool, tool_handler, tool_router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::db::{ItemFilters, Repository};
use crate::models::{Item, ItemKind, ItemStatus, Priority, Project};

/// MCP server for mindbox that exposes task management tools.
#[derive(Clone)]
pub struct MindboxMcpServer {
    repo: Arc<Mutex<Repository>>,
    tool_router: rmcp::handler::server::tool::ToolRouter<Self>,
}

impl MindboxMcpServer {
    /// Creates a new MCP server instance.
    pub fn new() -> Result<Self> {
        let repo = Repository::open_default()?;
        Ok(Self {
            repo: Arc::new(Mutex::new(repo)),
            tool_router: Self::tool_router(),
        })
    }

    /// Creates a new MCP server with a custom repository.
    pub fn with_repository(repo: Repository) -> Self {
        Self {
            repo: Arc::new(Mutex::new(repo)),
            tool_router: Self::tool_router(),
        }
    }
}

impl Default for MindboxMcpServer {
    fn default() -> Self {
        Self::new().expect("Failed to create MindboxMcpServer")
    }
}

// ============================================================================
// Tool Parameter Types
// ============================================================================

/// Parameters for adding a new item.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct AddItemParams {
    /// Type of item: "todo", "task", or "idea"
    pub kind: String,
    /// Title of the item
    pub title: String,
    /// Optional description
    #[serde(default)]
    pub description: Option<String>,
    /// Priority: "low", "medium", "high", or "critical"
    #[serde(default = "default_priority")]
    pub priority: String,
    /// Due date in YYYY-MM-DD format
    #[serde(default)]
    pub due_date: Option<String>,
    /// Project ID to associate with
    #[serde(default)]
    pub project_id: Option<i64>,
    /// Tags for categorization
    #[serde(default)]
    pub tags: Vec<String>,
}

fn default_priority() -> String {
    "medium".to_string()
}

/// Parameters for listing items.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct ListItemsParams {
    /// Filter by kind: "todo", "task", or "idea"
    #[serde(default)]
    pub kind: Option<String>,
    /// Filter by status: "pending", "in-progress", "completed", or "archived"
    #[serde(default)]
    pub status: Option<String>,
    /// Filter by project ID
    #[serde(default)]
    pub project_id: Option<i64>,
    /// Filter by priority: "low", "medium", "high", or "critical"
    #[serde(default)]
    pub priority: Option<String>,
    /// Include archived items
    #[serde(default)]
    pub include_archived: bool,
}

/// Parameters for getting a specific item.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct GetItemParams {
    /// Item ID
    pub id: i64,
}

/// Parameters for completing items.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct CompleteItemParams {
    /// Item ID(s) to complete
    pub ids: Vec<i64>,
}

/// Parameters for updating an item.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct UpdateItemParams {
    /// Item ID
    pub id: i64,
    /// New title
    #[serde(default)]
    pub title: Option<String>,
    /// New description
    #[serde(default)]
    pub description: Option<String>,
    /// New priority
    #[serde(default)]
    pub priority: Option<String>,
    /// New due date in YYYY-MM-DD format
    #[serde(default)]
    pub due_date: Option<String>,
    /// New project ID
    #[serde(default)]
    pub project_id: Option<i64>,
}

/// Parameters for deleting an item.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct DeleteItemParams {
    /// Item ID
    pub id: i64,
}

/// Parameters for setting item status.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct SetItemStatusParams {
    /// Item ID
    pub id: i64,
    /// New status: "pending", "in-progress", "completed", or "archived"
    pub status: String,
}

/// Parameters for adding a project.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct AddProjectParams {
    /// Project name
    pub name: String,
    /// Optional description
    #[serde(default)]
    pub description: Option<String>,
}

/// Parameters for getting a project.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct GetProjectParams {
    /// Project ID
    pub id: i64,
}

/// Parameters for listing projects.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct ListProjectsParams {
    /// Include archived projects
    #[serde(default)]
    pub include_archived: bool,
}

/// Parameters for updating a project.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct UpdateProjectParams {
    /// Project ID
    pub id: i64,
    /// New name
    #[serde(default)]
    pub name: Option<String>,
    /// New description
    #[serde(default)]
    pub description: Option<String>,
}

/// Parameters for archiving a project.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct ArchiveProjectParams {
    /// Project ID
    pub id: i64,
}

/// Parameters for deleting a project.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct DeleteProjectParams {
    /// Project ID
    pub id: i64,
}

// ============================================================================
// Response Types
// ============================================================================

#[derive(Debug, Serialize)]
struct ItemResponse {
    id: i64,
    kind: String,
    title: String,
    description: Option<String>,
    status: String,
    priority: String,
    due_date: Option<String>,
    project_id: Option<i64>,
    tags: Vec<String>,
    is_overdue: bool,
    created_at: String,
    updated_at: String,
    completed_at: Option<String>,
}

impl From<&Item> for ItemResponse {
    fn from(item: &Item) -> Self {
        Self {
            id: item.id.unwrap_or(0),
            kind: item.kind.to_string(),
            title: item.title.clone(),
            description: item.description.clone(),
            status: item.status.to_string(),
            priority: item.priority.to_string(),
            due_date: item.due_date.map(|d| d.to_string()),
            project_id: item.project_id,
            tags: item.tags.clone(),
            is_overdue: item.is_overdue(),
            created_at: item.created_at.to_rfc3339(),
            updated_at: item.updated_at.to_rfc3339(),
            completed_at: item.completed_at.map(|d| d.to_rfc3339()),
        }
    }
}

#[derive(Debug, Serialize)]
struct ProjectResponse {
    id: i64,
    name: String,
    description: Option<String>,
    archived: bool,
    created_at: String,
    updated_at: String,
}

impl From<&Project> for ProjectResponse {
    fn from(project: &Project) -> Self {
        Self {
            id: project.id.unwrap_or(0),
            name: project.name.clone(),
            description: project.description.clone(),
            archived: project.archived,
            created_at: project.created_at.to_rfc3339(),
            updated_at: project.updated_at.to_rfc3339(),
        }
    }
}

#[derive(Debug, Serialize)]
struct StatsResponse {
    total: i64,
    completed: i64,
    pending: i64,
    in_progress: i64,
    overdue: i64,
    by_kind: Vec<(String, i64)>,
}

#[derive(Debug, Serialize)]
struct ProjectWithItems {
    project: ProjectResponse,
    items: Vec<ItemResponse>,
}

// ============================================================================
// MCP Server Implementation
// ============================================================================

#[tool_handler]
impl ServerHandler for MindboxMcpServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            protocol_version: ProtocolVersion::V_2024_11_05,
            capabilities: ServerCapabilities::builder()
                .enable_tools()
                .build(),
            server_info: Implementation::from_build_env(),
            instructions: Some("Mindbox is a task management tool. Use it to track todos, tasks, and ideas.".to_string()),
        }
    }
}

#[tool_router]
impl MindboxMcpServer {
    /// Create a new todo, task, or idea.
    #[tool(description = "Create a new todo, task, or idea. Returns the created item with its ID.")]
    pub async fn add_item(&self, Parameters(params): Parameters<AddItemParams>) -> String {
        let kind: ItemKind = match params.kind.parse() {
            Ok(k) => k,
            Err(e) => return format!("Error: {}", e),
        };

        let priority: Priority = match params.priority.parse() {
            Ok(p) => p,
            Err(e) => return format!("Error: {}", e),
        };

        let due_date: Option<NaiveDate> = match params.due_date {
            Some(s) => match s.parse() {
                Ok(d) => Some(d),
                Err(_) => return "Error: Invalid date format, use YYYY-MM-DD".to_string(),
            },
            None => None,
        };

        let mut item = Item::new(kind, &params.title).with_priority(priority);

        if let Some(desc) = params.description {
            item = item.with_description(desc);
        }
        if let Some(date) = due_date {
            item = item.with_due_date(date);
        }
        if let Some(project_id) = params.project_id {
            item = item.with_project(project_id);
        }
        if !params.tags.is_empty() {
            item = item.with_tags(params.tags);
        }

        let repo = self.repo.lock().await;
        let id = match repo.create_item(&item) {
            Ok(id) => id,
            Err(e) => return format!("Error creating item: {}", e),
        };

        let created_item = match repo.get_item(id) {
            Ok(Some(item)) => item,
            Ok(None) => return "Error: Failed to retrieve created item".to_string(),
            Err(e) => return format!("Error: {}", e),
        };

        let response = ItemResponse::from(&created_item);
        serde_json::to_string_pretty(&response).unwrap_or_else(|e| format!("Error: {}", e))
    }

    /// List items with optional filters.
    #[tool(description = "List items with optional filters by kind, status, project, or priority.")]
    pub async fn list_items(&self, Parameters(params): Parameters<ListItemsParams>) -> String {
        let kind = match params.kind.map(|s| s.parse::<ItemKind>()).transpose() {
            Ok(k) => k,
            Err(e) => return format!("Error: {}", e),
        };

        let status = match params.status.map(|s| s.parse::<ItemStatus>()).transpose() {
            Ok(s) => s,
            Err(e) => return format!("Error: {}", e),
        };

        let priority = match params.priority.map(|s| s.parse::<Priority>()).transpose() {
            Ok(p) => p,
            Err(e) => return format!("Error: {}", e),
        };

        let filters = ItemFilters {
            kind,
            status,
            project_id: params.project_id,
            priority,
            include_archived: params.include_archived,
        };

        let repo = self.repo.lock().await;
        let items = match repo.list_items(&filters) {
            Ok(items) => items,
            Err(e) => return format!("Error: {}", e),
        };

        let responses: Vec<ItemResponse> = items.iter().map(ItemResponse::from).collect();
        serde_json::to_string_pretty(&responses).unwrap_or_else(|e| format!("Error: {}", e))
    }

    /// Get details of a specific item.
    #[tool(description = "Get detailed information about a specific item by its ID.")]
    pub async fn get_item(&self, Parameters(params): Parameters<GetItemParams>) -> String {
        let repo = self.repo.lock().await;
        let item = match repo.get_item(params.id) {
            Ok(Some(item)) => item,
            Ok(None) => return format!("Error: Item #{} not found", params.id),
            Err(e) => return format!("Error: {}", e),
        };

        let response = ItemResponse::from(&item);
        serde_json::to_string_pretty(&response).unwrap_or_else(|e| format!("Error: {}", e))
    }

    /// Mark items as completed.
    #[tool(description = "Mark one or more items as completed by their IDs.")]
    pub async fn complete_item(&self, Parameters(params): Parameters<CompleteItemParams>) -> String {
        let repo = self.repo.lock().await;
        let mut completed = Vec::new();

        for id in params.ids {
            match repo.complete_item(id) {
                Ok(_) => completed.push(id),
                Err(e) => return format!("Error completing item #{}: {}", id, e),
            }
        }

        format!("Completed {} item(s): {:?}", completed.len(), completed)
    }

    /// Update an existing item.
    #[tool(description = "Update properties of an existing item (title, description, priority, due date, or project).")]
    pub async fn update_item(&self, Parameters(params): Parameters<UpdateItemParams>) -> String {
        let repo = self.repo.lock().await;
        let mut item = match repo.get_item(params.id) {
            Ok(Some(item)) => item,
            Ok(None) => return format!("Error: Item #{} not found", params.id),
            Err(e) => return format!("Error: {}", e),
        };

        if let Some(title) = params.title {
            item.title = title;
        }
        if let Some(desc) = params.description {
            item.description = Some(desc);
        }
        if let Some(priority_str) = params.priority {
            match priority_str.parse() {
                Ok(p) => item.priority = p,
                Err(e) => return format!("Error: {}", e),
            }
        }
        if let Some(date_str) = params.due_date {
            match date_str.parse() {
                Ok(d) => item.due_date = Some(d),
                Err(_) => return "Error: Invalid date format, use YYYY-MM-DD".to_string(),
            }
        }
        if let Some(project_id) = params.project_id {
            item.project_id = Some(project_id);
        }

        if let Err(e) = repo.update_item(&item) {
            return format!("Error updating item: {}", e);
        }

        let updated_item = match repo.get_item(params.id) {
            Ok(Some(item)) => item,
            Ok(None) => return "Error: Failed to retrieve updated item".to_string(),
            Err(e) => return format!("Error: {}", e),
        };

        let response = ItemResponse::from(&updated_item);
        serde_json::to_string_pretty(&response).unwrap_or_else(|e| format!("Error: {}", e))
    }

    /// Delete an item.
    #[tool(description = "Delete an item by its ID. This action cannot be undone.")]
    pub async fn delete_item(&self, Parameters(params): Parameters<DeleteItemParams>) -> String {
        let repo = self.repo.lock().await;

        let item = match repo.get_item(params.id) {
            Ok(Some(item)) => item,
            Ok(None) => return format!("Error: Item #{} not found", params.id),
            Err(e) => return format!("Error: {}", e),
        };

        if let Err(e) = repo.delete_item(params.id) {
            return format!("Error deleting item: {}", e);
        }

        format!("Deleted item #{}: {}", params.id, item.title)
    }

    /// Change an item's status.
    #[tool(description = "Change an item's status to pending, in-progress, completed, or archived.")]
    pub async fn set_item_status(&self, Parameters(params): Parameters<SetItemStatusParams>) -> String {
        let repo = self.repo.lock().await;
        let mut item = match repo.get_item(params.id) {
            Ok(Some(item)) => item,
            Ok(None) => return format!("Error: Item #{} not found", params.id),
            Err(e) => return format!("Error: {}", e),
        };

        match params.status.parse() {
            Ok(s) => item.status = s,
            Err(e) => return format!("Error: {}", e),
        }

        if item.status == ItemStatus::Completed {
            item.completed_at = Some(chrono::Utc::now());
        }

        if let Err(e) = repo.update_item(&item) {
            return format!("Error updating item: {}", e);
        }

        format!("Updated item #{} status to {}", params.id, item.status)
    }

    /// Create a new project.
    #[tool(description = "Create a new project for organizing items.")]
    pub async fn add_project(&self, Parameters(params): Parameters<AddProjectParams>) -> String {
        let mut project = Project::new(&params.name);
        if let Some(desc) = params.description {
            project = project.with_description(desc);
        }

        let repo = self.repo.lock().await;
        let id = match repo.create_project(&project) {
            Ok(id) => id,
            Err(e) => return format!("Error creating project: {}", e),
        };

        let created_project = match repo.get_project(id) {
            Ok(Some(p)) => p,
            Ok(None) => return "Error: Failed to retrieve created project".to_string(),
            Err(e) => return format!("Error: {}", e),
        };

        let response = ProjectResponse::from(&created_project);
        serde_json::to_string_pretty(&response).unwrap_or_else(|e| format!("Error: {}", e))
    }

    /// List all projects.
    #[tool(description = "List all projects, optionally including archived ones.")]
    pub async fn list_projects(&self, Parameters(params): Parameters<ListProjectsParams>) -> String {
        let repo = self.repo.lock().await;
        let projects = match repo.list_projects(params.include_archived) {
            Ok(p) => p,
            Err(e) => return format!("Error: {}", e),
        };

        let responses: Vec<ProjectResponse> = projects.iter().map(ProjectResponse::from).collect();
        serde_json::to_string_pretty(&responses).unwrap_or_else(|e| format!("Error: {}", e))
    }

    /// Get project details and its items.
    #[tool(description = "Get detailed information about a project and all items belonging to it.")]
    pub async fn get_project(&self, Parameters(params): Parameters<GetProjectParams>) -> String {
        let repo = self.repo.lock().await;
        let project = match repo.get_project(params.id) {
            Ok(Some(p)) => p,
            Ok(None) => return format!("Error: Project #{} not found", params.id),
            Err(e) => return format!("Error: {}", e),
        };

        let items = match repo.list_items(&ItemFilters {
            project_id: Some(params.id),
            ..Default::default()
        }) {
            Ok(i) => i,
            Err(e) => return format!("Error: {}", e),
        };

        let response = ProjectWithItems {
            project: ProjectResponse::from(&project),
            items: items.iter().map(ItemResponse::from).collect(),
        };

        serde_json::to_string_pretty(&response).unwrap_or_else(|e| format!("Error: {}", e))
    }

    /// Update a project.
    #[tool(description = "Update a project's name or description.")]
    pub async fn update_project(&self, Parameters(params): Parameters<UpdateProjectParams>) -> String {
        let repo = self.repo.lock().await;
        let mut project = match repo.get_project(params.id) {
            Ok(Some(p)) => p,
            Ok(None) => return format!("Error: Project #{} not found", params.id),
            Err(e) => return format!("Error: {}", e),
        };

        if let Some(name) = params.name {
            project.name = name;
        }
        if let Some(desc) = params.description {
            project.description = Some(desc);
        }

        if let Err(e) = repo.update_project(&project) {
            return format!("Error updating project: {}", e);
        }

        let updated_project = match repo.get_project(params.id) {
            Ok(Some(p)) => p,
            Ok(None) => return "Error: Failed to retrieve updated project".to_string(),
            Err(e) => return format!("Error: {}", e),
        };

        let response = ProjectResponse::from(&updated_project);
        serde_json::to_string_pretty(&response).unwrap_or_else(|e| format!("Error: {}", e))
    }

    /// Archive a project.
    #[tool(description = "Archive a project. Archived projects are hidden from default listings.")]
    pub async fn archive_project(&self, Parameters(params): Parameters<ArchiveProjectParams>) -> String {
        let repo = self.repo.lock().await;
        let mut project = match repo.get_project(params.id) {
            Ok(Some(p)) => p,
            Ok(None) => return format!("Error: Project #{} not found", params.id),
            Err(e) => return format!("Error: {}", e),
        };

        project.archived = true;
        if let Err(e) = repo.update_project(&project) {
            return format!("Error archiving project: {}", e);
        }

        format!("Archived project #{}: {}", params.id, project.name)
    }

    /// Delete a project.
    #[tool(description = "Delete a project by its ID. Items in the project will not be deleted but will become unassociated.")]
    pub async fn delete_project(&self, Parameters(params): Parameters<DeleteProjectParams>) -> String {
        let repo = self.repo.lock().await;

        let project = match repo.get_project(params.id) {
            Ok(Some(p)) => p,
            Ok(None) => return format!("Error: Project #{} not found", params.id),
            Err(e) => return format!("Error: {}", e),
        };

        if let Err(e) = repo.delete_project(params.id) {
            return format!("Error deleting project: {}", e);
        }

        format!("Deleted project #{}: {}", params.id, project.name)
    }

    /// Get statistics about items.
    #[tool(description = "Get statistics including total items, completed count, pending count, overdue count, and breakdown by type.")]
    pub async fn get_stats(&self) -> String {
        let repo = self.repo.lock().await;
        let stats = match repo.get_stats() {
            Ok(s) => s,
            Err(e) => return format!("Error: {}", e),
        };

        let response = StatsResponse {
            total: stats.total,
            completed: stats.completed,
            pending: stats.pending,
            in_progress: stats.in_progress,
            overdue: stats.overdue,
            by_kind: stats.by_kind,
        };

        serde_json::to_string_pretty(&response).unwrap_or_else(|e| format!("Error: {}", e))
    }
}
