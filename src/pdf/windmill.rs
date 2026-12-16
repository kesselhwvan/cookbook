//! The front page illustration: a Dutch windmill behind the whole page, in
//! orange, red, cream and blue, drawn half transparent so the title stays
//! readable on top of it.
//!
//! A smock mill on a brick base with a gallery, a red cap and four lattice
//! sails, standing in striped tulip fields with a canal running towards the
//! horizon.
//!
//! genpdf cannot draw curves or transparency, so the drawing is written as
//! vector paths into a transparency group on the first page of the finished
//! PDF, painted at `OPACITY`.

use super::{PAGE_HEIGHT, PAGE_WIDTH};
use anyhow::Result;
use std::f64::consts::PI;
use std::fmt::Write;

/// Opacity of the whole drawing, 0 to 1.
const OPACITY: f64 = 0.5;
/// Opacity of the card behind the title, within the drawing.
const CARD_OPACITY: f64 = 0.8;

type Rgb = (u8, u8, u8);
const ORANGE: Rgb = (255, 124, 0);
const RED: Rgb = (174, 28, 40);
const BLUE: Rgb = (33, 70, 139);
const CREAM: Rgb = (245, 230, 196);
const DARK_BLUE: Rgb = (22, 48, 100);
const LIGHT_BLUE: Rgb = (70, 108, 178);
const DARK_RED: Rgb = (128, 18, 28);

/// Centre line of the mill and the horizon, in mm.
const MID: f64 = PAGE_WIDTH / 2.0;
const HORIZON: f64 = 238.0;
/// Hub of the sails.
const HUB: (f64, f64) = (MID, 92.0);
const SAIL_LENGTH: f64 = 104.0;
/// Angle of the first sail from straight up, in degrees.
const SAIL_ANGLE: f64 = 22.0;

type Point = (f64, f64);

/// Collects PDF drawing operators. Coordinates are in mm from the top left
/// of the page.
struct Pen(String);

impl Pen {
    fn pt(p: Point) -> (f64, f64) {
        let k = 72.0 / 25.4;
        (p.0 * k, (PAGE_HEIGHT - p.1) * k)
    }

    fn path(&mut self, points: &[Point]) {
        for (i, &p) in points.iter().enumerate() {
            let (x, y) = Self::pt(p);
            let op = if i == 0 { "m" } else { "l" };
            let _ = writeln!(self.0, "{x:.2} {y:.2} {op}");
        }
    }

    fn fill(&mut self, (r, g, b): Rgb, points: &[Point]) {
        let _ = writeln!(self.0, "{:.3} {:.3} {:.3} rg", f64::from(r) / 255.0, f64::from(g) / 255.0, f64::from(b) / 255.0);
        self.path(points);
        self.0.push_str("h f\n");
    }

    fn line(&mut self, (r, g, b): Rgb, width: f64, points: &[Point]) {
        let _ = writeln!(
            self.0,
            "{:.3} {:.3} {:.3} RG {:.2} w",
            f64::from(r) / 255.0,
            f64::from(g) / 255.0,
            f64::from(b) / 255.0,
            width * 72.0 / 25.4
        );
        self.path(points);
        self.0.push_str("S\n");
    }

    fn rect(&mut self, rgb: Rgb, (x, y): Point, w: f64, h: f64) {
        self.fill(rgb, &[(x, y), (x + w, y), (x + w, y + h), (x, y + h)]);
    }

    fn circle(&mut self, rgb: Rgb, c: Point, r: f64) {
        self.fill(rgb, &arc(c, r, r, 0.0, 2.0 * PI, 48));
    }

    fn ring(&mut self, rgb: Rgb, width: f64, c: Point, r: f64) {
        let mut points = arc(c, r, r, 0.0, 2.0 * PI, 48);
        points.push(points[0]);
        self.line(rgb, width, &points);
    }
}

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

fn lerp(a: Point, b: Point, t: f64) -> Point {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}

