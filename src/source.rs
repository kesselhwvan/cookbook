//! Source layer: reads Markdown files and parses them into `Recipe` values.
//! The YAML front matter becomes typed fields; the Markdown body becomes
//! sections split on `##` headings.

use anyhow::{Context, Result, bail};
use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};
use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Deserialize)]
pub struct Recipe {
    pub title: String,
    /// Chapter slug, e.g. `dinner`. Decides where the recipe goes in the book.
    pub chapter: String,
    /// Group within the chapter, e.g. `pasta`. Missing or equal to the
    /// chapter means the recipe is not grouped.
    pub category: Option<String>,
    pub cuisine: Option<String>,
    // Read but not printed yet.
    #[allow(dead_code)]
    pub created: Option<String>,
    #[allow(dead_code)]
    pub modified: Option<String>,
    #[allow(dead_code)]
    pub image: Option<String>,
    #[serde(default)]
    pub equipment: Vec<String>,
    pub time: Option<Time>,
    #[serde(rename = "yield")]
    pub yields: Option<Yield>,
    #[serde(default)]
    pub dietary_restrictions: Dietary,
    #[serde(default)]
    pub ingredients: Vec<Ingredient>,
    /// Filled from the Markdown body, not the front matter.
    #[serde(skip)]
    pub sections: Vec<Section>,
}

#[derive(Debug, Deserialize)]
pub struct Time {
    pub value: f64,
    pub unit: String,
}

#[derive(Debug, Deserialize)]
pub struct Yield {
    pub servings: Option<u32>,
    pub quantity: Option<f64>,
    pub unit: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Dietary {
    pub gluten_free: bool,
    pub lactose_free: bool,
    pub dairy_free: bool,
    pub egg_free: bool,
    pub nut_free: bool,
    pub peanut_free: bool,
    pub soy_free: bool,
}

#[derive(Debug, Deserialize)]
pub struct Ingredient {
    pub name: String,
    pub quantity: Option<Quantity>,
    pub unit: Option<String>,
    #[serde(default)]
    pub optional: bool,
}

/// `quantity: 150` or `quantity: adjust to taste`.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum Quantity {
    Number(f64),
    Text(String),
}

#[derive(Debug)]
pub struct Section {
    pub heading: String,
    pub blocks: Vec<Block>,
}

#[derive(Debug, Clone)]
pub enum Block {
    Paragraph(String),
    Numbered(Vec<String>),
    Bullets(Vec<String>),
}

/// Folder holding the recipe template; it is not part of the book.
const TEMPLATE_FOLDER: &str = "template";

/// Every recipe file under `dir`, searched recursively and sorted by path.
/// The template folder is skipped.
pub fn recipe_files(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir).with_context(|| format!("reading {}", dir.display()))? {
        let path = entry?.path();
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n != TEMPLATE_FOLDER) {
                files.extend(recipe_files(&path)?);
            }
        } else if path.extension().is_some_and(|e| e == "md") {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

/// Loads every recipe under `dir`, in path order. A recipe is known by its
/// file name (e.g. `tzatziki`), so two files with the same name are a warning.
pub fn load_dir(dir: &Path) -> Result<Vec<Recipe>> {
    let mut recipes = Vec::new();
    for path in recipe_files(dir)? {
        let recipe = load_file(&path).with_context(|| format!("in {}", path.display()))?;
        // The front matter decides the chapter; a different folder is only a warning.
        let folder = path.parent().filter(|p| *p != dir).and_then(|p| p.file_name());
        if let Some(folder) = folder
            && folder.to_string_lossy() != recipe.chapter
        {
            eprintln!(
                "warning: {} has chapter '{}' but is in folder '{}'",
                path.display(),
                recipe.chapter,
                folder.to_string_lossy()
            );
        }
        recipes.push((path, recipe));
    }
    let mut seen = std::collections::HashMap::new();
    for (path, _) in &recipes {
        if let Some(first) = seen.insert(path.file_stem(), path) {
            eprintln!("warning: {} and {} have the same file name", first.display(), path.display());
        }
    }
    Ok(recipes.into_iter().map(|(_, r)| r).collect())
}

pub fn load_file(path: &Path) -> Result<Recipe> {
    let text = std::fs::read_to_string(path)?;
    let (front, body) = split_front_matter(&text)?;
    let mut recipe: Recipe = serde_yaml::from_str(front).context("invalid front matter")?;
    recipe.chapter = recipe.chapter.trim().to_lowercase();
    recipe.category = recipe.category.map(|c| c.trim().to_lowercase()).filter(|c| !c.is_empty());
    if recipe.chapter.is_empty() {
        bail!("'chapter' in the front matter is empty");
    }
    recipe.sections = parse_body(body);
    Ok(recipe)
}

/// Splits `---\n<yaml>\n---\n<markdown>` into its two parts.
fn split_front_matter(text: &str) -> Result<(&str, &str)> {
    let text = text.trim_start_matches('\u{feff}');
    let Some(rest) = text.strip_prefix("---") else {
        bail!("file does not start with '---' front matter");
    };
    let Some(end) = rest.find("\n---") else {
        bail!("front matter has no closing '---'");
    };
    let front = &rest[..end];
    // The body starts on the line after the closing '---'. Trimming dashes
    // instead would eat the '-' of a body that starts with a bullet list.
    let after = &rest[end + 1..];
    let body = after.split_once('\n').map_or("", |(_, body)| body);
    Ok((front, body))
}

/// Turns the Markdown body into sections. `#` headings are skipped because
/// the title comes from the front matter. Inline styling is flattened.
fn parse_body(body: &str) -> Vec<Section> {
    let mut sections: Vec<Section> = Vec::new();
    let mut text = String::new(); // text of the current paragraph or item
    let mut items: Vec<String> = Vec::new();
    let mut ordered = false;
    let mut in_item = false;

    let current = |sections: &mut Vec<Section>| -> usize {
        if sections.is_empty() {
            sections.push(Section { heading: String::new(), blocks: Vec::new() });
        }
        sections.len() - 1
    };

    for event in Parser::new(body) {
        match event {
            Event::Start(Tag::Heading { .. }) => {
                text.clear();
            }
            Event::End(TagEnd::Heading(level)) => {
                if level != HeadingLevel::H1 {
                    sections.push(Section { heading: text.trim().to_string(), blocks: Vec::new() });
                }
                text.clear();
            }
            Event::Start(Tag::List(start)) => {
                ordered = start.is_some();
                items.clear();
            }
            Event::End(TagEnd::List(_)) => {
                let i = current(&mut sections);
                let list = std::mem::take(&mut items);
                let block = if ordered { Block::Numbered(list) } else { Block::Bullets(list) };
                sections[i].blocks.push(block);
            }
            Event::Start(Tag::Item) => {
                in_item = true;
                text.clear();
            }
            Event::End(TagEnd::Item) => {
                items.push(text.trim().to_string());
                in_item = false;
                text.clear();
            }
            Event::Start(Tag::Paragraph) if !in_item => text.clear(),
            Event::End(TagEnd::Paragraph) if !in_item => {
                let i = current(&mut sections);
                sections[i].blocks.push(Block::Paragraph(text.trim().to_string()));
                text.clear();
            }
            Event::End(TagEnd::Paragraph) => text.push(' '), // loose list item
            Event::Text(t) | Event::Code(t) => text.push_str(&t),
            Event::SoftBreak | Event::HardBreak => text.push(' '),
            _ => {}
        }
    }
    sections
}
