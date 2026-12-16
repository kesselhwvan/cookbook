//! Book layer: groups formatted recipes into chapters and holds the
//! front-page text. A chapter exists only if at least one recipe names it.

use crate::format::{self, Doc};
use crate::source::Recipe;

pub const TITLE: &str = "Cookbook";
pub const AUTHOR: &str = "Hugo van Kessel";

/// These chapters always come first, in this order. All other chapters
/// follow in alphabetical order.
const FIRST: &[&str] = &["breakfast", "lunch", "dinner"];

/// Light colours for the chapter bars and the front page, in the order
/// they appear as stripes on the front page.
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

/// Chapters with a colour of their own (index into `PALETTE`). Any other
/// chapter gets the next palette colour that no chapter uses yet.
const CHAPTER_COLORS: &[(&str, usize)] = &[
    ("breakfast", 0),
    ("lunch", 8),
    ("dinner", 2),
    ("dips", 6),
    ("baking", 9),
    ("desserts", 4),
    ("soups", 1),
    ("drinks", 7),
];

pub struct Chapter {
    pub number: usize,
    pub title: String,
    pub color: (u8, u8, u8),
    pub docs: Vec<Doc>,
}

pub struct Book {
    pub chapters: Vec<Chapter>,
    /// "December 2026  ·  Version 0.1.0"
    pub edition: String,
}

pub fn build(recipes: &[Recipe]) -> Book {
    let mut slugs: Vec<&str> = recipes.iter().map(|r| r.chapter.as_str()).collect();
    slugs.sort_by_key(|s| (FIRST.iter().position(|f| f == s).unwrap_or(FIRST.len()), *s));
    slugs.dedup();

    // Fixed colours first, then free palette colours for new chapters.
    let fixed = |slug: &str| CHAPTER_COLORS.iter().find(|(s, _)| *s == slug).map(|(_, c)| *c);
    let mut free = (0..PALETTE.len())
        .filter(|i| !CHAPTER_COLORS.iter().any(|(_, c)| c == i))
        .chain((0..PALETTE.len()).cycle());

    let chapters = slugs
        .iter()
        .enumerate()
        .map(|(i, slug)| Chapter {
            number: i + 1,
            title: format::capitalize(&slug.replace(['-', '_'], " ")),
            color: PALETTE[fixed(slug).unwrap_or_else(|| free.next().unwrap())],
            docs: recipes
                .iter()
                .filter(|r| r.chapter == *slug)
                .map(format::to_doc)
                .collect(),
        })
        .collect();

    Book {
        chapters,
        edition: format!("{}  ·  Version {}", month_year(), env!("CARGO_PKG_VERSION")),
    }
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