/// Tulip fields: stripes fanning out from a point on the horizon, with a
/// canal down the middle.
fn fields(pen: &mut Pen) {
    let vanish = (MID + 30.0, HORIZON - 40.0);
    // Clip everything to the land below the horizon.
    pen.0.push_str("q\n");
    pen.path(&[(-5.0, HORIZON), (PAGE_WIDTH + 5.0, HORIZON), (PAGE_WIDTH + 5.0, PAGE_HEIGHT + 5.0), (-5.0, PAGE_HEIGHT + 5.0)]);
    pen.0.push_str("h W n\n");
    let colours = [RED, CREAM, ORANGE, CREAM];
    let stripes = 22;
    let along = |i: usize| -> Point {
        // Points along the bottom edge and the sides, spread so the stripes
        // look even in perspective.
        let t = i as f64 / stripes as f64;
        (-160.0 + t * (PAGE_WIDTH + 320.0), PAGE_HEIGHT + 5.0)
    };
    for i in 0..stripes {
        let canal = i == stripes / 2 - 2;
        let rgb = if canal { BLUE } else { colours[i % colours.len()] };
        pen.fill(rgb, &[vanish, along(i), along(i + 1)]);
        if canal {
            // Light on the water.
            for k in 1..4 {
                let t = 0.55 + 0.12 * f64::from(k);
                let a = lerp(vanish, along(i), t);
                let b = lerp(vanish, along(i + 1), t);
                pen.line(LIGHT_BLUE, 0.6, &[lerp(a, b, 0.3), lerp(a, b, 0.6)]);
            }
        }
    }
    // Tulip heads along the red and orange stripes, larger towards the front.
    for i in 0..stripes {
        let rgb = colours[i % colours.len()];
        if rgb == CREAM || i == stripes / 2 - 2 {
            continue;
        }
        for k in 0..14 {
            let t = 0.12 + 0.88 * (f64::from(k) / 13.0).powf(1.6);
            let p = lerp(lerp(vanish, along(i), t), lerp(vanish, along(i + 1), t), 0.5);
            let r = 0.3 + 1.6 * t;
            let dark = if rgb == RED { DARK_RED } else { RED };
            pen.fill(dark, &arc(p, r, r * 1.2, PI, 2.0 * PI, 10).into_iter().chain([(p.0, p.1 + r * 0.6)]).collect::<Vec<_>>());
        }
    }
    pen.0.push_str("Q\n");
    // Line of trees and a farm on the horizon.
    for k in 0..9 {
        let x = 8.0 + 9.0 * f64::from(k);
        pen.fill(BLUE, &arc((x, HORIZON), 4.5, 5.5, PI, 2.0 * PI, 16));
    }
    pen.fill(RED, &[(160.0, HORIZON), (160.0, HORIZON - 7.0), (166.0, HORIZON - 12.0), (172.0, HORIZON - 7.0), (172.0, HORIZON)]);
    pen.rect(CREAM, (164.5, HORIZON - 5.0), 3.0, 5.0);
    pen.line(BLUE, 0.5, &[(0.0, HORIZON), (PAGE_WIDTH, HORIZON)]);
}

