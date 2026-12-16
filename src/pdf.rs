//! Output layer: lays out the book as a PDF.
//!
//! Page order: front page, contents, then per chapter an opening page with a
//! coloured bar, a contents page listing the chapter's recipes, and the
//! recipes, one recipe per page. genpdf handles line wrapping and page breaks;
//! a custom page decorator draws everything that is not flowing text (front
//! page, bars, running headers, page numbers).
//! Coloured areas are a one-pixel image stretched to size: genpdf cannot fill
//! shapes, and an image gives one solid colour without stripes.
//!
//! Marker elements tell the decorator what kind the next page is. The PDF is
//! rendered twice: the first pass records on which page each chapter and
//! recipe starts, the second writes those page numbers into the contents.

use crate::book::{self, Book, Chapter};
use crate::format::Doc;
use crate::source::Block;
use anyhow::{Result, anyhow};
use genpdf::{Element, Mm, Position, RenderResult, Rotation, Scale, Size, elements, fonts, render, style};
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

const PAGE_WIDTH: f64 = 210.0;
const PAGE_HEIGHT: f64 = 297.0;
const MARGIN: f64 = 20.0;
/// Top and bottom margin of pages with a running header.
const HEADER_MARGIN: f64 = 14.0;
/// Share of the page width covered by the bar on chapter opening pages.
const BAR_SHARE: f64 = 0.15;
const GREY: style::Color = style::Color::Rgb(110, 110, 110);

/// Fills a rectangle (in mm, from the top left of `area`) with one colour.
fn fill(area: &render::Area<'_>, x: f64, y: f64, w: f64, h: f64, (r, g, b): (u8, u8, u8)) {
    let pixel = image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(1, 1, image::Rgb([r, g, b])));
    // At 25.4 dpi one pixel is 1 mm; the scale stretches it to w x h mm.
    // Images are placed by their lower left corner.
    area.add_image(&pixel, Position::new(x, y + h), Scale::new(w, h), Rotation::from_degrees(0.0), Some(25.4));
}

// Fonts are compiled into the binary, so it runs from any folder.
fn font_family() -> Result<fonts::FontFamily<fonts::FontData>> {
    let load = |bytes: &[u8]| fonts::FontData::new(bytes.to_vec(), None).map_err(|e| anyhow!("{e}"));
    Ok(fonts::FontFamily {
        regular: load(include_bytes!("../fonts/Inter-Regular.ttf"))?,
        bold: load(include_bytes!("../fonts/Inter-Bold.ttf"))?,
        italic: load(include_bytes!("../fonts/Inter-Italic.ttf"))?,
        bold_italic: load(include_bytes!("../fonts/Inter-BoldItalic.ttf"))?,
    })
}

#[derive(Clone, Copy)]
enum PageKind {
    Front,
    Contents,
    /// Opening page of the chapter at this index.
    Opening(usize),
    /// Recipe page in the chapter at this index.
    Recipe(usize),
}

struct State {
    /// Kind of the next page the decorator prepares.
    kind: PageKind,
    /// Physical number of the current page, from 1.
    page: usize,
    /// Physical page of each chapter's opening page.
    chapter_pages: Vec<Option<usize>>,
    /// Physical first page of each recipe, per chapter.
    recipe_pages: Vec<Vec<Option<usize>>>,
    /// Physical page of the main contents.
    contents_page: Option<usize>,
    /// Distance from the top of the page to the bottom of the current
    /// page's content area, in mm. Elements get an area that reaches down
    /// to here, which gives their position on the page.
    bottom: f64,
    /// Clickable contents lines, added to the PDF after rendering.
    links: Vec<Link>,
}

/// A clickable rectangle on a contents page.
struct Link {
    /// Physical page the rectangle is on.
    page: usize,
    /// Left, top, right, bottom in mm from the top left of the page.
    rect: (f64, f64, f64, f64),
    target: Target,
}

