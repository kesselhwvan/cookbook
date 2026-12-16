//! Conversion layer: turns a `Recipe` into a `Doc`, a list of display-ready
//! text blocks. All wording and number formatting lives here, so the PDF
//! renderer only lays out text and could be swapped for HTML or LaTeX.

use crate::source::{Block, Ingredient, Quantity, Recipe};

pub struct Doc {
    pub title: String,
    pub meta: Vec<String>,
    pub sections: Vec<DocSection>,
}

pub struct DocSection {
    pub heading: String,
    pub blocks: Vec<Block>,
}

pub fn to_doc(r: &Recipe) -> Doc {
    let mut meta = Vec::new();

    let mut line = Vec::new();
    if let Some(c) = &r.category {
        line.push(capitalize(c));
    }
    if let Some(c) = &r.cuisine {
        line.push(capitalize(c));
    }
    if let Some(t) = &r.time {
        line.push(format!("{} {}", number(t.value), t.unit));
    }
    if let Some(y) = &r.yields {
        let mut s = String::new();
        if let Some(n) = y.servings {
            s.push_str(&format!(
                "{n} {}",
                if n == 1 { "serving" } else { "servings" }
            ));
        }
        if let (Some(q), Some(u)) = (y.quantity, &y.unit) {
            let amount = format!("{} {u}", number(q));
            s = if s.is_empty() {
                amount
            } else {
                format!("{s} ({amount})")
            };
        }
        if !s.is_empty() {
            line.push(s);
        }
    }
    if !line.is_empty() {
        meta.push(line.join("  ·  "));
    }

    let diet = dietary_labels(r);
    if !diet.is_empty() {
        meta.push(diet.join(", "));
    }

    let mut sections = Vec::new();
    // Description first, then ingredients, equipment and the remaining sections.
    let (desc, rest): (Vec<_>, Vec<_>) = r
        .sections
        .iter()
        .partition(|s| s.heading.eq_ignore_ascii_case("description"));
    for s in desc {
        sections.push(DocSection {
            heading: String::new(),
            blocks: s.blocks.clone(),
        });
    }
    if !r.ingredients.is_empty() {
        sections.push(DocSection {
            heading: "Ingredients".into(),
            blocks: vec![Block::Bullets(
                r.ingredients.iter().map(ingredient).collect(),
            )],
        });
    }
    if !r.equipment.is_empty() {
        sections.push(DocSection {
            heading: "Equipment".into(),
            blocks: vec![Block::Bullets(
                r.equipment.iter().map(|e| capitalize(e)).collect(),
            )],
        });
    }
    for s in rest {
        sections.push(DocSection {
            heading: s.heading.clone(),
            blocks: s.blocks.clone(),
        });
    }

    Doc {
        title: capitalize(&r.title),
        meta,
        sections,
    }
}

/// "150 g greek yoghurt", "1 clove garlic", "½ cucumber",
/// "Salt, adjust to taste", "1 tbsp dill (optional)".
fn ingredient(i: &Ingredient) -> String {
    let mut s = match (&i.quantity, &i.unit) {
        (Some(Quantity::Number(q)), Some(u)) => {
            format!("{} {} {}", number(*q), unit(u, *q), i.name)
        }
        (Some(Quantity::Number(q)), None) => format!("{} {}", number(*q), i.name),
        (Some(Quantity::Text(t)), _) => format!("{} ({t})", capitalize(&i.name)),
        (None, _) => capitalize(&i.name),
    };
    if i.optional {
        s.push_str(" (optional)");
    }
    s
}

/// Pluralizes spelled-out units ("2 cloves", "8 leaves") but not abbreviations ("2 tbsp").
fn unit(u: &str, q: f64) -> String {
    const ABBREVIATIONS: &[&str] = &[
        "g", "kg", "mg", "ml", "cl", "dl", "l", "tsp", "tbsp", "oz", "lb",
    ];
    if q <= 1.0 || ABBREVIATIONS.contains(&u) || u.ends_with('s') {
        u.to_string()
    } else if let Some(stem) = u.strip_suffix('f') {
        format!("{stem}ves") // leaf -> leaves
    } else if u.ends_with("ch") || u.ends_with("sh") {
        format!("{u}es") // pinch -> pinches
    } else {
        format!("{u}s")
    }
}

/// 2.0 -> "2", 0.5 -> "½", 1.25 -> "1¼", 0.3 -> "0.3".
fn number(x: f64) -> String {
    let whole = x.trunc();
    let frac = match ((x - whole) * 100.0).round() as i64 {
        0 => "",
        25 => "¼",
        33 => "⅓",
        50 => "½",
        67 => "⅔",
        75 => "¾",
        _ => return format!("{x}"),
    };
    match (whole as i64, frac) {
        (0, f) if !f.is_empty() => f.to_string(),
        (w, f) => format!("{w}{f}"),
    }
}

fn dietary_labels(r: &Recipe) -> Vec<String> {
    let d = &r.dietary_restrictions;
    [
        (d.gluten_free, "Gluten-free"),
        (d.lactose_free, "Lactose-free"),
        (d.dairy_free, "Dairy-free"),
        (d.egg_free, "Egg-free"),
        (d.nut_free, "Nut-free"),
        (d.peanut_free, "Peanut-free"),
        (d.soy_free, "Soy-free"),
    ]
    .into_iter()
    .filter(|(on, _)| *on)
    .map(|(_, label)| label.to_string())
    .collect()
}

pub fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(first) => first.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}
