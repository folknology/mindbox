# Mindbox

A command-line tool for tracking todos, tasks, and ideas with full project management.

## Features

- Track three types of items: todos, tasks, and ideas
- Organize items into projects
- Priority levels: low, medium, high, critical
- Due dates with overdue tracking
- Status management: pending, in-progress, completed, archived
- Tags for categorization
- Statistics and reporting

## Installation

```bash
cargo build --release
# Binary will be at target/release/mindbox
```

## Usage

### Items

```bash
# Add items
mindbox add todo "Write documentation" -p high -D 2025-01-20
mindbox add task "Review pull request" -d "Check the API changes"
mindbox add idea "Add export feature"

# List items
mindbox list                    # All items
mindbox list -k todo            # Only todos
mindbox list -s pending         # By status
mindbox list -p high            # By priority

# Manage items
mindbox show 1                  # Show item details
mindbox complete 1 2 3          # Mark as completed
mindbox status 1 in-progress    # Change status
mindbox update 1 -t "New title" # Update item
mindbox delete 1                # Delete item
```

### Projects

```bash
# Create project
mindbox project add "Website Redesign" -d "Q1 2025 project"

# List projects
mindbox project list

# Show project with its items
mindbox project show 1

# Update/archive/delete
mindbox project update 1 -n "New name"
mindbox project archive 1
mindbox project delete 1
```

### Statistics

```bash
mindbox stats
```

## Data Storage

Data is stored in SQLite at:
- macOS: `~/Library/Application Support/mindbox/mindbox.db`
- Linux: `~/.local/share/mindbox/mindbox.db`

## Development

```bash
cargo build         # Build
cargo test          # Run tests
cargo clippy        # Lint
cargo fmt           # Format
```