#[derive(Clone, Copy)]
enum Target {
    /// The main contents page.
    Contents,
    /// A chapter's contents page, right after its opening page.
    ChapterContents(usize),
    /// Chapter index, recipe index.
    Recipe(usize, usize),
}

/// Printed page numbers found in the first pass, for the contents pages.
struct Pages {
    chapters: Vec<Option<usize>>,
    recipes: Vec<Vec<Option<usize>>>,
}

impl State {
    /// Printed number of a physical page; numbering starts at the first chapter.
    fn number(&self, page: usize) -> Option<usize> {
        let first = self.chapter_pages.first().copied().flatten()?;
        (page >= first).then(|| page - first + 1)
    }
}

type Shared = Rc<RefCell<State>>;

/// Zero-size element that records the current page as the first page of
/// recipe `.2` in chapter `.1`.
struct MarkRecipe(Shared, usize, usize);

impl Element for MarkRecipe {
    fn render(
        &mut self,
        _: &genpdf::Context,
        _: render::Area<'_>,
        _: style::Style,
    ) -> Result<RenderResult, genpdf::error::Error> {
        let mut s = self.0.borrow_mut();
        let page = s.page;
        s.recipe_pages[self.1][self.2].get_or_insert(page);
        Ok(RenderResult::default())
    }
}

/// Zero-size element that sets the kind of the next page.
struct NextPage(Shared, PageKind);

impl Element for NextPage {
    fn render(
        &mut self,
        _: &genpdf::Context,
        _: render::Area<'_>,
        _: style::Style,
    ) -> Result<RenderResult, genpdf::error::Error> {
        self.0.borrow_mut().kind = self.1;
        Ok(RenderResult::default())
    }
}

struct Chrome {
    state: Shared,
    chapters: Vec<(usize, String, (u8, u8, u8))>,
    edition: String,
}

impl Chrome {
    fn centered(&self, ctx: &genpdf::Context, area: &render::Area<'_>, y: f64, style: style::Style, text: &str) {
        let x = (area.size().width - style.str_width(&ctx.font_cache, text)) / 2.0;
        let _ = area.print_str(&ctx.font_cache, Position::new(x, y), style, text);
    }

    fn right(&self, ctx: &genpdf::Context, area: &render::Area<'_>, y: f64, style: style::Style, text: &str) {
        let x = area.size().width - style.str_width(&ctx.font_cache, text);
        let _ = area.print_str(&ctx.font_cache, Position::new(x, y), style, text);
    }
}

