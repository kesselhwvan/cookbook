//! Clickable links, added to the finished PDF with lopdf.

use super::PAGE_HEIGHT;
use super::pages::{State, Target};
use anyhow::Result;

/// Adds the recorded links: contents lines jump to their chapter or recipe,
/// running headers back to the contents pages. genpdf cannot write links,
/// so this edits the finished PDF.
pub(super) fn add(doc: &mut lopdf::Document, state: &State) -> Result<()> {
    use lopdf::{Object, dictionary};
    let pages = doc.get_pages(); // physical page number (from 1) -> object id
    let pt = |mm: f64| Object::Real(mm * 72.0 / 25.4);

    for link in &state.links {
        // A page, and for a group heading also how far down the page it is.
        let (target, top) = match link.target {
            Target::Contents => (state.contents_page, None),
            Target::ChapterContents(i) => (state.chapter_pages[i].map(|p| p + 1), None),
            Target::Recipe(i, j) => (state.recipe_pages[i][j], None),
            Target::Group(i, g) => match state.group_marks[i][g] {
                Some((page, y)) => (Some(page), Some(y)),
                None => (None, None),
            },
        };
        let (Some(&target), Some(&page)) = (
            target.and_then(|t| pages.get(&(t as u32))),
            pages.get(&(link.page as u32)),
        ) else {
            continue;
        };
        let (x0, y0, x1, y1) = link.rect;
        // The whole page, or the full width from just above the heading.
        let destination: Vec<Object> = match top {
            None => vec![target.into(), "Fit".into()],
            Some(y) => vec![target.into(), "FitH".into(), pt(PAGE_HEIGHT - y + 4.0)],
        };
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
                "D" => destination,
            },
        });
        let page = doc.get_object_mut(page)?.as_dict_mut()?;
        match page.get_mut(b"Annots") {
            Ok(Object::Array(annots)) => annots.push(annot.into()),
            _ => page.set("Annots", vec![Object::from(annot)]),
        }
    }

    Ok(())
}
