use clap::{Parser, Subcommand};
use std::fs;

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
        Command::List => list_recipes(),
        Command::Show { name } => show_recipe(&name),
    }
}

fn list_recipes() {
    for entry in fs::read_dir("recipes").expect("no recipes folder") {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "md") {
            println!("{}", path.file_stem().unwrap().to_string_lossy());
        }
    }
}

fn show_recipe(name: &str) {
    let text = fs::read_to_string(format!("recipes/{name}.md")).expect("recipe not found");
    println!("{text}");
}
