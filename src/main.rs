//! Markdown recipes -> Recipe (data) -> Book (chapters of Doc, formatted text) -> PDF,
//! or Recipe -> schema.org JSON-LD.

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;


mod book;
mod commands;
mod format;
mod jsonld;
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
    /// Build the cookbook PDF from all recipes
    Book {
        /// Output file
        #[arg(short, long, default_value = "cookbook.pdf")]
        output: PathBuf,
    },
    /// Build a PDF of the recipes in the drafts folder, to review them
    Drafts {
        /// Output file
        #[arg(short, long, default_value = "drafts.pdf")]
        output: PathBuf,
    },
    /// Export every recipe as a schema.org JSON-LD file
    Jsonld {
        /// Output folder
        #[arg(short, long, default_value = "jsonld")]
        output: PathBuf,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::List => commands::list_recipes(&cli.recipes),
        Command::Show { name } => commands::show_recipe(&cli.recipes, &name),
        Command::Book { output } => commands::export_pdf(&cli.recipes, &output),
        Command::Drafts { output } => commands::export_pdf(&cli.recipes.join(source::DRAFTS_FOLDER), &output),
        Command::Jsonld { output } => commands::export_jsonld(&cli.recipes, &output),
    }
}
