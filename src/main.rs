//! Markdown recipes -> Recipe (data) -> Book (chapters of Doc, formatted text) -> PDF,
//! or Recipe -> schema.org JSON-LD. The recipes and the book are in Dutch.

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;


mod book;
mod commands;
mod format;
mod jsonld;
mod lang;
mod pdf;
mod source;

/// Cookbook
#[derive(Parser)]
struct Cli {
    /// Folder with the Markdown recipes (searched recursively)
    #[arg(short, long, global = true, default_value = "recepten")]
    recipes: PathBuf,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Make the cookbook (kookboek.pdf)
    Make {
        /// Output folder
        #[arg(short, long, default_value = ".")]
        output: PathBuf,
    },
    /// Build a PDF of the draft recipes (recepten/concepten), to review them
    Draft {
        /// Output file
        #[arg(short, long, default_value = "concepten.pdf")]
        output: PathBuf,
    },
    /// List all recipes
    List,
    /// Show one recipe
    Show { name: String },
    /// Export every recipe as a schema.org JSON-LD file
    Jsonld {
        /// Output folder
        #[arg(short, long, default_value = "jsonld")]
        output: PathBuf,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let dir = &cli.recipes;

    match cli.command {
        Command::Make { output } => commands::make(dir, &output),
        Command::Draft { output } => commands::draft(&dir.join(source::DRAFT_FOLDER), &output),
        Command::List => commands::list_recipes(dir),
        Command::Show { name } => commands::show_recipe(dir, &name),
        Command::Jsonld { output } => commands::export_jsonld(dir, &output),
    }
}