/// Brick base, gallery, eight-sided body and cap.
fn mill(pen: &mut Pen) {
    let ground = HORIZON + 8.0;

    // Brick base.
    let base_top = 206.0;
    let (bl, br) = (MID - 42.0, MID + 42.0);
    let (tl, tr) = (MID - 38.0, MID + 38.0);
    pen.fill(RED, &[(bl, ground), (br, ground), (tr, base_top), (tl, base_top)]);
    let mut row = 0;
    let mut y = ground - 3.0;
    while y > base_top + 1.0 {
        let t = (ground - y) / (ground - base_top);
        let (l, r) = (bl + (tl - bl) * t, br + (tr - br) * t);
        pen.line(CREAM, 0.25, &[(l, y), (r, y)]);
        let mut x = l + if row % 2 == 0 { 3.0 } else { 6.0 };
        while x < r {
            pen.line(CREAM, 0.25, &[(x, y), (x, y + 3.0)]);
            x += 6.0;
        }
        y -= 3.0;
        row += 1;
    }
    // Door with an arch, and two small windows.
    let (dx, dw) = (MID - 8.0, 16.0);
    let mut door = vec![(dx, ground)];
    door.extend(arc((MID, 222.0), dw / 2.0, dw / 2.0, PI, 2.0 * PI, 20));
    door.push((dx + dw, ground));
    pen.fill(CREAM, &door);
    pen.line(DARK_BLUE, 0.6, &[(MID, 216.0), (MID, ground)]);
    pen.rect(BLUE, (dx + 2.0, 224.0), 4.5, 10.0);
    pen.rect(BLUE, (dx + 9.5, 224.0), 4.5, 10.0);
    for x in [MID - 28.0, MID + 20.0] {
        pen.rect(CREAM, (x, 216.0), 8.0, 9.0);
        pen.line(BLUE, 0.5, &[(x + 4.0, 216.0), (x + 4.0, 225.0)]);
        pen.line(BLUE, 0.5, &[(x, 220.5), (x + 8.0, 220.5)]);
    }

    // Eight-sided body: three visible faces, darker at the sides, with
    // vertical boarding.
    let body_top = 104.0;
    let (bl, br) = (MID - 36.0, MID + 36.0);
    let (tl, tr) = (MID - 20.0, MID + 20.0);
    let at = |x0: f64, x1: f64, f: f64| x0 + (x1 - x0) * f;
    let faces = [(0.0, 0.24, DARK_BLUE), (0.24, 0.76, BLUE), (0.76, 1.0, LIGHT_BLUE)];
    for (f0, f1, rgb) in faces {
        pen.fill(
            rgb,
            &[
                (at(bl, br, f0), base_top),
                (at(bl, br, f1), base_top),
                (at(tl, tr, f1), body_top),
                (at(tl, tr, f0), body_top),
            ],
        );
    }
    for k in 1..24 {
        let f = f64::from(k) / 24.0;
        pen.line(DARK_BLUE, 0.2, &[(at(bl, br, f), base_top), (at(tl, tr, f), body_top)]);
    }
    // Windows on the body.
    for (y, w, h) in [(176.0, 9.0, 11.0), (140.0, 7.0, 9.0)] {
        pen.rect(CREAM, (MID - w / 2.0, y), w, h);
        pen.line(DARK_BLUE, 0.5, &[(MID, y), (MID, y + h)]);
        pen.line(DARK_BLUE, 0.5, &[(MID - w / 2.0, y + h / 2.0), (MID + w / 2.0, y + h / 2.0)]);
    }

    // Gallery (stelling) around the body at the top of the base.
    let deck = base_top - 2.0;
    let (gl, gr) = (MID - 62.0, MID + 62.0);
    // Struts from the deck down to the base.
    for (x0, x1) in [(gl + 4.0, MID - 40.0), (gl + 22.0, MID - 39.0), (gr - 4.0, MID + 40.0), (gr - 22.0, MID + 39.0)] {
        pen.line(DARK_RED, 0.9, &[(x0, deck + 2.0), (x1, deck + 16.0)]);
    }
    pen.rect(ORANGE, (gl, deck), gr - gl, 3.0);
    for k in 0..=31 {
        pen.line(DARK_RED, 0.2, &[(gl + 4.0 * f64::from(k), deck), (gl + 4.0 * f64::from(k), deck + 3.0)]);
    }
    // Railing.
    let rail = deck - 9.0;
    pen.line(RED, 0.8, &[(gl, rail), (gr, rail)]);
    pen.line(RED, 0.4, &[(gl, rail + 4.5), (gr, rail + 4.5)]);
    let mut x = gl;
    while x <= gr + 0.1 {
        pen.line(RED, 0.6, &[(x, rail), (x, deck)]);
        x += 7.75;
    }

    // Tail beam and winding wheel (kruirad), turning the cap into the wind.
    let wheel = (gr - 8.0, rail - 4.0);
    pen.line(DARK_RED, 1.4, &[(MID + 18.0, body_top - 2.0), wheel]);
    pen.line(DARK_RED, 0.8, &[(MID + 14.0, body_top + 4.0), wheel]);
    pen.ring(DARK_RED, 0.8, wheel, 6.0);
    for k in 0..8 {
        let a = PI / 4.0 * f64::from(k);
        pen.line(DARK_RED, 0.4, &[wheel, (wheel.0 + 6.0 * a.cos(), wheel.1 + 6.0 * a.sin())]);
    }

    // Cap: a rounded red hood with a cream trim.
    let mut cap = arc((MID, body_top), 25.0, 21.0, PI, 2.0 * PI, 40);
    cap.push((MID + 25.0, body_top + 2.0));
    cap.push((MID - 25.0, body_top + 2.0));
    pen.fill(RED, &cap);
    pen.fill(DARK_RED, &arc((MID + 8.0, body_top), 17.0, 21.0, 1.5 * PI, 2.0 * PI, 20).into_iter().chain([(MID + 8.0, body_top)]).collect::<Vec<_>>());
    for k in 1..6 {
        let ry = 21.0 * f64::from(k) / 6.0;
        pen.line(DARK_RED, 0.25, &arc((MID, body_top), 25.0 * (1.0 - 0.04 * f64::from(k)), ry, PI * 1.05, PI * 1.95, 30));
    }
    pen.rect(CREAM, (MID - 26.0, body_top), 52.0, 2.5);
}

