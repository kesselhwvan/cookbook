use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

pub fn list_recipes(dir: &Path) -> Result<()> {
    for entry in fs::read_dir(dir).with_context(|| format!("no recipes folder at {}", dir.display()))? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "md") {
            println!("{}", path.file_stem().unwrap().to_string_lossy());
        }
    }
    Ok(())
}

pub fn show_recipe(dir: &Path, name: &str) -> Result<()> {
    let path = dir.join(format!("{name}.md"));
    let text = fs::read_to_string(&path).with_context(|| format!("recipe not found: {}", path.display()))?;
    println!("{text}");
    Ok(())
}