impl genpdf::PageDecorator for Chrome {
    fn decorate_page<'a>(
        &mut self,
        ctx: &genpdf::Context,
        mut area: render::Area<'a>,
        base: style::Style,
    ) -> Result<render::Area<'a>, genpdf::error::Error> {
        let mut state = self.state.borrow_mut();
        state.page += 1;
        let page = state.page;
        state.bottom = PAGE_HEIGHT - MARGIN;

        match state.kind {
            PageKind::Front => {
                let title = base.bold().with_font_size(40);
                let author = base.with_font_size(18);
                let edition = base.with_font_size(11).with_color(GREY);
                self.centered(ctx, &area, 105.0, title, book::TITLE);
                self.centered(ctx, &area, 128.0, author, book::AUTHOR);
                self.centered(ctx, &area, 160.0, edition, &self.edition);
                area.add_margins(MARGIN);
            }
            PageKind::Contents => {
                state.contents_page.get_or_insert(page);
                area.add_margins(MARGIN);
            }
            PageKind::Opening(i) => {
                state.chapter_pages[i].get_or_insert(page);
                let (number, title, rgb) = &self.chapters[i];
                let width = PAGE_WIDTH * BAR_SHARE;
                fill(&area, 0.0, 0.0, width, PAGE_HEIGHT, *rgb);
                let left = width + 15.0;
                let _ = area.print_str(
                    &ctx.font_cache,
                    Position::new(left, 110),
                    base.with_font_size(14).with_color(GREY),
                    format!("Chapter {number}"),
                );
                let _ = area.print_str(
                    &ctx.font_cache,
                    Position::new(left, 118),
                    base.bold().with_font_size(36),
                    title,
                );
                area.add_margins(MARGIN);
            }
            PageKind::Recipe(i) => {
                let (number, title, _) = &self.chapters[i];
                area.add_margins(genpdf::Margins::trbl(HEADER_MARGIN, MARGIN, HEADER_MARGIN, MARGIN));
                let small = base.with_font_size(9).with_color(GREY);
                let line = small.line_height(&ctx.font_cache);

                // Running header: "Chapter 4" left, "Dips" right, rule below.
                // The left side links to the main contents, the right side to
                // the chapter's contents.
                let label = format!("Chapter {number}");
                let _ = area.print_str(&ctx.font_cache, Position::new(0, 0), small, &label);
                self.right(ctx, &area, 0.0, small, title);
                let h = f64::from(line);
                let left_w = f64::from(small.str_width(&ctx.font_cache, &label));
                let right_w = f64::from(small.str_width(&ctx.font_cache, title));
                state.links.push(Link {
                    page,
                    rect: (MARGIN - 1.0, HEADER_MARGIN - 1.0, MARGIN + left_w + 1.0, HEADER_MARGIN + 1.0 + h),
                    target: Target::Contents,
                });
                state.links.push(Link {
                    page,
                    rect: (
                        PAGE_WIDTH - MARGIN - right_w - 1.0,
                        HEADER_MARGIN - 1.0,
                        PAGE_WIDTH - MARGIN + 1.0,
                        HEADER_MARGIN + 1.0 + h,
                    ),
                    target: Target::ChapterContents(i),
                });
                let rule_y = line + Mm::from(1.5);
                area.draw_line(
                    vec![Position::new(0, rule_y), Position::new(area.size().width, rule_y)],
                    style::Style::new().with_color(style::Color::Rgb(170, 170, 170)),
                );

                // Page number at the bottom right.
                if let Some(n) = state.number(page) {
                    let y: f64 = (area.size().height - line).into();
                    self.right(ctx, &area, y, small, &n.to_string());
                }

                let top = rule_y + Mm::from(6.0);
                let height = area.size().height - top - line - Mm::from(4.0);
                area.add_offset(Position { x: Mm::from(0.0), y: top });
                area.set_height(height);
                state.bottom = PAGE_HEIGHT - HEADER_MARGIN - f64::from(line + Mm::from(4.0));
            }
        }
        Ok(area)
    }
}

/// Builds the document. `pages` holds the printed page numbers of chapters
/// and recipes, known only after the first pass.
fn document(b: &Book, pages: &Pages) -> Result<(genpdf::Document, Shared)> {
    let state = Rc::new(RefCell::new(State {
        kind: PageKind::Front,
        page: 0,
        chapter_pages: vec![None; b.chapters.len()],
        recipe_pages: b.chapters.iter().map(|c| vec![None; c.docs.len()]).collect(),
        contents_page: None,
        bottom: PAGE_HEIGHT - MARGIN,
        links: Vec::new(),
    }));

    let mut pdf = genpdf::Document::new(font_family()?);
    pdf.set_title(book::TITLE);
    pdf.set_paper_size(genpdf::PaperSize::A4);
    pdf.set_font_size(11);
    pdf.set_line_spacing(1.1);
    pdf.set_page_decorator(Chrome {
        state: state.clone(),
        chapters: b
            .chapters
            .iter()
            .map(|c| (c.number, c.title.clone(), c.color))
            .collect(),
        edition: b.edition.clone(),
    });

    // Front page is drawn by the decorator; move on to the contents.
    pdf.push(NextPage(state.clone(), PageKind::Contents));
    pdf.push(elements::PageBreak::new());
    contents(&mut pdf, b, &pages.chapters, &state)?;

    for (i, chapter) in b.chapters.iter().enumerate() {
        pdf.push(NextPage(state.clone(), PageKind::Opening(i)));
        pdf.push(elements::PageBreak::new());
        pdf.push(NextPage(state.clone(), PageKind::Recipe(i)));
        pdf.push(elements::PageBreak::new());
        chapter_contents(&mut pdf, i, chapter, &pages.recipes[i], &state)?;
        for (j, doc) in chapter.docs.iter().enumerate() {
            pdf.push(elements::PageBreak::new());
            pdf.push(MarkRecipe(state.clone(), i, j));
            recipe(&mut pdf, doc);
        }
    }
    Ok((pdf, state))
}

