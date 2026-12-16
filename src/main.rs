use clap::{Parser, Subcommand};
mod commands;
mod pdf;

/// Cookbook
#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List all recipes
    List,
    /// Show one recipe
    Show { name: String },
    /// export
    Pdf,
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Command::List => commands::list_recipes(),
        Command::Show { name } => commands::show_recipe(&name),
        Command::Pdf => pdf::print_pdf(),
    }
}
