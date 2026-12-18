//! Markdown recipes -> Recipe (data) -> Book (chapters of Doc, formatted text) -> PDF,
//! or Recipe -> schema.org JSON-LD. English recipes are the source; Dutch
//! translations live in a second folder with the same layout.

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
    /// Folder with the English recipes (searched recursively)
    #[arg(short, long, global = true, default_value = "recipes-eng")]
    recipes: PathBuf,

    /// Folder with the Dutch translations, in the same chapter folders
    #[arg(long, global = true, default_value = "recipes-nl")]
    recipes_nl: PathBuf,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Make the cookbook in English (cookbook.pdf) and Dutch (kookboek.pdf)
    Make {
        /// Output folder
        #[arg(short, long, default_value = ".")]
        output: PathBuf,
    },
    /// List the recipes that are not translated into Dutch, or whose English
    /// version changed since the translation
    Diff,
    /// Build a PDF of the recipes in the draft folder, to review them
    Draft {
        /// Output file
        #[arg(short, long, default_value = "draft.pdf")]
        output: PathBuf,
    },
    /// List all recipes
    List,
    /// Show one recipe
    Show { name: String },
    /// Export every recipe as a schema.org JSON-LD file, in English and Dutch
    Jsonld {
        /// Output folder
        #[arg(short, long, default_value = "jsonld")]
        output: PathBuf,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let (eng, nl) = (&cli.recipes, &cli.recipes_nl);

    match cli.command {
        Command::Make { output } => commands::make(eng, nl, &output),
        Command::Diff => commands::diff(eng, nl),
        Command::Draft { output } => commands::draft(&eng.join(source::DRAFT_FOLDER), &output),
        Command::List => commands::list_recipes(eng),
        Command::Show { name } => commands::show_recipe(eng, &name),
        Command::Jsonld { output } => commands::export_jsonld(eng, nl, &output),
    }
}
