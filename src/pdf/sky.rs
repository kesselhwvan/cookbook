//! The front page illustration: a sun at the top right and a flock of
//! birds at the top left, drawn half transparent.
//!
//! genpdf cannot draw curves or transparency, so the shapes are written as
//! vector paths into the first page of the finished PDF.

use super::PAGE_HEIGHT;
use anyhow::Result;
use std::f64::consts::PI;
use std::fmt::Write;

/// Opacity of the drawing, 0 to 1.
const OPACITY: f64 = 0.5;

type Rgb = (u8, u8, u8);
const ORANGE: Rgb = (255, 124, 0);
const BLUE: Rgb = (33, 70, 139);

/// Sun centre and radius, in mm from the top left of the page.
const SUN: (f64, f64) = (178.0, 42.0);
const SUN_RADIUS: f64 = 14.0;

/// Birds: centre and wingspan in mm, a loose flock at the top left.
const BIRDS: [(f64, f64, f64); 10] = [
    (24.0, 30.0, 7.0),
    (38.0, 24.0, 6.0),
    (33.0, 41.0, 5.5),
    (52.0, 33.0, 5.0),
    (46.0, 48.0, 4.5),
    (64.0, 26.0, 4.5),
    (18.0, 52.0, 4.0),
    (62.0, 44.0, 3.5),
    (76.0, 36.0, 3.0),
    (30.0, 60.0, 3.0),
];

type Point = (f64, f64);

/// Points along an elliptical arc from angle `a0` to `a1` (radians, 0 is
/// right, increasing clockwise on the page).
fn arc((cx, cy): Point, rx: f64, ry: f64, a0: f64, a1: f64, n: usize) -> Vec<Point> {
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f64 / n as f64;
            (cx + rx * a.cos(), cy + ry * a.sin())
        })
        .collect()
}

/// Collects PDF drawing operators. Coordinates are in mm from the top left
/// of the page.
struct Pen(String);

impl Pen {
    fn path(&mut self, points: &[Point]) {
        let k = 72.0 / 25.4;
        for (i, &(x, y)) in points.iter().enumerate() {
            let op = if i == 0 { "m" } else { "l" };
            let _ = writeln!(self.0, "{:.2} {:.2} {op}", x * k, (PAGE_HEIGHT - y) * k);
        }
    }

    fn color(&mut self, (r, g, b): Rgb, op: &str) {
        let _ = writeln!(self.0, "{:.3} {:.3} {:.3} {op}", f64::from(r) / 255.0, f64::from(g) / 255.0, f64::from(b) / 255.0);
    }

    fn fill(&mut self, rgb: Rgb, points: &[Point]) {
        self.color(rgb, "rg");
        self.path(points);
        self.0.push_str("h f\n");
    }

    fn line(&mut self, rgb: Rgb, width: f64, points: &[Point]) {
        self.color(rgb, "RG");
        let _ = writeln!(self.0, "{:.2} w", width * 72.0 / 25.4);
        self.path(points);
        self.0.push_str("S\n");
    }
}

/// PDF drawing operators for the sun and the birds.
fn content() -> String {
    let mut pen = Pen(String::from("q /Fade gs 1 J 1 j\n"));
    pen.fill(ORANGE, &arc(SUN, SUN_RADIUS, SUN_RADIUS, 0.0, 2.0 * PI, 48));
    for k in 0..12 {
        let a = PI / 6.0 * f64::from(k);
        let (c, s) = (a.cos(), a.sin());
        let ray = |r: f64| (SUN.0 + r * c, SUN.1 + r * s);
        pen.line(ORANGE, 0.8, &[ray(SUN_RADIUS + 3.0), ray(SUN_RADIUS + 7.0)]);
    }
    // Each bird is two shallow arcs meeting in the middle.
    for (x, y, span) in BIRDS {
        let span = span * 1.4;
        let (w, h) = (span / 4.0, span / 5.0);
        let width = 0.35 + span * 0.06;
        pen.line(BLUE, width, &arc((x - w, y), w, h, PI * 1.1, PI * 1.9, 10));
        pen.line(BLUE, width, &arc((x + w, y), w, h, PI * 1.1, PI * 1.9, 10));
    }
    pen.0.push_str("Q\n");
    pen.0
}

/// Draws the sun and birds on the first page, underneath its text.
pub(super) fn add(doc: &mut lopdf::Document) -> Result<()> {
    use lopdf::{Dictionary, Object, Stream, dictionary};
    let Some(&page) = doc.get_pages().get(&1) else {
        return Ok(());
    };
    let fade = doc.add_object(dictionary! { "Type" => "ExtGState", "ca" => OPACITY, "CA" => OPACITY });
    let draw = doc.add_object(Stream::new(dictionary! {}, content().into_bytes()));

    // The page's resources may be inline or a reference; work on a copy and
    // store it inline.
    let mut resources = match doc.get_object(page)?.as_dict()?.get(b"Resources") {
        Ok(Object::Reference(id)) => doc.get_object(*id)?.as_dict()?.clone(),
        Ok(Object::Dictionary(d)) => d.clone(),
        _ => Dictionary::new(),
    };
    let mut states = match resources.get(b"ExtGState") {
        Ok(Object::Reference(r)) => doc.get_object(*r)?.as_dict()?.clone(),
        Ok(Object::Dictionary(d)) => d.clone(),
        _ => Dictionary::new(),
    };
    states.set("Fade", fade);
    resources.set("ExtGState", states);

    let page = doc.get_object_mut(page)?.as_dict_mut()?;
    page.set("Resources", resources);
    // Painted first, so the text lies on top.
    let contents = match page.get(b"Contents")? {
        Object::Array(a) => std::iter::once(Object::from(draw)).chain(a.iter().cloned()).collect(),
        other => vec![Object::from(draw), other.clone()],
    };
    page.set("Contents", contents);
    Ok(())
}
