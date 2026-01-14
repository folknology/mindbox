use chrono::Utc;
use tabled::{
    Table, Tabled,
    settings::{Style, Width},
};

use crate::db::Stats;
use crate::models::{Item, ItemStatus, Priority, Project};

/// Handles formatting and display of data.
pub struct Display;

impl Display {
    /// Displays a list of items in a table format.
    pub fn items(items: &[Item]) {
        if items.is_empty() {
            println!("No items found.");
            return;
        }

        let rows: Vec<ItemRow> = items.iter().map(ItemRow::from).collect();
        let table = Table::new(rows)
            .with(Style::rounded())
            .with(Width::wrap(100))
            .to_string();

        println!("{}", table);
    }

    /// Displays a single item in detail.
    pub fn item_detail(item: &Item) {
        println!("ID:          {}", item.id.unwrap_or(0));
        println!("Type:        {}", item.kind);
        println!("Title:       {}", item.title);
        println!("Status:      {}", Self::format_status(&item.status));
        println!("Priority:    {}", Self::format_priority(&item.priority));

        if let Some(desc) = &item.description {
            println!("Description: {}", desc);
        }

        if let Some(due) = &item.due_date {
            let overdue_marker = if item.is_overdue() { " [OVERDUE]" } else { "" };
            println!("Due:         {}{}", due, overdue_marker);
        }

        if let Some(project_id) = item.project_id {
            println!("Project:     #{}", project_id);
        }

        if !item.tags.is_empty() {
            println!("Tags:        {}", item.tags.join(", "));
        }

        println!("Created:     {}", item.created_at.format("%Y-%m-%d %H:%M"));
        println!("Updated:     {}", item.updated_at.format("%Y-%m-%d %H:%M"));

        if let Some(completed) = item.completed_at {
            println!("Completed:   {}", completed.format("%Y-%m-%d %H:%M"));
        }
    }

    /// Displays a list of projects.
    pub fn projects(projects: &[Project]) {
        if projects.is_empty() {
            println!("No projects found.");
            return;
        }

        let rows: Vec<ProjectRow> = projects.iter().map(ProjectRow::from).collect();
        let table = Table::new(rows).with(Style::rounded()).to_string();

        println!("{}", table);
    }

    /// Displays a single project in detail.
    pub fn project_detail(project: &Project) {
        println!("ID:          {}", project.id.unwrap_or(0));
        println!("Name:        {}", project.name);

        if let Some(desc) = &project.description {
            println!("Description: {}", desc);
        }

        println!(
            "Status:      {}",
            if project.archived {
                "Archived"
            } else {
                "Active"
            }
        );
        println!(
            "Created:     {}",
            project.created_at.format("%Y-%m-%d %H:%M")
        );
        println!(
            "Updated:     {}",
            project.updated_at.format("%Y-%m-%d %H:%M")
        );
    }

    /// Displays statistics.
    pub fn stats(stats: &Stats) {
        println!("=== Mindbox Statistics ===\n");
        println!("Total items:    {}", stats.total);
        println!("Completed:      {}", stats.completed);
        println!("Pending:        {}", stats.pending);
        println!("In Progress:    {}", stats.in_progress);
        println!("Overdue:        {}", stats.overdue);
        println!();
        println!("By type:");
        for (kind, count) in &stats.by_kind {
            println!("  {}: {}", kind, count);
        }
    }

    /// Formats a status with visual indicator.
    fn format_status(status: &ItemStatus) -> String {
        match status {
            ItemStatus::Pending => "[ ] pending".to_string(),
            ItemStatus::InProgress => "[~] in-progress".to_string(),
            ItemStatus::Completed => "[x] completed".to_string(),
            ItemStatus::Archived => "[-] archived".to_string(),
        }
    }

    /// Formats a priority with visual indicator.
    fn format_priority(priority: &Priority) -> String {
        match priority {
            Priority::Low => "low".to_string(),
            Priority::Medium => "medium".to_string(),
            Priority::High => "HIGH".to_string(),
            Priority::Critical => "CRITICAL".to_string(),
        }
    }
}

#[derive(Tabled)]
struct ItemRow {
    #[tabled(rename = "ID")]
    id: String,
    #[tabled(rename = "Type")]
    kind: String,
    #[tabled(rename = "Title")]
    title: String,
    #[tabled(rename = "Status")]
    status: String,
    #[tabled(rename = "Priority")]
    priority: String,
    #[tabled(rename = "Due")]
    due: String,
}

impl From<&Item> for ItemRow {
    fn from(item: &Item) -> Self {
        let due = item.due_date.map_or("-".to_string(), |d| {
            let today = Utc::now().date_naive();
            if d < today && item.status != ItemStatus::Completed {
                format!("{} [!]", d)
            } else {
                d.to_string()
            }
        });

        let status_char = match item.status {
            ItemStatus::Pending => "[ ]",
            ItemStatus::InProgress => "[~]",
            ItemStatus::Completed => "[x]",
            ItemStatus::Archived => "[-]",
        };

        let priority_display = match item.priority {
            Priority::Low => "low",
            Priority::Medium => "med",
            Priority::High => "HIGH",
            Priority::Critical => "CRIT",
        };

        Self {
            id: item.id.map_or("-".to_string(), |id| id.to_string()),
            kind: item.kind.to_string(),
            title: if item.title.len() > 40 {
                format!("{}...", &item.title[..37])
            } else {
                item.title.clone()
            },
            status: status_char.to_string(),
            priority: priority_display.to_string(),
            due,
        }
    }
}

#[derive(Tabled)]
struct ProjectRow {
    #[tabled(rename = "ID")]
    id: String,
    #[tabled(rename = "Name")]
    name: String,
    #[tabled(rename = "Description")]
    description: String,
    #[tabled(rename = "Status")]
    status: String,
}

impl From<&Project> for ProjectRow {
    fn from(project: &Project) -> Self {
        Self {
            id: project.id.map_or("-".to_string(), |id| id.to_string()),
            name: project.name.clone(),
            description: project.description.clone().map_or("-".to_string(), |d| {
                if d.len() > 30 {
                    format!("{}...", &d[..27])
                } else {
                    d
                }
            }),
            status: if project.archived {
                "Archived"
            } else {
                "Active"
            }
            .to_string(),
        }
    }
}
