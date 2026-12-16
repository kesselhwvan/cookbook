//! Clickable links, added to the finished PDF with lopdf.

use super::PAGE_HEIGHT;
use super::pages::{State, Target};
use anyhow::Result;

/// Adds the recorded links: contents lines jump to their chapter or recipe,
/// running headers back to the contents pages. genpdf cannot write links,
/// so this edits the finished PDF.
pub(super) fn add(pdf: &[u8], state: &State) -> Result<Vec<u8>> {
    use lopdf::{Object, dictionary};
    let mut doc = lopdf::Document::load_mem(pdf)?;
    let pages = doc.get_pages(); // physical page number (from 1) -> object id
    let pt = |mm: f64| Object::Real(mm * 72.0 / 25.4);

    for link in &state.links {
        let target = match link.target {
            Target::Contents => state.contents_page,
            Target::ChapterContents(i) => state.chapter_pages[i].map(|p| p + 1),
            Target::Recipe(i, j) => state.recipe_pages[i][j],
        };
        let (Some(&target), Some(&page)) = (
            target.and_then(|t| pages.get(&(t as u32))),
            pages.get(&(link.page as u32)),
        ) else {
            continue;
        };
        let (x0, y0, x1, y1) = link.rect;
        // A GoTo action rather than a plain /Dest: more viewers (phone apps,
        // in-app previews) follow it. /F 4 marks the link as printable,
        // which some viewers require before they show it at all.
        let annot = doc.add_object(dictionary! {
            "Type" => "Annot",
            "Subtype" => "Link",
            "Rect" => vec![pt(x0), pt(PAGE_HEIGHT - y1), pt(x1), pt(PAGE_HEIGHT - y0)],
            "Border" => vec![0.into(), 0.into(), 0.into()],
            "F" => 4,
            "P" => page,
            "A" => dictionary! {
                "Type" => "Action",
                "S" => "GoTo",
                "D" => vec![target.into(), "Fit".into()],
            },
        });
        let page = doc.get_object_mut(page)?.as_dict_mut()?;
        match page.get_mut(b"Annots") {
            Ok(Object::Array(annots)) => annots.push(annot.into()),
            _ => page.set("Annots", vec![Object::from(annot)]),
        }
    }

    doc.version = "1.4".into();
    let mut out = Vec::new();
    doc.save_to(&mut out)?;
    Ok(out)
}
