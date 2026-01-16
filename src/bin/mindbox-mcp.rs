//! MCP server binary for mindbox.
//!
//! This binary runs an MCP server that exposes mindbox functionality
//! as tools that can be called by LLMs like Claude.
//!
//! ## Usage
//!
//! Add to your Claude Code config (`~/.claude.json`):
//! ```json
//! {
//!   "mcpServers": {
//!     "mindbox": {
//!       "command": "/path/to/mindbox-mcp"
//!     }
//!   }
//! }
//! ```

use anyhow::Result;
use mindbox::mcp::MindboxMcpServer;
use rmcp::ServiceExt;
use rmcp::transport::stdio;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging to stderr (stdout is used for MCP communication)
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .target(env_logger::Target::Stderr)
        .init();

    log::info!("Starting mindbox MCP server v{}", env!("CARGO_PKG_VERSION"));

    // Create the MCP server
    let server = MindboxMcpServer::new()?;

    // Create stdio transport and run the server
    let service = server.serve(stdio()).await?;

    log::info!("MCP server ready, waiting for connections...");

    // Wait for the service to complete
    service.waiting().await?;

    log::info!("MCP server shutting down");
    Ok(())
}
