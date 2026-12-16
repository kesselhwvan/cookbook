//! The front page illustration: a Dutch flag with the orange pennant
//! ("wimpel") above it. On the left half of the page everything is straight
//! and attached; on the right half the flag waves and the pennant comes
//! loose and lifts away from the red stripe. Every band keeps its width.
//!
//! genpdf cannot fill curved shapes, so the shapes are written as vector
//! paths into the first page of the finished PDF.

use super::{PAGE_HEIGHT, PAGE_WIDTH};
use crate::book;
use anyhow::Result;
use std::f64::consts::TAU;
use std::fmt::Write;

/// Vertical centre of the illustration at the pole, in mm from the top.
const CENTRE: f64 = PAGE_HEIGHT * 0.75;
const STRIPE: f64 = 14.0;
const PENNANT: f64 = 9.0;
/// Where the wave starts: halfway across the page.
const START: f64 = PAGE_WIDTH / 2.0;

/// 0 below `a`, 1 above `b`, smooth in between.
fn smoothstep(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Vertical displacement of the flag at `x`: straight up to `START`, then
/// a wave that grows in over the first few centimetres.
fn wave(x: f64) -> f64 {
    6.0 * smoothstep(START, START + 40.0, x) * (TAU * (x - START) / 90.0).sin()
}

/// Top of the red stripe at `x`, in mm from the top of the page.
fn flag_top(x: f64) -> f64 {
    CENTRE - (PENNANT + 3.0 * STRIPE) / 2.0 + PENNANT + wave(x)
}

/// Bottom edge of the pennant: on the red stripe up to `START`, then
/// lifting away and fluttering a little out of step with the flag.
fn pennant_bottom(x: f64) -> f64 {
    let loose = smoothstep(START + 10.0, PAGE_WIDTH, x);
    flag_top(x) - 10.0 * loose + 2.5 * loose * (TAU * (x - START) / 60.0 + 0.5).sin()
}

/// A closed, filled path through `top` (left to right) and `bottom` (right
/// to left), in mm from the top left of the page.
fn shape(out: &mut String, (r, g, b): (u8, u8, u8), top: &[(f64, f64)], bottom: &[(f64, f64)]) {
    let pt = |mm: f64| mm * 72.0 / 25.4;
    let _ = writeln!(out, "{:.4} {:.4} {:.4} rg", f64::from(r) / 255.0, f64::from(g) / 255.0, f64::from(b) / 255.0);
    for (k, &(x, y)) in top.iter().chain(bottom.iter().rev()).enumerate() {
        let op = if k == 0 { "m" } else { "l" };
        let _ = writeln!(out, "{:.2} {:.2} {op}", pt(x), pt(PAGE_HEIGHT - y));
    }
    out.push_str("h f\n");
}

/// PDF drawing operators for the illustration.
fn content() -> String {
    // A point every half millimetre, a little past both page edges.
    let xs: Vec<f64> = (-2..=(PAGE_WIDTH as i32 + 2) * 2).map(|i| f64::from(i) / 2.0).collect();
    let edge = |dy: f64| -> Vec<(f64, f64)> { xs.iter().map(|&x| (x, flag_top(x) + dy)).collect() };

    let mut out = String::from("q\n");
    // Red and blue; the white stripe between them is the page.
    shape(&mut out, book::FLAG[0], &edge(0.0), &edge(STRIPE));
    shape(&mut out, book::FLAG[2], &edge(2.0 * STRIPE), &edge(3.0 * STRIPE));

    let bottom: Vec<(f64, f64)> = xs.iter().map(|&x| (x, pennant_bottom(x))).collect();
    let top: Vec<(f64, f64)> = xs.iter().map(|&x| (x, pennant_bottom(x) - PENNANT)).collect();
    shape(&mut out, book::FRONT_ORANGE, &top, &bottom);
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
