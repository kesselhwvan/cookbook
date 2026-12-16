//! Output layer: lays out the book as a PDF.
//!
//! Page order: front page, contents, then per chapter an opening page with a
//! coloured bar followed by its recipes, one recipe per page. genpdf handles
//! line wrapping and page breaks; a custom page decorator draws everything
//! that is not flowing text (front page, bars, running headers, page numbers).
//!
//! Marker elements tell the decorator what kind the next page is. The PDF is
//! rendered twice: the first pass records on which page each chapter starts,
//! the second writes those page numbers into the contents.

use crate::book::{self, Book, Chapter};
use crate::format::Doc;
use crate::source::Block;
use anyhow::{Result, anyhow};
use genpdf::{Alignment, Element, Mm, Position, RenderResult, elements, fonts, render, style};
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

const PAGE_WIDTH: f64 = 210.0;
const PAGE_HEIGHT: f64 = 297.0;
const MARGIN: f64 = 20.0;
/// Share of the page width covered by the bar on chapter opening pages.
const BAR_SHARE: f64 = 0.15;
const GREY: style::Color = style::Color::Rgb(110, 110, 110);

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
}

impl State {
    /// Printed number of a physical page; numbering starts at the first chapter.
    fn number(&self, page: usize) -> Option<usize> {
        let first = self.chapter_pages.first().copied().flatten()?;
        (page >= first).then(|| page - first + 1)
    }
}

type Shared = Rc<RefCell<State>>;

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
            PageKind::Contents => area.add_margins(MARGIN),
            PageKind::Opening(i) => {
                state.chapter_pages[i].get_or_insert(page);
                let (number, title, rgb) = &self.chapters[i];
                // genpdf draws only 1 pt lines, so fill the bar with dense strokes.
                let bar = style::Style::new().with_color(style::Color::Rgb(rgb.0, rgb.1, rgb.2));
                let width = PAGE_WIDTH * BAR_SHARE;
                let mut x = 0.0;
                while x <= width {
                    area.draw_line(vec![Position::new(x, 0), Position::new(x, PAGE_HEIGHT)], bar);
                    x += 0.25;
                }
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
                area.add_margins(genpdf::Margins::trbl(14, MARGIN, 14, MARGIN));
                let small = base.with_font_size(9).with_color(GREY);
                let line = small.line_height(&ctx.font_cache);

                // Running header: "Chapter 4" left, "Dips" right, rule below.
                let _ = area.print_str(&ctx.font_cache, Position::new(0, 0), small, format!("Chapter {number}"));
                self.right(ctx, &area, 0.0, small, title);
                let rule_y = line + Mm::from(1.5);
                area.draw_line(
                    vec![Position::new(0, rule_y), Position::new(area.size().width, rule_y)],
                    style::Style::new().with_color(style::Color::Rgb(170, 170, 170)),
                );

                // Page number centred at the bottom.
                if let Some(n) = state.number(page) {
                    let y: f64 = (area.size().height - line).into();
                    self.centered(ctx, &area, y, small, &n.to_string());
                }

                let top = rule_y + Mm::from(6.0);
                let height = area.size().height - top - line - Mm::from(4.0);
                area.add_offset(Position { x: Mm::from(0.0), y: top });
                area.set_height(height);
            }
        }
        Ok(area)
    }
}

/// Builds the document. `pages` holds the printed page number of each
/// chapter, known only after the first pass.
fn document(b: &Book, pages: &[Option<usize>]) -> Result<(genpdf::Document, Shared)> {
    let state = Rc::new(RefCell::new(State {
        kind: PageKind::Front,
        page: 0,
        chapter_pages: vec![None; b.chapters.len()],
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
    contents(&mut pdf, b, pages)?;

    for (i, chapter) in b.chapters.iter().enumerate() {
        pdf.push(NextPage(state.clone(), PageKind::Opening(i)));
        pdf.push(elements::PageBreak::new());
        pdf.push(NextPage(state.clone(), PageKind::Recipe(i)));
        recipes(&mut pdf, chapter);
    }
    Ok((pdf, state))
}

fn contents(pdf: &mut genpdf::Document, b: &Book, pages: &[Option<usize>]) -> Result<()> {
    pdf.push(elements::Paragraph::new("Contents").styled(style::Style::new().bold().with_font_size(24)));
    pdf.push(elements::Break::new(1.5));
    let mut table = elements::TableLayout::new(vec![1, 10, 2]);
    for (chapter, page) in b.chapters.iter().zip(pages) {
        let page = page.map(|p| p.to_string()).unwrap_or_default();
        table
            .row()
            .element(elements::Paragraph::new(chapter.number.to_string()).styled(style::Style::new().with_color(GREY)))
            .element(elements::Paragraph::new(&chapter.title))
            .element(elements::Paragraph::new(page).aligned(Alignment::Right))
            .push()
            .map_err(|e| anyhow!("{e}"))?;
        table
            .row()
            .element(elements::Break::new(0.6))
            .element(elements::Break::new(0.6))
            .element(elements::Break::new(0.6))
            .push()
            .map_err(|e| anyhow!("{e}"))?;
    }
    pdf.push(table.styled(style::Style::new().with_font_size(14)));
    Ok(())
}

fn recipes(pdf: &mut genpdf::Document, chapter: &Chapter) {
    for doc in &chapter.docs {
        pdf.push(elements::PageBreak::new());
        recipe(pdf, doc);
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
    // Pass 1: find the page on which each chapter starts.
    let (pdf, state) = document(b, &vec![None; b.chapters.len()])?;
    pdf.render(std::io::sink()).map_err(|e| anyhow!("rendering PDF: {e}"))?;
    let pages: Vec<Option<usize>> = {
        let s = state.borrow();
        s.chapter_pages.iter().map(|p| p.and_then(|p| s.number(p))).collect()
    };

    // Pass 2: the same layout, with page numbers in the contents.
    let (pdf, _) = document(b, &pages)?;
    pdf.render_to_file(output).map_err(|e| anyhow!("rendering PDF: {e}"))?;
    Ok(())
}
