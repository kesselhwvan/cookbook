//! The subcommands: make, diff, draft, list, show and jsonld.

use crate::source::{self, recipe_files};
use crate::{book, jsonld, lang, pdf};
use anyhow::{Context, Result, bail};
use std::fs;
use std::path::{Path, PathBuf};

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

/// Makes the English and the Dutch cookbook in `output`.
pub fn make(eng: &Path, nl: &Path, output: &Path) -> Result<()> {
    fs::create_dir_all(output)?;
    let english = source::load_dir(eng)?;
    let path = output.join(lang::ENGLISH.file);
    println!("English: {}", path.display());
    pdf::render(&book::build(&english, &lang::ENGLISH), &path)?;

    let path = output.join(lang::DUTCH.file);
    println!("Dutch: {}", path.display());
    let dutch = if nl.is_dir() { source::load_dir(nl)? } else { Vec::new() };
    pdf::render(&book::build(&dutch, &lang::DUTCH), &path)?;

    let report = translations(eng, nl)?;
    let (missing, outdated) = (report.count(State::Missing), report.count(State::Outdated));
    if missing + outdated > 0 {
        eprintln!(
            "warning: the Dutch book lacks {missing} recipe(s) and has {outdated} outdated; run `cargo run -- diff`"
        );
    }
    println!("Done");
    Ok(())
}

/// Builds a PDF of the draft recipes, in English.
pub fn draft(dir: &Path, output: &Path) -> Result<()> {
    let recipes = source::load_dir(dir)?;
    pdf::render(&book::build(&recipes, &lang::ENGLISH), output)?;
    println!("Done");
    Ok(())
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    /// No Dutch file.
    Missing,
    /// The English file changed after it was translated.
    Outdated,
    UpToDate,
    /// A Dutch file without an English one.
    Extra,
}

struct Report(Vec<(State, PathBuf, String)>);

impl Report {
    fn count(&self, state: State) -> usize {
        self.0.iter().filter(|(s, _, _)| *s == state).count()
    }
}

/// Compares every English recipe with its Dutch translation: the file at the
/// same path under `nl`, which records the fingerprint of the English file
/// it was translated from. Returns state, path relative to the recipe
/// folders, and the English fingerprint.
fn translations(eng: &Path, nl: &Path) -> Result<Report> {
    let mut report = Vec::new();
    for path in recipe_files(eng)? {
        let rel = path.strip_prefix(eng).unwrap_or(&path).to_path_buf();
        let print = source::fingerprint(&fs::read_to_string(&path)?);
        let dutch = nl.join(&rel);
        let state = if !dutch.is_file() {
            State::Missing
        } else {
            let recipe = source::load_file(&dutch).with_context(|| format!("in {}", dutch.display()))?;
            if recipe.source_fingerprint.as_deref() == Some(print.as_str()) { State::UpToDate } else { State::Outdated }
        };
        report.push((state, rel, print));
    }
    if nl.is_dir() {
        for path in recipe_files(nl)? {
            let rel = path.strip_prefix(nl).unwrap_or(&path).to_path_buf();
            if !eng.join(&rel).is_file() {
                report.push((State::Extra, rel, String::new()));
            }
        }
    }
    Ok(Report(report))
}

/// Lists the recipes whose Dutch translation is missing, outdated, or has
/// no English recipe. Draft recipes are not part of the books and are skipped.
pub fn diff(eng: &Path, nl: &Path) -> Result<()> {
    let report = translations(eng, nl)?;
    for (state, rel, print) in &report.0 {
        let rel = rel.with_extension("");
        match state {
            State::Missing => println!("missing   {:<50} sourceFingerprint: {print}", rel.display()),
            State::Outdated => println!("outdated  {:<50} sourceFingerprint: {print}", rel.display()),
            State::Extra => println!("extra     {}  (no English recipe)", rel.display()),
            State::UpToDate => {}
        }
    }
    let total = report.0.iter().filter(|(s, _, _)| *s != State::Extra).count();
    let (missing, outdated, extra) =
        (report.count(State::Missing), report.count(State::Outdated), report.count(State::Extra));
    if missing + outdated + extra == 0 {
        println!("All {total} recipes are translated into Dutch and up to date.");
    } else {
        println!(
            "{} of {total} recipes translated and up to date: {missing} missing, {outdated} outdated, {extra} extra.",
            report.count(State::UpToDate)
        );
    }
    Ok(())
}

/// Writes one schema.org JSON-LD file per recipe, named after the recipe
/// file (e.g. `tzatziki.jsonld`), to `output/en` and `output/nl`.
pub fn export_jsonld(eng: &Path, nl: &Path, output: &Path) -> Result<()> {
    for (dir, lang) in [(eng, &lang::ENGLISH), (nl, &lang::DUTCH)] {
        let recipes = if dir.is_dir() { source::load_dir(dir)? } else { Vec::new() };
        let folder = output.join(lang.code);
        fs::create_dir_all(&folder)?;
        for r in &recipes {
            let path = folder.join(format!("{}.jsonld", r.file));
            fs::write(&path, serde_json::to_string_pretty(&jsonld::to_jsonld(r, lang))? + "\n")?;
        }
        println!("Wrote {} JSON-LD file(s) to {}", recipes.len(), folder.display());
    }
    Ok(())
}
