mod commands;
mod templates;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "iron")]
#[command(about = "Iron - Fullstack Rust Web Framework", long_about = None)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new Iron project
    New {
        /// Name of the project
        name: String,

        /// Skip database setup
        #[arg(long)]
        no_db: bool,
    },

    /// Start development server with hot reload
    Dev {
        /// Port to run on
        #[arg(short, long, default_value = "3000")]
        port: u16,

        /// Don't auto-open browser
        #[arg(long)]
        no_open: bool,

        /// Development server with optimizations
        #[arg(long)]
        release: bool,

        /// Optimize WASM during development
        #[arg(long)]
        wasm_opt: bool,
    },

    /// Build for production
    Build {
        /// Enable release optimizations
        #[arg(long)]
        release: bool,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::New { name, no_db } => {
            commands::new::create_project(&name, !no_db).await?;
        }
        Commands::Dev { port, no_open, release, wasm_opt } => {
            commands::dev::start_dev_server_with_options(
                port,
                release,
                wasm_opt,
                !no_open,
            ).await?;
        }
        Commands::Build { release } => {
            commands::build::build_project(release).await?;
        }
    }

    Ok(())
}
