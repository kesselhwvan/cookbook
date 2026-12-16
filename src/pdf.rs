//! Output layer: lays out the book as a PDF.
//!
//! Page order: front page, contents, then per chapter an opening page with a
//! coloured bar followed by its recipes, one recipe per page. genpdf handles
//! line wrapping and page breaks; a custom page decorator draws everything
//! that is not flowing text (front page, bars, running headers, page numbers).
//! The front-page illustration (assets/front.png) is made by
//! tools/front_illustration.py and compiled into the binary.
//! Coloured areas are a one-pixel image stretched to size: genpdf cannot fill
//! shapes, and an image gives one solid colour without stripes.
//!
//! Marker elements tell the decorator what kind the next page is. The PDF is
//! rendered twice: the first pass records on which page each chapter starts,
//! the second writes those page numbers into the contents.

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
    illustration: image::DynamicImage,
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
                self.centered(ctx, &area, 45.0, title, book::TITLE);
                self.centered(ctx, &area, 68.0, author, book::AUTHOR);
                // Illustration: 1700 x 1200 px at 254 dpi is 170 x 120 mm.
                let x = (PAGE_WIDTH - 170.0) / 2.0;
                area.add_image(&self.illustration, Position::new(x, 210.0), Scale::new(1, 1), Rotation::from_degrees(0.0), Some(254.0));
                self.centered(ctx, &area, 245.0, edition, &self.edition);
                area.add_margins(MARGIN);
            }
            PageKind::Contents => area.add_margins(MARGIN),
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
        illustration: image::load_from_memory(include_bytes!("../assets/front.png"))?,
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
    for (chapter, page) in b.chapters.iter().zip(pages) {
        pdf.push(ContentsLine {
            label: format!("Chapter {}:", chapter.number),
            title: chapter.title.clone(),
            page: page.map(|p| p.to_string()).unwrap_or_default(),
        });
    }
    Ok(())
}

/// "Chapter 1:  Breakfast . . . . . . . . 1", dots aligned across lines.
struct ContentsLine {
    label: String,
    title: String,
    page: String,
}

impl Element for ContentsLine {
    fn render(
        &mut self,
        ctx: &genpdf::Context,
        area: render::Area<'_>,
        base: style::Style,
    ) -> Result<RenderResult, genpdf::error::Error> {
        let fonts = &ctx.font_cache;
        let text = base.with_font_size(14);
        let grey = text.with_color(GREY);
        let height = text.line_height(fonts) * 1.8;
        if area.size().height < height {
            return Ok(RenderResult { size: Size::new(0, 0), has_more: true });
        }
        let width = area.size().width;

        let label = grey.str_width(fonts, &self.label);
        area.print_str(fonts, Position::new(0, 0), grey, &self.label)?;
        let title_x = label + Mm::from(2.5);
        area.print_str(fonts, Position::new(title_x, Mm::from(0.0)), text, &self.title)?;
        let page_x = width - text.str_width(fonts, &self.page);
        area.print_str(fonts, Position::new(page_x, Mm::from(0.0)), text, &self.page)?;

        // Dots on a fixed grid from the right edge, so they line up.
        let step = Mm::from(2.5);
        let start = title_x + text.str_width(fonts, &self.title) + Mm::from(2.0);
        let mut x = width - Mm::from(10.0);
        while x > start {
            area.print_str(fonts, Position::new(x, Mm::from(0.0)), grey, ".")?;
            x -= step;
        }

        Ok(RenderResult { size: Size::new(width, height), has_more: false })
    }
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
