use crate::source::recipe_files;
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
