//! Book layer: groups formatted recipes into chapters and holds the
//! front-page text. A chapter exists only if at least one recipe names it.

use crate::format::{self, Doc};
use crate::source::Recipe;

pub const TITLE: &str = "Cookbook";
pub const AUTHOR: &str = "Hugo van Kessel";

/// Chapter order. Chapters not listed here go before `basics` (which stays
/// last), in alphabetical order.
const ORDER: &[&str] = &[
    "breakfast",
    "lunch",
    "dinner",
    "desserts",
    "salads",
    "soups",
    "drinks",
    "baking",
    "sauces-dressings-dips",
];
const LAST: &str = "basics";

/// Light colours for the chapter bars.
pub const PALETTE: &[(u8, u8, u8)] = &[
    (250, 226, 150), // yellow
    (246, 200, 152), // orange
    (240, 178, 172), // red
    (240, 192, 212), // pink
    (212, 192, 232), // lavender
    (190, 200, 226), // slate
    (172, 206, 236), // blue
    (166, 216, 210), // teal
    (192, 225, 182), // green
    (208, 178, 144), // brown
];

/// Front page colours: an orange bar over the Dutch flag (red, white, blue),
/// in the lower part of the front page.
pub const FRONT_ORANGE: (u8, u8, u8) = (255, 124, 0);
pub const FLAG: [(u8, u8, u8); 3] = [(174, 28, 40), (255, 255, 255), (33, 70, 139)];

/// Chapters with a colour of their own (index into `PALETTE`). Any other
/// chapter gets the next palette colour that no chapter uses yet.
const CHAPTER_COLORS: &[(&str, usize)] = &[
    ("breakfast", 0),
    ("lunch", 8),
    ("dinner", 2),
    ("sauces-dressings-dips", 6),
    ("baking", 9),
    ("desserts", 4),
    ("soups", 1),
    ("drinks", 7),
    ("salads", 3),
    ("basics", 5),
];

/// Chapter titles that cannot be made from the slug. Others are the slug
/// with a capital first letter and spaces for dashes.
const CHAPTER_TITLES: &[(&str, &str)] = &[("sauces-dressings-dips", "Sauces, Dressings and Dips")];

pub struct Chapter {
    pub number: usize,
    pub title: String,
    pub color: (u8, u8, u8),
    /// Recipes in book order: ungrouped first, then each group.
    pub docs: Vec<Doc>,
    /// Consecutive runs of `docs`. The first may have no heading.
    pub groups: Vec<Group>,
}

pub struct Group {
    /// Category heading, e.g. "Pasta"; `None` for ungrouped recipes.
    pub heading: Option<String>,
    pub docs: std::ops::Range<usize>,
}

pub struct Book {
    pub chapters: Vec<Chapter>,
    /// "December 2026  ·  Version 0.1.0"
    pub edition: String,
}

pub fn build(recipes: &[Recipe]) -> Book {
    let mut slugs: Vec<&str> = recipes.iter().map(|r| r.chapter.as_str()).collect();
    slugs.sort_by_key(|s| {
        let rank = match ORDER.iter().position(|o| o == s) {
            Some(i) => i,
            None if *s == LAST => ORDER.len() + 1,
            None => ORDER.len(),
        };
        (rank, *s)
    });
    slugs.dedup();

    // Fixed colours first, then free palette colours for new chapters.
    let fixed = |slug: &str| CHAPTER_COLORS.iter().find(|(s, _)| *s == slug).map(|(_, c)| *c);
    let mut free = (0..PALETTE.len())
        .filter(|i| !CHAPTER_COLORS.iter().any(|(_, c)| c == i))
        .chain((0..PALETTE.len()).cycle());

    let chapters = slugs
        .iter()
        .enumerate()
        .map(|(i, slug)| {
            let (docs, groups) = group(recipes.iter().filter(|r| r.chapter == *slug));
            Chapter {
                number: i + 1,
                title: CHAPTER_TITLES
                    .iter()
                    .find(|(s, _)| s == slug)
                    .map(|(_, t)| t.to_string())
                    .unwrap_or_else(|| format::capitalize(&slug.replace(['-', '_'], " "))),
                color: PALETTE[fixed(slug).unwrap_or_else(|| free.next().unwrap())],
                docs,
                groups,
            }
        })
        .collect();

    Book {
        chapters,
        edition: format!("{}  ·  Version {}", month_year(), env!("CARGO_PKG_VERSION")),
    }
}

/// Orders a chapter's recipes into groups: recipes without a category of
/// their own first, then one group per category in alphabetical order.
/// Within a group, recipes are in alphabetical order of title.
fn group<'a>(recipes: impl Iterator<Item = &'a Recipe>) -> (Vec<Doc>, Vec<Group>) {
    let mut recipes: Vec<(Option<&str>, &Recipe)> = recipes
        .map(|r| (r.category.as_deref().filter(|c| *c != r.chapter), r))
        .collect();
    // None sorts before Some, so ungrouped recipes come first.
    recipes.sort_by_cached_key(|(category, r)| (*category, sort_key(&r.title)));

    let mut groups: Vec<Group> = Vec::new();
    for (i, (category, _)) in recipes.iter().enumerate() {
        let heading = category.map(format::capitalize);
        match groups.last_mut() {
            Some(g) if g.heading == heading => g.docs.end = i + 1,
            _ => groups.push(Group { heading, docs: i..i + 1 }),
        }
    }
    let docs = recipes.into_iter().map(|(_, r)| format::to_doc(r)).collect();
    (docs, groups)
}

/// Title for alphabetical sorting: lower case, with accents dropped so that
/// an accented title still sorts as if written without accents.
fn sort_key(title: &str) -> String {
    title
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a',
            'ç' => 'c',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ñ' => 'n',
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ý' | 'ÿ' => 'y',
            c => c,
        })
        .collect()
}

/// Current month and year (UTC), e.g. "December 2026".
fn month_year() -> String {
    const MONTHS: [&str; 12] = [
        "January", "February", "March", "April", "May", "June", "July", "August",
        "September", "October", "November", "December",
    ];
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    // Days since 1970-01-01 to civil date (Howard Hinnant's algorithm).
    let z = (secs / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{} {year}", MONTHS[(month - 1) as usize])
}