/// Four lattice sails on their stocks.
fn sails(pen: &mut Pen) {
    for k in 0..4 {
        let a = (SAIL_ANGLE + 90.0 * f64::from(k)).to_radians();
        // Along the sail (outwards) and across it (the side the lattice is on).
        let dir = (a.sin(), -a.cos());
        let side = (-dir.1, dir.0);
        let at = |s: f64, t: f64| (HUB.0 + dir.0 * s + side.0 * t, HUB.1 + dir.1 * s + side.1 * t);

        let (s0, s1) = (16.0, SAIL_LENGTH);
        let width = 22.0;
        // Sail cloth, half drawn in.
        pen.fill(CREAM, &[at(s0, 1.5), at(s1, 1.5), at(s1, width), at(s0, width)]);
        pen.fill(ORANGE, &[at(s0, 1.5), at(s0 + (s1 - s0) * 0.45, 1.5), at(s0 + (s1 - s0) * 0.45, width * 0.55), at(s0, width * 0.55)]);
        // Lattice: cross bars and long rails.
        let mut s = s0;
        while s <= s1 + 0.01 {
            pen.line(DARK_RED, 0.45, &[at(s, 0.0), at(s, width)]);
            s += (s1 - s0) / 18.0;
        }
        for t in [width / 3.0, 2.0 * width / 3.0] {
            pen.line(DARK_RED, 0.3, &[at(s0, t), at(s1, t)]);
        }
        pen.line(DARK_RED, 0.8, &[at(s0, width), at(s1, width)]);
        // Leading board on the other side of the stock.
        pen.fill(BLUE, &[at(s0 + 6.0, -1.5), at(s1, -1.5), at(s1, -5.5), at(s0 + 6.0, -4.0)]);
        // The stock itself, tapering towards the tip.
        pen.fill(RED, &[at(0.0, -2.2), at(s1 + 2.0, -1.0), at(s1 + 2.0, 1.0), at(0.0, 2.2)]);
    }
    // Hub with the brake wheel behind it.
    pen.circle(DARK_RED, HUB, 6.0);
    pen.circle(ORANGE, HUB, 3.5);
    pen.circle(DARK_BLUE, HUB, 1.6);
}