fn contents(pdf: &mut genpdf::Document, b: &Book, pages: &[Option<usize>], state: &Shared) -> Result<()> {
    pdf.push(elements::Paragraph::new("Contents").styled(style::Style::new().bold().with_font_size(24)));
    pdf.push(elements::Break::new(1.5));
    for (i, (chapter, page)) in b.chapters.iter().zip(pages).enumerate() {
        pdf.push(ContentsLine {
            label: format!("Chapter {}:", chapter.number),
            title: chapter.title.clone(),
            page: page.map(|p| p.to_string()).unwrap_or_default(),
            font_size: 14,
            spacing: 1.8,
            // Straight to the chapter's recipe list, past the opening page.
            link: (state.clone(), Target::ChapterContents(i)),
        });
    }
    Ok(())
}

/// Contents of one chapter: its recipes in two columns, ungrouped recipes
/// first, then a bold heading per category. The left column fills to the
/// bottom of the page first, then the right; a long list continues on the
/// next page.
fn chapter_contents(
    pdf: &mut genpdf::Document,
    i: usize,
    chapter: &Chapter,
    pages: &[Option<usize>],
    state: &Shared,
) -> Result<()> {
    pdf.push(elements::Paragraph::new("Recipes").styled(style::Style::new().bold().with_font_size(18)));
    pdf.push(elements::Break::new(1.0));
    let mut entries = Vec::new();
    for group in &chapter.groups {
        if let Some(heading) = &group.heading {
            entries.push(Entry::Heading(heading.clone()));
        }
        for j in group.docs.clone() {
            entries.push(Entry::Line(ContentsLine {
                label: String::new(),
                title: chapter.docs[j].title.clone(),
                page: pages[j].map(|p| p.to_string()).unwrap_or_default(),
                font_size: COLUMN_FONT_SIZE,
                spacing: 1.35,
                link: (state.clone(), Target::Recipe(i, j)),
            }));
        }
    }
    pdf.push(Columns { entries, next: 0 });
    Ok(())
}

const COLUMN_FONT_SIZE: u8 = 10;
/// Space above a category heading, as a share of a row.
const HEADING_SPACE: f64 = 0.4;

enum Entry {
    /// Category heading; not a link.
    Heading(String),
    Line(ContentsLine),
}

/// Contents entries in two columns, filled column by column and page by page.
struct Columns {
    entries: Vec<Entry>,
    /// First entry not yet drawn.
    next: usize,
}

