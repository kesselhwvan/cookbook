//! Page kinds, the shared render state, and the page decorator that draws
//! everything outside the flowing text: front page, chapter bars, running
//! headers and page numbers.

use super::{BAR_SHARE, GREY, HEADER_MARGIN, MARGIN, PAGE_HEIGHT, PAGE_WIDTH, fill};
use crate::book;
use genpdf::{Element, Mm, Position, RenderResult, render, style};
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Clone, Copy)]
pub(super) enum PageKind {
    Front,
    Contents,
    /// Opening page of the chapter at this index.
    Opening(usize),
    /// Recipe page in the chapter at this index.
    Recipe(usize),
}

pub(super) struct State {
    /// Kind of the next page the decorator prepares.
    pub(super) kind: PageKind,
    /// Physical number of the current page, from 1.
    pub(super) page: usize,
    /// Physical page of each chapter's opening page.
    pub(super) chapter_pages: Vec<Option<usize>>,
    /// Physical first page of each recipe, per chapter.
    pub(super) recipe_pages: Vec<Vec<Option<usize>>>,
    /// Physical page of the main contents.
    pub(super) contents_page: Option<usize>,
    /// Distance from the top of the page to the bottom of the current
    /// page's content area, in mm. Elements get an area that reaches down
    /// to here, which gives their position on the page.
    pub(super) bottom: f64,
    /// Clickable contents lines, added to the PDF after rendering.
    pub(super) links: Vec<Link>,
}

/// A clickable rectangle on a contents page.
pub(super) struct Link {
    /// Physical page the rectangle is on.
    pub(super) page: usize,
    /// Left, top, right, bottom in mm from the top left of the page.
    pub(super) rect: (f64, f64, f64, f64),
    pub(super) target: Target,
}

#[derive(Clone, Copy)]
pub(super) enum Target {
    /// The main contents page.
    Contents,
    /// A chapter's contents page, right after its opening page.
    ChapterContents(usize),
    /// Chapter index, recipe index.
    Recipe(usize, usize),
}

impl State {
    /// Printed number of a physical page; numbering starts at the first chapter.
    pub(super) fn number(&self, page: usize) -> Option<usize> {
        let first = self.chapter_pages.first().copied().flatten()?;
        (page >= first).then(|| page - first + 1)
    }
}

pub(super) type Shared = Rc<RefCell<State>>;

/// Zero-size element that records the current page as the first page of
/// recipe `.2` in chapter `.1`.
pub(super) struct MarkRecipe(pub(super) Shared, pub(super) usize, pub(super) usize);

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
pub(super) struct NextPage(pub(super) Shared, pub(super) PageKind);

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

pub(super) struct Chrome {
    pub(super) state: Shared,
    pub(super) chapters: Vec<(usize, String, (u8, u8, u8))>,
    pub(super) edition: String,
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
                // Orange bar centred in the space above the title.
                let orange = 20.0;
                fill(&area, 0.0, 45.0 - orange / 2.0, PAGE_WIDTH, orange, book::FRONT_ORANGE);
                // Dutch flag centred in the space below the date: three
                // full-width stripes, each a bit thicker than a chapter bar.
                let stripe = 34.0;
                let top = (165.0 + PAGE_HEIGHT) / 2.0 - 1.5 * stripe;
                for (k, rgb) in book::FLAG.into_iter().enumerate() {
                    fill(&area, 0.0, top + stripe * k as f64, PAGE_WIDTH, stripe, rgb);
                }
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
