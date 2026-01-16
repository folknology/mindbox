//! Mindbox - A library for tracking todos, tasks, and ideas with full project management.
//!
//! This library provides the core functionality for mindbox, including:
//! - Data models for items (todos, tasks, ideas) and projects
//! - SQLite database operations via the Repository
//! - CLI components for the command-line interface
//! - MCP server for LLM integration

pub mod cli;
pub mod db;
pub mod mcp;
pub mod models;

pub use db::{ItemFilters, Repository, Stats};
pub use models::{Item, ItemKind, ItemStatus, Priority, Project};
