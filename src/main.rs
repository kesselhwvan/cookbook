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
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Command::List => commands::list_recipes(),
        Command::Show { name } => commands::show_recipe(&name),
    }
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Command::List => commands::list_recipes(),
        Command::Show { name } => commands::show_recipe(&name),
    }
}
