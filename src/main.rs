//! Markdown recipes -> Recipe (data) -> Book (chapters of Doc, formatted text) -> PDF.

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

mod book;
mod commands;
mod format;
mod pdf;
mod source;

/// Cookbook
#[derive(Parser)]
struct Cli {
    /// Folder with the Markdown recipes (searched recursively)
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
            // 2. Conversion layer: format each recipe and group them into chapters.
            let book = book::build(&recipes);
            // 3. Output layer: render the book to a PDF.
            pdf::render(&book, &output)?;
            println!(
                "Wrote {} recipe(s) in {} chapter(s) to {}",
                recipes.len(),
                book.chapters.len(),
                output.display()
            );
            Ok(())
        }
    }
}