impl Element for Columns {
    fn render(
        &mut self,
        ctx: &genpdf::Context,
        area: render::Area<'_>,
        base: style::Style,
    ) -> Result<RenderResult, genpdf::error::Error> {
        let row = base.with_font_size(COLUMN_FONT_SIZE).line_height(&ctx.font_cache) * 1.35;
        // Positions are counted in rows; a column holds `rows` of them.
        let rows = f64::from(area.size().height) / f64::from(row);
        if rows < 2.0 {
            return Ok(RenderResult { size: Size::new(0, 0), has_more: true });
        }
        let gap = Mm::from(12.0);
        let width = (area.size().width - gap) / 2.0;
        let cell = |col: usize, y: f64| {
            let left = (width + gap) * col as f64;
            let mut cell = area.clone();
            cell.add_offset(Position { x: left, y: row * y });
            cell.set_width(width);
            (cell, MARGIN + f64::from(left))
        };

        let (mut col, mut y, mut used) = (0, 0.0, 0.0_f64);
        while let Some(entry) = self.entries.get(self.next) {
            match entry {
                Entry::Heading(text) => {
                    // A little space above, unless at the top of a column, and
                    // never a heading alone at the bottom of a column.
                    let above = if y > 0.0 { HEADING_SPACE } else { 0.0 };
                    if y + above + 2.0 > rows {
                        (col, y) = (col + 1, 0.0);
                    } else {
                        y += above;
                    }
                    if col == 2 {
                        break;
                    }
                    let (cell, _) = cell(col, y);
                    let style = base.with_font_size(COLUMN_FONT_SIZE).bold();
                    cell.print_str(&ctx.font_cache, Position::default(), style, text)?;
                }
                Entry::Line(line) => {
                    if y + 1.0 > rows {
                        (col, y) = (col + 1, 0.0);
                    }
                    if col == 2 {
                        break;
                    }
                    let (cell, x) = cell(col, y);
                    line.draw(ctx, cell, base, x)?;
                }
            }
            y += 1.0;
            used = used.max(y);
            self.next += 1;
        }
        Ok(RenderResult {
            size: Size::new(area.size().width, row * used),
            has_more: self.next < self.entries.len(),
        })
    }
}

/// "Chapter 1:  Breakfast . . . . . . . . 1", dots aligned across lines.
/// Without a label the title starts at the left edge. The whole line is a
/// link to its target.
struct ContentsLine {
    label: String,
    title: String,
    page: String,
    font_size: u8,
    /// Row height as a multiple of the line height.
    spacing: f64,
    link: (Shared, Target),
}

impl ContentsLine {
    fn row_height(&self, ctx: &genpdf::Context, base: style::Style) -> Mm {
        base.with_font_size(self.font_size).line_height(&ctx.font_cache) * self.spacing
    }

    /// Draws the line at the top of `area`, which starts `x` mm from the
    /// left edge of the page, and records its link.
    fn draw(
        &self,
        ctx: &genpdf::Context,
        area: render::Area<'_>,
        base: style::Style,
        x: f64,
    ) -> Result<(), genpdf::error::Error> {
        let fonts = &ctx.font_cache;
        let text = base.with_font_size(self.font_size);
        let grey = text.with_color(GREY);
        let width = area.size().width;

        let title_x = if self.label.is_empty() {
            Mm::from(0.0)
        } else {
            area.print_str(fonts, Position::new(0, 0), grey, &self.label)?;
            grey.str_width(fonts, &self.label) + Mm::from(2.5)
        };
        let page_x = width - text.str_width(fonts, &self.page);
        area.print_str(fonts, Position::new(page_x, Mm::from(0.0)), text, &self.page)?;

        // Shorten a title that would run into the page number.
        let step = Mm::from(f64::from(self.font_size) * 0.18);
        let room = width - title_x - text.str_width(fonts, "000") - step * 2.0;
        let title = fit(fonts, text, &self.title, room);
        area.print_str(fonts, Position::new(title_x, Mm::from(0.0)), text, &title)?;

        // Dots on a fixed grid from the right edge, so they line up.
        let start = title_x + text.str_width(fonts, &title) + step;
        // Stop short of the widest page number expected (three digits).
        let mut dot = width - text.str_width(fonts, "000") - step;
        while dot > start {
            area.print_str(fonts, Position::new(dot, Mm::from(0.0)), grey, ".")?;
            dot -= step;
        }

        // Remember where this line sits on the page, for the link.
        let mut state = self.link.0.borrow_mut();
        let top = state.bottom - f64::from(area.size().height);
        let rect = (x, top - 1.0, x + f64::from(width), top + f64::from(text.line_height(fonts)) + 1.0);
        let page = state.page;
        state.links.push(Link { page, rect, target: self.link.1 });
        Ok(())
    }
}

