//! MCP (Model Context Protocol) server implementation for mindbox.
//!
//! This module provides an MCP server that exposes mindbox functionality
//! as tools that can be called by LLMs like Claude.

mod server;

pub use server::MindboxMcpServer;
