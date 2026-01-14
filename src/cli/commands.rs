use chrono::NaiveDate;
use clap::{Parser, Subcommand, ValueEnum};

use crate::models::{ItemKind, ItemStatus, Priority};

#[derive(Parser)]
#[command(name = "mindbox")]
#[command(
    author,
    version,
    about = "Track todos, tasks, and ideas with full project management"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Add a new item (todo, task, or idea)
    Add {
        /// The type of item to add
        #[arg(value_enum)]
        kind: ItemKindArg,

        /// Title of the item
        title: String,

        /// Description of the item
        #[arg(short, long)]
        description: Option<String>,

        /// Priority level
        #[arg(short, long, value_enum, default_value = "medium")]
        priority: PriorityArg,

        /// Due date (YYYY-MM-DD)
        #[arg(short = 'D', long)]
        due: Option<NaiveDate>,

        /// Project ID to associate with
        #[arg(short = 'P', long)]
        project: Option<i64>,

        /// Tags (comma-separated)
        #[arg(short, long)]
        tags: Option<String>,
    },

    /// List items
    #[command(alias = "ls")]
    List {
        /// Filter by item type
        #[arg(short, long, value_enum)]
        kind: Option<ItemKindArg>,

        /// Filter by status
        #[arg(short, long, value_enum)]
        status: Option<StatusArg>,

        /// Filter by project ID
        #[arg(short = 'P', long)]
        project: Option<i64>,

        /// Filter by priority
        #[arg(short, long, value_enum)]
        priority: Option<PriorityArg>,

        /// Include archived items
        #[arg(short, long)]
        archived: bool,
    },

    /// Show details of an item
    Show {
        /// Item ID
        id: i64,
    },

    /// Mark an item as completed
    #[command(alias = "done")]
    Complete {
        /// Item ID(s) to complete
        ids: Vec<i64>,
    },

    /// Update an item's status
    Status {
        /// Item ID
        id: i64,

        /// New status
        #[arg(value_enum)]
        status: StatusArg,
    },

    /// Update an item
    Update {
        /// Item ID
        id: i64,

        /// New title
        #[arg(short, long)]
        title: Option<String>,

        /// New description
        #[arg(short, long)]
        description: Option<String>,

        /// New priority
        #[arg(short, long, value_enum)]
        priority: Option<PriorityArg>,

        /// New due date (YYYY-MM-DD)
        #[arg(short = 'D', long)]
        due: Option<NaiveDate>,

        /// New project ID
        #[arg(short = 'P', long)]
        project: Option<i64>,
    },

    /// Delete an item
    #[command(alias = "rm")]
    Delete {
        /// Item ID(s) to delete
        ids: Vec<i64>,

        /// Skip confirmation
        #[arg(short, long)]
        force: bool,
    },

    /// Manage projects
    #[command(subcommand)]
    Project(ProjectCommands),

    /// Show statistics
    Stats,
}

#[derive(Subcommand)]
pub enum ProjectCommands {
    /// Create a new project
    Add {
        /// Project name
        name: String,

        /// Project description
        #[arg(short, long)]
        description: Option<String>,
    },

    /// List all projects
    #[command(alias = "ls")]
    List {
        /// Include archived projects
        #[arg(short, long)]
        archived: bool,
    },

    /// Show project details
    Show {
        /// Project ID
        id: i64,
    },

    /// Update a project
    Update {
        /// Project ID
        id: i64,

        /// New name
        #[arg(short, long)]
        name: Option<String>,

        /// New description
        #[arg(short, long)]
        description: Option<String>,
    },

    /// Archive a project
    Archive {
        /// Project ID
        id: i64,
    },

    /// Delete a project
    #[command(alias = "rm")]
    Delete {
        /// Project ID
        id: i64,

        /// Skip confirmation
        #[arg(short, long)]
        force: bool,
    },
}

#[derive(Subcommand)]
pub enum ItemCommands {
    /// Add a new item
    Add { title: String },
}

#[derive(Clone, Copy, ValueEnum)]
pub enum ItemKindArg {
    Todo,
    Task,
    Idea,
}

impl From<ItemKindArg> for ItemKind {
    fn from(arg: ItemKindArg) -> Self {
        match arg {
            ItemKindArg::Todo => ItemKind::Todo,
            ItemKindArg::Task => ItemKind::Task,
            ItemKindArg::Idea => ItemKind::Idea,
        }
    }
}

#[derive(Clone, Copy, ValueEnum)]
pub enum StatusArg {
    Pending,
    #[value(alias = "wip")]
    InProgress,
    #[value(alias = "done")]
    Completed,
    Archived,
}

impl From<StatusArg> for ItemStatus {
    fn from(arg: StatusArg) -> Self {
        match arg {
            StatusArg::Pending => ItemStatus::Pending,
            StatusArg::InProgress => ItemStatus::InProgress,
            StatusArg::Completed => ItemStatus::Completed,
            StatusArg::Archived => ItemStatus::Archived,
        }
    }
}

#[derive(Clone, Copy, ValueEnum)]
pub enum PriorityArg {
    Low,
    #[value(alias = "med")]
    Medium,
    High,
    #[value(alias = "crit")]
    Critical,
}

impl From<PriorityArg> for Priority {
    fn from(arg: PriorityArg) -> Self {
        match arg {
            PriorityArg::Low => Priority::Low,
            PriorityArg::Medium => Priority::Medium,
            PriorityArg::High => Priority::High,
            PriorityArg::Critical => Priority::Critical,
        }
    }
}
