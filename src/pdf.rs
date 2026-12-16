use printpdf::*;
use std::fs::File;
use std::io::BufWriter;

pub fn print_pdf() {
    // A4 page: 210 x 297 mm
    let (doc, page1, layer1) = PdfDocument::new("My first PDF", Mm(210.0), Mm(297.0), "Layer 1");
    let layer = doc.get_page(page1).get_layer(layer1);

    // Built-in font, so no font file is needed
    let font = doc.add_builtin_font(BuiltinFont::Helvetica).unwrap();

    // Text, size in points, x and y in mm from the bottom-left corner
    layer.use_text("Hello from Rust!", 24.0, Mm(20.0), Mm(270.0), &font);
    layer.use_text(
        "This PDF was made with printpdf.",
        12.0,
        Mm(20.0),
        Mm(260.0),
        &font,
    );

    let file = File::create("hello.pdf").unwrap();
    doc.save(&mut BufWriter::new(file)).unwrap();
}
