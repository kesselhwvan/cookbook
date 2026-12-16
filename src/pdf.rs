//! Output layer: lays out `Doc` values as a PDF, one recipe per page.
//! genpdf handles line wrapping and page breaks.

use crate::format::Doc;
use crate::source::Block;
use anyhow::{Result, anyhow};
use genpdf::{Element, elements, fonts, style};
use std::path::Path;

// Fonts are compiled into the binary, so it runs from any folder.
fn font_family() -> Result<fonts::FontFamily<fonts::FontData>> {
    let load = |bytes: &[u8]| fonts::FontData::new(bytes.to_vec(), None).map_err(|e| anyhow!("{e}"));
    Ok(fonts::FontFamily {
        regular: load(include_bytes!("../fonts/LiberationSans-Regular.ttf"))?,
        bold: load(include_bytes!("../fonts/LiberationSans-Bold.ttf"))?,
        italic: load(include_bytes!("../fonts/LiberationSans-Italic.ttf"))?,
        bold_italic: load(include_bytes!("../fonts/LiberationSans-BoldItalic.ttf"))?,
    })
}

pub fn render(docs: &[Doc], output: &Path) -> Result<()> {
    let mut pdf = genpdf::Document::new(font_family()?);
    pdf.set_title("Recipes");
    pdf.set_paper_size(genpdf::PaperSize::A4);
    pdf.set_font_size(11);
    pdf.set_line_spacing(1.25);
    let mut decorator = genpdf::SimplePageDecorator::new();
    decorator.set_margins(20);
    pdf.set_page_decorator(decorator);

    let grey = style::Color::Rgb(100, 100, 100);

    for (i, doc) in docs.iter().enumerate() {
        if i > 0 {
            pdf.push(elements::PageBreak::new());
        }

        pdf.push(elements::Paragraph::new(&doc.title).styled(style::Style::new().bold().with_font_size(24)));
        if let Some(byline) = &doc.byline {
            pdf.push(elements::Paragraph::new(byline).styled(style::Style::new().italic().with_color(grey)));
        }
        for line in &doc.meta {
            pdf.push(elements::Paragraph::new(line).styled(style::Style::new().with_color(grey)));
        }

        for section in &doc.sections {
            pdf.push(elements::Break::new(1));
            if !section.heading.is_empty() {
                pdf.push(
                    elements::Paragraph::new(&section.heading)
                        .styled(style::Style::new().bold().with_font_size(14)),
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

    pdf.render_to_file(output).map_err(|e| anyhow!("rendering PDF: {e}"))?;
    Ok(())
}
