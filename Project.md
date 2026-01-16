# Mindbox - Task, Todo & Idea Tracker

## Overview

Mindbox is a command-line task management tool written in Rust that tracks todos, tasks, and ideas. It features SQLite storage and now includes an MCP (Model Context Protocol) server for LLM integration.

## Project Structure

```
mindbox/
  src/
    main.rs              # CLI binary entry point
    lib.rs               # Library crate (shared by CLI and MCP)
    cli/
      mod.rs             # CLI module exports
      commands.rs        # Clap CLI command definitions
      display.rs         # Table output formatting
    db/
      mod.rs             # Database module exports
      schema.rs          # SQLite schema initialization
      repository.rs      # Repository pattern for data access
    models/
      mod.rs             # Model exports
      item.rs            # Item model (todos, tasks, ideas)
      project.rs         # Project model
    mcp/
      mod.rs             # MCP module exports
      server.rs          # MCP server with 14 tools
    bin/
      mindbox-mcp.rs     # MCP server binary entry point
  tests/
    results/             # Integration test results
```

## Key Components

### Models
- **Item**: Represents a todo, task, or idea with properties:
  - kind (Todo/Task/Idea)
  - title, description
  - status (Pending/InProgress/Completed/Archived)
  - priority (Low/Medium/High/Critical)
  - due_date, tags, project_id
  - timestamps (created_at, updated_at, completed_at)

- **Project**: Groups related items together
  - name, description
  - archived flag
  - timestamps

### Database
- SQLite database stored at `~/.mindbox/mindbox.db`
- Repository pattern for CRUD operations
- ItemFilters for querying with optional filters

### CLI Commands
```bash
mindbox add <kind> <title>     # Add item (todo/task/idea)
mindbox list                   # List items with filters
mindbox show <id>              # Show item details
mindbox complete <ids>         # Mark items completed
mindbox status <id> <status>   # Change item status
mindbox update <id>            # Update item properties
mindbox delete <ids>           # Delete items

mindbox project add <name>     # Add project
mindbox project list           # List projects
mindbox project show <id>      # Show project with items
mindbox project update <id>    # Update project
mindbox project archive <id>   # Archive project
mindbox project delete <id>    # Delete project

mindbox stats                  # Show statistics
```

### MCP Server
The MCP server (`mindbox-mcp`) exposes these tools for LLM integration:

| Tool | Description |
|------|-------------|
| `add_item` | Create a new todo, task, or idea |
| `list_items` | List items with optional filters |
| `get_item` | Get item details by ID |
| `complete_item` | Mark items as completed |
| `update_item` | Update item properties |
| `delete_item` | Delete an item |
| `set_item_status` | Change item status |
| `add_project` | Create a new project |
| `list_projects` | List all projects |
| `get_project` | Get project with its items |
| `update_project` | Update project properties |
| `archive_project` | Archive a project |
| `delete_project` | Delete a project |
| `get_stats` | Get item statistics |

## Configuration

### MCP Server Setup (Claude Code)

Add to `~/.claude.json`:
```json
{
  "mcpServers": {
    "mindbox": {
      "command": "/Users/awood/mindbox/target/release/mindbox-mcp"
    }
  }
}
```

## Development

### Build
```bash
cargo build              # Debug build
cargo build --release    # Release build
```

### Test
```bash
cargo test               # Run all tests
cargo test --lib         # Run unit tests only
```

### Lint
```bash
cargo fmt                # Format code
cargo clippy             # Run linter
```

## Dependencies

- **rusqlite**: SQLite database with bundled SQLite
- **clap**: CLI argument parsing with derive macros
- **chrono**: Date/time handling
- **serde/serde_json**: Serialization
- **tabled**: Table output formatting
- **dirs**: Home directory resolution
- **rmcp**: MCP server implementation
- **tokio**: Async runtime for MCP
- **schemars**: JSON schema generation for MCP tools

## Current State

- All 14 unit tests passing
- CLI fully functional
- MCP server fully tested and operational
- GitHub repository: https://github.com/folknology/mindbox

## Testing

Unit tests are in `src/` alongside the code they test. Integration test results are stored in `tests/results/`.

### Test Results

| Date | Test | Result | Report |
|------|------|--------|--------|
| 2026-01-16 | MCP Integration | PASS (14/14) | [mcp-integration-2026-01-16.md](tests/results/mcp-integration-2026-01-16.md) |

## Next Steps

1. Consider adding tag-based filtering to list_items
2. Add search functionality across items
3. Consider recurring tasks feature
