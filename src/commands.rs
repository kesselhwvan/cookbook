//! The subcommands: list, show, book, drafts and jsonld.

use crate::source::{self, recipe_files};
use crate::{book, jsonld, pdf};
use anyhow::{Result, bail};
use std::fs;
use std::path::Path;

pub fn list_recipes(dir: &Path) -> Result<()> {
    for path in recipe_files(dir)? {
        let rel = path.strip_prefix(dir).unwrap_or(&path).with_extension("");
        println!("{}", rel.display());
    }
    Ok(())
}

/// Shows a recipe by file name, e.g. `tzatziki`, in any chapter folder.
pub fn show_recipe(dir: &Path, name: &str) -> Result<()> {
    let found = recipe_files(dir)?
        .into_iter()
        .find(|p| p.file_stem().is_some_and(|s| s == name));
    let Some(path) = found else {
        bail!("recipe not found: {name}");
    };
    println!("{}", fs::read_to_string(&path)?);
    Ok(())
}

/// Reads every recipe and writes the whole book to `output`.
pub fn export_pdf(dir: &Path, output: &Path) -> Result<()> {
    // 1. Source layer: read and parse every .md file.
    let recipes = source::load_dir(dir)?;
    // 2. Conversion layer: format each recipe and group them into chapters.
    let book = book::build(&recipes);
    // 3. Output layer: render the book to a PDF.
    pdf::render(&book, output)?;
    println!("Done");
    Ok(())
}

/// Writes one schema.org JSON-LD file per recipe to the folder `output`,
/// named after the recipe file, e.g. `tzatziki.jsonld`.
pub fn export_jsonld(dir: &Path, output: &Path) -> Result<()> {
    let recipes = source::load_dir(dir)?;
    fs::create_dir_all(output)?;
    for r in &recipes {
        let path = output.join(format!("{}.jsonld", r.file));
        fs::write(&path, serde_json::to_string_pretty(&jsonld::to_jsonld(r))? + "\n")?;
    }
    println!("Wrote {} JSON-LD file(s) to {}", recipes.len(), output.display());
    Ok(())
}
