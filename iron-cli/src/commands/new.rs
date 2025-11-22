//! Create new Iron project

use crate::templates::ProjectTemplate;
use anyhow::{Context, Result};
use colored::*;
use std::fs;
use std::path::Path;

pub async fn create_project(name: &str, with_db: bool) -> Result<()> {
    println!("{}", "🦀 Creating new Iron project...".bright_cyan());
    println!();

    // Validate project name
    if !is_valid_project_name(name) {
        anyhow::bail!(
            "Invalid project name '{}'. Use lowercase letters, numbers, hyphens, and underscores.",
            name
        );
    }

    let project_path = Path::new(name);

    // Check if directory already exists
    if project_path.exists() {
        anyhow::bail!(
            "Directory '{}' already exists. Please choose a different name.",
            name
        );
    }

    // Create project structure
    println!("📁 Creating project structure...");
    create_directory_structure(project_path, with_db)?;

    // Generate and write template files
    println!("📝 Generating files...");
    let template = ProjectTemplate::new(name, with_db);
    let has_ssr = template.app_component.is_some();
    write_template_files(project_path, &template)?;

    // Success message
    println!();
    println!("{}", "✅ Project created successfully!".bright_green());
    println!();

    // Feature summary
    if has_ssr {
        println!("  {} Leptos SSR enabled with file-based routing", "⚡".bright_yellow());
    }
    if with_db {
        println!("  {} PostgreSQL database integration", "🗄️".bright_blue());
    }
    println!();

    println!("Next steps:");
    println!("  {} {}", "cd".bright_white(), name.bright_white());

    if with_db {
        println!();
        println!("  {} Database setup:", "📦".bright_cyan());
        println!(
            "    {} {}",
            "1. Copy".bright_white(),
            ".env.example to .env and configure your DATABASE_URL".bright_white()
        );
        println!(
            "    {} {}",
            "2. Create database:".bright_white(),
            "psql -c 'CREATE DATABASE iron_dev'".bright_white()
        );
        println!(
            "    {} {}",
            "3. Run migrations:".bright_white(),
            "sqlx migrate run".bright_white()
        );
    }

    println!();
    println!("  {} Start development server:", "🚀".bright_cyan());
    println!(
        "    {} {}",
        "cargo".bright_white(),
        "run".bright_white()
    );

    if has_ssr {
        println!();
        println!("  {} Your Leptos app will be available at:", "🌐".bright_cyan());
        println!(
            "    {} {}",
            "Visit".bright_white(),
            "http://localhost:3000".bright_white()
        );
    } else if with_db {
        println!();
        println!("  {} Health check:", "🏥".bright_cyan());
        println!(
            "    {} {}",
            "Visit".bright_white(),
            "http://localhost:3000/health".bright_white()
        );
    }

    println!();
    println!("Happy coding! 🚀");

    Ok(())
}

fn is_valid_project_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

fn create_directory_structure(base: &Path, with_db: bool) -> Result<()> {
    let mut dirs = vec![
        base.to_path_buf(),
        base.join("src"),
        base.join("src/routes"),
    ];

    if with_db {
        dirs.push(base.join("migrations"));
    }

    for dir in dirs {
        fs::create_dir_all(&dir)
            .with_context(|| format!("Failed to create directory: {}", dir.display()))?;
    }

    Ok(())
}

fn write_template_files(base: &Path, template: &ProjectTemplate) -> Result<()> {
    // Always create these files
    let mut files: Vec<(&str, &String)> = vec![
        ("Cargo.toml", &template.cargo_toml),
        ("iron.toml", &template.iron_toml),
        ("src/main.rs", &template.main_rs),
        (".gitignore", &template.gitignore),
    ];

    // Choose the appropriate route template
    if let Some(db_route) = &template.db_route {
        files.push(("src/routes/mod.rs", db_route));
    } else {
        files.push(("src/routes/mod.rs", &template.index_route));
    }

    // Write all files
    for (path, content) in &files {
        let file_path = base.join(path);
        fs::write(&file_path, content)
            .with_context(|| format!("Failed to write file: {}", file_path.display()))?;
        println!("  {} {}", "Created".green(), path);
    }

    // Write database-specific files if present
    if let Some(env_content) = &template.env_example {
        let file_path = base.join(".env.example");
        fs::write(&file_path, env_content)
            .with_context(|| format!("Failed to write file: {}", file_path.display()))?;
        println!("  {} {}", "Created".green(), ".env.example");
    }

    // Write app component if SSR is enabled
    if let Some(app_content) = &template.app_component {
        let file_path = base.join("src/app.rs");
        fs::write(&file_path, app_content)
            .with_context(|| format!("Failed to write file: {}", file_path.display()))?;
        println!("  {} {}", "Created".green(), "src/app.rs");
    }

    Ok(())
}
