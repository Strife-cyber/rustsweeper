mod config;
mod cleaner;
mod scanner;
mod analyzer;
mod ui;

use std::path::PathBuf;
use clap::{Parser, Subcommand};

/// Rust Cleaner CLI
#[derive(Parser)]
#[command(author, version, about)]
struct Cli {
    /// Path to scan
    #[arg(value_parser = clap::value_parser!(PathBuf))]
    path: PathBuf,

    /// Path to configuration JSON
    #[arg(short, long, value_parser = clap::value_parser!(PathBuf), default_value = "categories.json")]
    config: PathBuf,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Scan and show summary
    Analyze,

    /// Delete files
    Clean {
        /// Dry run only (no deletion)
        #[arg(long)]
        dry_run: bool,

        /// Only delete/move this category
        #[arg(long)]
        category: Option<String>,

        /// Use quarantine folder
        #[arg(long)]
        quarantine: bool,
    },

    /// Launch interactive UI
    Ui,
}

fn main() {
    let cli = Cli::parse();

    // Load configuration
    let cfg = config::Config::load(cli.config.to_str().unwrap());

    // Scan directory
    let entries = scanner::scan_dir(&cli.path);

    match cli.command {
        Commands::Analyze => {
            let result = analyzer::analyze_files(&entries, &cfg);
            println!("Analysis Summary");
            println!("Total files: {}", result.total_files);
            println!("Total size: {:.2} MB", result.total_size as f64 / 1_048_576.0);
            println!("By category:");
            for (cat, stats) in result.by_category {
                println!(
                    "  - {}: {} files, {:.2} MB",
                    cat,
                    stats.file_count,
                    stats.total_size as f64 / 1_048_576.0
                );
            }
        }

        Commands::Clean { dry_run, category, quarantine } => {
            let filtered_entries: Vec<_> = if let Some(cat) = category {
                entries.into_iter()
                    .filter(|e| analyzer::categorize_file(&e.path, &cfg) == cat)
                    .collect()
            } else {
                entries
            };

            cleaner::clean_files(&filtered_entries, dry_run, quarantine, &cfg);
        }

        Commands::Ui => {
            let mut app = ui::App::new(cli.path, cfg);
            if let Err(e) = ui::run_ui(&mut app) {
                eprintln!("Erreur lors de l'exécution de l'UI: {}", e);
                std::process::exit(1);
            }
        }
    }
}
