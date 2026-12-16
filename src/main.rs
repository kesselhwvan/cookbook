//! Markdown recipes -> Recipe (data) -> Doc (formatted text) -> PDF.

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

mod commands;
mod format;
mod pdf;
mod source;

/// Cookbook
#[derive(Parser)]
struct Cli {
    /// Folder with the Markdown recipes
    #[arg(short, long, global = true, default_value = "recipes")]
    recipes: PathBuf,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List all recipes
    List,
    /// Show one recipe
    Show { name: String },
    /// Export all recipes to one PDF
    Pdf {
        /// Output file
        #[arg(short, long, default_value = "cookbook.pdf")]
        output: PathBuf,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::List => commands::list_recipes(&cli.recipes),
        Command::Show { name } => commands::show_recipe(&cli.recipes, &name),
        Command::Pdf { output } => {
            // 1. Source layer: read and parse every .md file.
            let recipes = source::load_dir(&cli.recipes)?;
            // 2. Conversion layer: turn raw data into display-ready text.
            let docs: Vec<format::Doc> = recipes.iter().map(format::to_doc).collect();
            // 3. Output layer: render the formatted text to a PDF.
            pdf::render(&docs, &output)?;
            println!("Wrote {} recipe(s) to {}", docs.len(), output.display());
            Ok(())
        }
    }
}
