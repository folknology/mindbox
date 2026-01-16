use anyhow::{Context, Result};
use clap::Parser;

use mindbox::cli::{Cli, Commands, Display, ProjectCommands};
use mindbox::db::ItemFilters;
use mindbox::models::ItemStatus;
use mindbox::{Item, Project, Repository};

fn main() -> Result<()> {
    env_logger::init();

    let cli = Cli::parse();
    let repo = Repository::open_default().context("Failed to open database")?;

    match cli.command {
        Commands::Add {
            kind,
            title,
            description,
            priority,
            due,
            project,
            tags,
        } => {
            let mut item = Item::new(kind.into(), &title).with_priority(priority.into());

            if let Some(desc) = description {
                item = item.with_description(desc);
            }
            if let Some(due_date) = due {
                item = item.with_due_date(due_date);
            }
            if let Some(project_id) = project {
                item = item.with_project(project_id);
            }
            if let Some(tags_str) = tags {
                let tag_list: Vec<String> = tags_str
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                item = item.with_tags(tag_list);
            }

            let id = repo.create_item(&item)?;
            log::info!("Created {} with ID {}", item.kind, id);
            println!("Created {} #{}: {}", item.kind, id, title);
        }

        Commands::List {
            kind,
            status,
            project,
            priority,
            archived,
        } => {
            let filters = ItemFilters {
                kind: kind.map(Into::into),
                status: status.map(Into::into),
                project_id: project,
                priority: priority.map(Into::into),
                include_archived: archived,
            };

            let items = repo.list_items(&filters)?;
            Display::items(&items);
        }

        Commands::Show { id } => {
            let item = repo
                .get_item(id)?
                .context(format!("Item #{} not found", id))?;
            Display::item_detail(&item);
        }

        Commands::Complete { ids } => {
            for id in ids {
                repo.complete_item(id)?;
                log::info!("Completed item {}", id);
                println!("Completed item #{}", id);
            }
        }

        Commands::Status { id, status } => {
            let mut item = repo
                .get_item(id)?
                .context(format!("Item #{} not found", id))?;
            item.status = status.into();
            if item.status == ItemStatus::Completed {
                item.completed_at = Some(chrono::Utc::now());
            }
            repo.update_item(&item)?;
            log::info!("Updated item {} status to {}", id, item.status);
            println!("Updated item #{} status to {}", id, item.status);
        }

        Commands::Update {
            id,
            title,
            description,
            priority,
            due,
            project,
        } => {
            let mut item = repo
                .get_item(id)?
                .context(format!("Item #{} not found", id))?;

            if let Some(t) = title {
                item.title = t;
            }
            if let Some(d) = description {
                item.description = Some(d);
            }
            if let Some(p) = priority {
                item.priority = p.into();
            }
            if let Some(d) = due {
                item.due_date = Some(d);
            }
            if let Some(p) = project {
                item.project_id = Some(p);
            }

            repo.update_item(&item)?;
            log::info!("Updated item {}", id);
            println!("Updated item #{}", id);
        }

        Commands::Delete { ids, force } => {
            for id in ids {
                if !force {
                    let item = repo
                        .get_item(id)?
                        .context(format!("Item #{} not found", id))?;
                    println!("Delete '{}' (#{})? [y/N] ", item.title, id);

                    let mut input = String::new();
                    std::io::stdin().read_line(&mut input)?;
                    if !input.trim().eq_ignore_ascii_case("y") {
                        println!("Skipped.");
                        continue;
                    }
                }

                repo.delete_item(id)?;
                log::info!("Deleted item {}", id);
                println!("Deleted item #{}", id);
            }
        }

        Commands::Project(cmd) => match cmd {
            ProjectCommands::Add { name, description } => {
                let mut project = Project::new(&name);
                if let Some(desc) = description {
                    project = project.with_description(desc);
                }

                let id = repo.create_project(&project)?;
                log::info!("Created project {} with ID {}", name, id);
                println!("Created project #{}: {}", id, name);
            }

            ProjectCommands::List { archived } => {
                let projects = repo.list_projects(archived)?;
                Display::projects(&projects);
            }

            ProjectCommands::Show { id } => {
                let project = repo
                    .get_project(id)?
                    .context(format!("Project #{} not found", id))?;
                Display::project_detail(&project);

                // Also show items in this project
                let items = repo.list_items(&ItemFilters {
                    project_id: Some(id),
                    ..Default::default()
                })?;

                if !items.is_empty() {
                    println!("\nItems in this project:");
                    Display::items(&items);
                }
            }

            ProjectCommands::Update {
                id,
                name,
                description,
            } => {
                let mut project = repo
                    .get_project(id)?
                    .context(format!("Project #{} not found", id))?;

                if let Some(n) = name {
                    project.name = n;
                }
                if let Some(d) = description {
                    project.description = Some(d);
                }

                repo.update_project(&project)?;
                log::info!("Updated project {}", id);
                println!("Updated project #{}", id);
            }

            ProjectCommands::Archive { id } => {
                let mut project = repo
                    .get_project(id)?
                    .context(format!("Project #{} not found", id))?;
                project.archived = true;
                repo.update_project(&project)?;
                log::info!("Archived project {}", id);
                println!("Archived project #{}", id);
            }

            ProjectCommands::Delete { id, force } => {
                if !force {
                    let project = repo
                        .get_project(id)?
                        .context(format!("Project #{} not found", id))?;
                    println!("Delete project '{}' (#{})? [y/N] ", project.name, id);

                    let mut input = String::new();
                    std::io::stdin().read_line(&mut input)?;
                    if !input.trim().eq_ignore_ascii_case("y") {
                        println!("Skipped.");
                        return Ok(());
                    }
                }

                repo.delete_project(id)?;
                log::info!("Deleted project {}", id);
                println!("Deleted project #{}", id);
            }
        },

        Commands::Stats => {
            let stats = repo.get_stats()?;
            Display::stats(&stats);
        }
    }

    Ok(())
}