/// `s`, or as much of it as fits in `room` followed by an ellipsis.
fn fit(fonts: &fonts::FontCache, style: style::Style, s: &str, room: Mm) -> String {
    if style.str_width(fonts, s) <= room {
        return s.to_string();
    }
    let mut cut = s.to_string();
    while !cut.is_empty() && style.str_width(fonts, &format!("{cut}…")) > room {
        cut.pop();
    }
    format!("{}…", cut.trim_end())
}

impl Element for ContentsLine {
    fn render(
        &mut self,
        ctx: &genpdf::Context,
        area: render::Area<'_>,
        base: style::Style,
    ) -> Result<RenderResult, genpdf::error::Error> {
        let height = self.row_height(ctx, base);
        if area.size().height < height {
            return Ok(RenderResult { size: Size::new(0, 0), has_more: true });
        }
        let width = area.size().width;
        self.draw(ctx, area, base, MARGIN)?;
        Ok(RenderResult { size: Size::new(width, height), has_more: false })
    }
}

fn recipe(pdf: &mut genpdf::Document, doc: &Doc) {
    pdf.push(elements::Paragraph::new(&doc.title).styled(style::Style::new().bold().with_font_size(24)));
    for line in &doc.meta {
        pdf.push(elements::Paragraph::new(line).styled(style::Style::new().with_color(GREY)));
    }

    for section in &doc.sections {
        pdf.push(elements::Break::new(0.8));
        if !section.heading.is_empty() {
            pdf.push(
                elements::Paragraph::new(&section.heading)
                    .styled(style::Style::new().bold().with_font_size(14))
                    .padded(genpdf::Margins::trbl(0, 0, 1, 0)),
            );
        }
        for block in &section.blocks {
            match block {
                Block::Paragraph(text) => pdf.push(elements::Paragraph::new(text)),
                Block::Numbered(items) => {
                    let mut list = elements::OrderedList::new();
                    for item in items {
                        list.push(elements::Paragraph::new(item));
                    }
                    pdf.push(list);
                }
                Block::Bullets(items) => {
                    let mut list = elements::UnorderedList::new();
                    for item in items {
                        list.push(elements::Paragraph::new(item));
                    }
                    pdf.push(list);
                }
            }
        }
    }
}

pub fn render(b: &Book, output: &Path) -> Result<()> {
    // Pass 1: find the page on which each chapter and recipe starts.
    let empty = Pages {
        chapters: vec![None; b.chapters.len()],
        recipes: b.chapters.iter().map(|c| vec![None; c.docs.len()]).collect(),
    };
    let (pdf, state) = document(b, &empty)?;
    pdf.render(std::io::sink()).map_err(|e| anyhow!("rendering PDF: {e}"))?;
    let pages = {
        let s = state.borrow();
        let number = |p: &Option<usize>| p.and_then(|p| s.number(p));
        Pages {
            chapters: s.chapter_pages.iter().map(number).collect(),
            recipes: s.recipe_pages.iter().map(|c| c.iter().map(number).collect()).collect(),
        }
    };

    // Pass 2: the same layout, with page numbers in the contents pages.
    let (pdf, state) = document(b, &pages)?;
    let mut bytes = Vec::new();
    pdf.render(&mut bytes).map_err(|e| anyhow!("rendering PDF: {e}"))?;
    let bytes = add_links(&bytes, &state.borrow())?;
    std::fs::write(output, bytes)?;
    Ok(())
}

/// Adds the recorded links: contents lines jump to their chapter or recipe,
/// running headers back to the contents pages. genpdf cannot write links,
/// so this edits the finished PDF.
fn add_links(pdf: &[u8], state: &State) -> Result<Vec<u8>> {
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