/// A few birds and the sun.
fn sky(pen: &mut Pen) {
    pen.circle(ORANGE, (178.0, 42.0), 14.0);
    for k in 0..12 {
        let a = PI / 6.0 * f64::from(k);
        let (c, s) = (a.cos(), a.sin());
        pen.line(ORANGE, 0.8, &[(178.0 + 17.0 * c, 42.0 + 17.0 * s), (178.0 + 21.0 * c, 42.0 + 21.0 * s)]);
    }
    for &(x, y, s) in &[(30.0, 40.0, 4.0), (42.0, 34.0, 3.0), (36.0, 52.0, 2.5), (155.0, 140.0, 3.0)] {
        pen.line(BLUE, 0.6, &arc((x - s / 2.0, y), s / 2.0, s / 2.5, PI * 1.1, PI * 1.9, 8));
        pen.line(BLUE, 0.6, &arc((x + s / 2.0, y), s / 2.0, s / 2.5, PI * 1.1, PI * 1.9, 8));
    }
}

/// A pale card with rounded corners behind the title, name and date, so
/// they stay readable over the sails.
fn card(pen: &mut Pen) {
    let (x0, y0, x1, y1, r) = (44.0, 62.0, 166.0, 146.0, 6.0);
    let mut outline = arc((x1 - r, y0 + r), r, r, 1.5 * PI, 2.0 * PI, 8);
    outline.extend(arc((x1 - r, y1 - r), r, r, 0.0, 0.5 * PI, 8));
    outline.extend(arc((x0 + r, y1 - r), r, r, 0.5 * PI, PI, 8));
    outline.extend(arc((x0 + r, y0 + r), r, r, PI, 1.5 * PI, 8));
    pen.0.push_str("q /Card gs\n");
    pen.fill((255, 253, 247), &outline);
    pen.0.push_str("Q\n");
    outline.push(outline[0]);
    pen.line(ORANGE, 0.6, &outline);
}

/// PDF drawing operators for the whole picture.
fn content() -> String {
    let mut pen = Pen(String::from("1 J 1 j\n"));
    sky(&mut pen);
    fields(&mut pen);
    mill(&mut pen);
    sails(&mut pen);
    card(&mut pen);
    pen.0
}

/// Draws the illustration behind the text of the first page.
pub(super) fn add(doc: &mut lopdf::Document) -> Result<()> {
    use lopdf::{Dictionary, Object, Stream, dictionary};
    let Some(&page) = doc.get_pages().get(&1) else {
        return Ok(());
    };
    let pt = |mm: f64| Object::Real(mm * 72.0 / 25.4);

    // Drawn as one transparency group, so overlapping parts do not show
    // through each other: the finished picture is faded as a whole.
    let picture = doc.add_object(Stream::new(
        dictionary! {
            "Type" => "XObject",
            "Subtype" => "Form",
            "BBox" => vec![pt(0.0), pt(0.0), pt(PAGE_WIDTH), pt(PAGE_HEIGHT)],
            "Group" => dictionary! { "S" => "Transparency" },
            "Resources" => dictionary! {
                "ExtGState" => dictionary! {
                    "Card" => dictionary! { "Type" => "ExtGState", "ca" => CARD_OPACITY },
                },
            },
        },
        content().into_bytes(),
    ));
    let fade = doc.add_object(dictionary! { "Type" => "ExtGState", "ca" => OPACITY, "CA" => OPACITY });
    let draw = doc.add_object(Stream::new(dictionary! {}, b"q /Fade gs /Windmill Do Q\n".to_vec()));

    // The page's resources may be inline or a reference; work on a copy and
    // store it inline.
    let mut resources = match doc.get_object(page)?.as_dict()?.get(b"Resources") {
        Ok(Object::Reference(id)) => doc.get_object(*id)?.as_dict()?.clone(),
        Ok(Object::Dictionary(d)) => d.clone(),
        _ => Dictionary::new(),
    };
    for (kind, name, id) in [(&b"XObject"[..], "Windmill", picture), (&b"ExtGState"[..], "Fade", fade)] {
        let mut entries = match resources.get(kind) {
            Ok(Object::Reference(r)) => doc.get_object(*r)?.as_dict()?.clone(),
            Ok(Object::Dictionary(d)) => d.clone(),
            _ => Dictionary::new(),
        };
        entries.set(name, id);
        resources.set(kind.to_vec(), entries);
    }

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
