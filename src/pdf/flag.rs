//! The front page illustration: a Dutch flag with the orange pennant
//! ("wimpel") above it, coming in from the left edge of the page. The flag
//! waves more towards its free end and is shaded along the folds; the
//! pennant touches the flag at the page edge and lifts away further out.
//! Every band keeps the same width along its length.
//!
//! genpdf cannot fill curved shapes, so the shapes are written as vector
//! paths into the first page of the finished PDF.

use super::PAGE_HEIGHT;
use crate::book;
use anyhow::Result;
use std::f64::consts::TAU;
use std::fmt::Write;

/// Flag size in mm: three stripes, 3:2 like the real flag.
const STRIPE: f64 = 22.0;
const LENGTH: f64 = 99.0;
/// Pennant width and length.
const PENNANT: f64 = 8.0;
const PENNANT_LENGTH: f64 = LENGTH + 10.0;
/// Top of the flag at the left edge, in mm from the top of the page.
const FLAG_TOP: f64 = 192.0;
/// Hoist edge of the flag and pennant: just past the left edge of the page.
const HOIST: f64 = -1.0;
/// Slices per mm along the flag; enough for smooth curves and shading.
const STEP: f64 = 0.5;

fn smoothstep(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Vertical displacement of the flag at `u` mm from the hoist: small near
/// the hoist, larger towards the free end.
fn flag_wave(u: f64) -> f64 {
    let t = u / LENGTH;
    (0.6 + 5.0 * t) * (TAU * u / 62.0 - 0.6).sin() + 3.0 * t * t
}

/// Slope of a curve at `u`, for shading.
fn slope(f: fn(f64) -> f64, u: f64) -> f64 {
    (f(u + 0.1) - f(u - 0.1)) / 0.2
}

/// Lower edge of the pennant relative to `FLAG_TOP`: on the flag at the
/// hoist, rising away from it towards the end, fluttering a little.
fn pennant_wave(u: f64) -> f64 {
    let t = u / PENNANT_LENGTH;
    -16.0 * smoothstep(t * 1.15) + 3.5 * t * (TAU * u / 48.0 + 0.4).sin()
}

/// `rgb` made lighter or darker by `shade` (-1 dark to 1 light).
fn shaded((r, g, b): (u8, u8, u8), shade: f64) -> (f64, f64, f64) {
    let f = |c: u8| {
        let c = f64::from(c) / 255.0;
        if shade < 0.0 { c * (1.0 + 0.22 * shade) } else { c + (1.0 - c) * 0.18 * shade }
    };
    (f(r), f(g), f(b))
}

/// Fills the polygon through `points` (mm from the top left of the page).
fn polygon(out: &mut String, (r, g, b): (f64, f64, f64), points: &[(f64, f64)]) {
    let pt = |mm: f64| mm * 72.0 / 25.4;
    let _ = writeln!(out, "{r:.3} {g:.3} {b:.3} rg");
    for (k, &(x, y)) in points.iter().enumerate() {
        let op = if k == 0 { "m" } else { "l" };
        let _ = writeln!(out, "{:.2} {:.2} {op}", pt(x), pt(PAGE_HEIGHT - y));
    }
    out.push_str("h f\n");
}

/// A band along a waving curve, drawn as thin slices so that each slice
/// can be shaded by the slope of the curve there.
fn band(out: &mut String, rgb: (u8, u8, u8), length: f64, top: impl Fn(f64) -> f64, width: f64, shade: impl Fn(f64) -> f64) {
    let n = (length / STEP).round() as usize;
    for i in 0..n {
        let u0 = i as f64 * STEP;
        // Overlap the next slice a little so no hairline gaps show.
        let u1 = (u0 + STEP + 0.15).min(length);
        let (y0, y1) = (top(u0), top(u1));
        let points = [(HOIST + u0, y0), (HOIST + u1, y1), (HOIST + u1, y1 + width), (HOIST + u0, y0 + width)];
        polygon(out, shaded(rgb, shade(u0 + STEP / 2.0)), &points);
    }
}

/// PDF drawing operators for the illustration.
fn content() -> String {
    let mut out = String::from("q\n");

    // Folds facing up are lighter, folds facing down darker.
    let flag_shade = |u: f64| (-slope(flag_wave, u) / 0.5).clamp(-1.0, 1.0);
    // The white stripe is a touch off-white so it shows on the page.
    let white = (246, 246, 246);
    for (k, rgb) in [book::FLAG[0], white, book::FLAG[2]].into_iter().enumerate() {
        let offset = FLAG_TOP + STRIPE * k as f64;
        band(&mut out, rgb, LENGTH, |u| offset + flag_wave(u), STRIPE, flag_shade);
    }

    let pennant_top = |u: f64| FLAG_TOP - PENNANT + pennant_wave(u) + flag_wave(u).min(0.0) * (1.0 - u / PENNANT_LENGTH);
    let pennant_shade = |u: f64| (-slope(pennant_wave, u) / 0.5).clamp(-1.0, 1.0);
    band(&mut out, book::FRONT_ORANGE, PENNANT_LENGTH, pennant_top, PENNANT, pennant_shade);

    out.push_str("Q\n");
    out
}

/// Draws the illustration on the first page, underneath its text.
pub(super) fn add(doc: &mut lopdf::Document) -> Result<()> {
    use lopdf::{Object, Stream, dictionary};
    let Some(&page) = doc.get_pages().get(&1) else {
        return Ok(());
    };
    let stream = doc.add_object(Stream::new(dictionary! {}, content().into_bytes()));
    let page = doc.get_object_mut(page)?.as_dict_mut()?;
    let contents = match page.get(b"Contents")? {
        Object::Array(a) => std::iter::once(Object::from(stream)).chain(a.iter().cloned()).collect(),
        other => vec![Object::from(stream), other.clone()],
    };
    page.set("Contents", contents);
    Ok(())
}
