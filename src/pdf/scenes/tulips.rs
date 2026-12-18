//! Lunch: tulip fields in stripes up to the horizon, with a ditch and a farm.

use super::prelude::*;

pub(super) fn tulips(pen: &mut Pen, tint: Rgb) {
    let mut rng = Random(17);
    const H: f64 = 170.0;
    const V: Point = (105.0, H);
    let leaves = mix(GRASS, tint, 0.25);

    // Clouds, then the land on the horizon: a farm and rows of trees.
    for (at, width) in [((58.0, 140.0), 34.0), ((150.0, 136.0), 42.0), ((190.0, 150.0), 24.0)] {
        cloud(pen, &mut rng, at, width, (222, 232, 242));
    }
    pen.fill(mix(leaves, WHITE, 0.2), &below(|_| H));
    let mut x = -2.0;
    while x < PAGE_WIDTH + 2.0 {
        if !(26.0..64.0).contains(&x) {
            let r = rng.range(1.8, 3.6);
            crown(pen, &mut rng, (x, H - r * 0.8), r, (128, 158, 118));
        }
        x += rng.range(3.0, 8.0);
    }
    farm(pen, &mut rng);

    // The fields: stripes that run from the front to the vanishing point.
    let colors: [Rgb; 6] = [(216, 50, 56), (246, 196, 42), (236, 112, 152), (242, 132, 40), (144, 84, 168), (248, 242, 232)];
    let mut stripes: Vec<(f64, f64, Option<Rgb>)> = Vec::new(); // bottom x range, colour (None: ditch)
    // Wide enough that the stripes reach the edges of the page at the horizon.
    let mut bx = -1900.0;
    let mut k = 0;
    while bx < 2100.0 {
        stripes.push((bx, bx + 46.0, Some(colors[k % colors.len()])));
        bx += 46.0;
        if k % 4 == 2 && (60.0..250.0).contains(&bx) {
            stripes.push((bx + 5.0, bx + 21.0, None));
            bx += 26.0;
        } else {
            bx += 12.0;
        }
        k += 1;
    }
    let wedge = |x0: f64, x1: f64| vec![V, (x1, PAGE_HEIGHT), (x0, PAGE_HEIGHT)];
    let ditch = (138, 184, 212);
    for &(x0, x1, color) in &stripes {
        match color {
            Some(c) => pen.fill(c, &wedge(x0, x1)),
            None => {
                pen.fill(ditch, &wedge(x0, x1));
                let mid = (x0 + x1) / 2.0;
                pen.fill(mix(ditch, WHITE, 0.45), &wedge(mid - 2.0, mid + 1.0));
                pen.line(mix(leaves, BLACK, 0.2), 0.4, &[V, (x0, PAGE_HEIGHT)]);
                pen.line(mix(leaves, BLACK, 0.2), 0.4, &[V, (x1, PAGE_HEIGHT)]);
            }
        }
    }
    // Flowers: small dabs far away, real tulips in the front rows.
    let stripe_at = |x: f64, y: f64| {
        let bottom = V.0 + (x - V.0) * (PAGE_HEIGHT - H) / (y - H);
        stripes.iter().find(|s| (s.0..s.1).contains(&bottom)).map(|s| s.2)
    };
    let mut d = 0.035;
    while d < 0.8 {
        let y = H + d * (PAGE_HEIGHT - H);
        let size = 0.5 + 6.0 * d;
        let mut dabs: Vec<(Rgb, (Point, Point))> = Vec::new();
        let mut x = rng.range(0.0, size);
        while x < PAGE_WIDTH {
            let jx = x + rng.range(-0.3, 0.3) * size;
            match stripe_at(jx, y) {
                Some(Some(c)) => {
                    let shade = mix(c, if rng.chance(0.5) { WHITE } else { BLACK }, rng.range(0.0, 0.18));
                    dabs.push((shade, ((jx, y), (jx, y - size * 0.5))));
                }
                Some(None) => {}
                None if d > 0.25 => dabs.push((mix(leaves, BLACK, 0.15), ((jx, y), (jx + 0.3 * size, y - size * 0.6)))),
                None => {}
            }
            x += size * 0.9;
        }
        // One stroke command per colour keeps the file small.
        dabs.sort_by_key(|(c, _)| *c);
        for group in dabs.chunk_by(|a, b| a.0 == b.0) {
            let segments: Vec<(Point, Point)> = group.iter().map(|(_, s)| *s).collect();
            pen.strokes(group[0].0, size * 0.55, &segments);
        }
        d *= 1.11;
    }
    // The front rows: tulips with stems and leaves.
    let mut y = H + 0.8 * (PAGE_HEIGHT - H);
    while y < PAGE_HEIGHT + 12.0 {
        let d = (y - H) / (PAGE_HEIGHT - H);
        let size = 10.5 * d;
        let mut x = rng.range(-size, 0.0);
        while x < PAGE_WIDTH + size {
            if let Some(Some(c)) = stripe_at(x, y.min(PAGE_HEIGHT - 0.5)) {
                let at = (x + rng.range(-0.2, 0.2) * size, y);
                tulip(pen, &mut rng, at, size, c, leaves);
            }
            x += size * rng.range(0.55, 0.75);
        }
        y += 3.2 + 3.0 * d;
    }
}

/// A single tulip standing on `base`, its flower `size` mm above it.
fn tulip(pen: &mut Pen, rng: &mut Random, (x, y): Point, size: f64, color: Rgb, green: Rgb) {
    let lean = rng.range(-0.08, 0.08) * size;
    let head = (x + lean, y - size);
    pen.line(green, 0.07 * size, &[(x, y), (x + lean * 0.5, y - size * 0.5), head]);
    let side = if rng.chance(0.5) { -1.0 } else { 1.0 };
    let blade = ((x + side * 0.12 * size, y - 0.3 * size), 0.62 * size, 0.16 * size, -PI / 2.0 + side * 0.35);
    pen.stamps(mix(green, BLACK, 0.1), Stamp::Leaf, &[blade]);
    let shade = mix(color, BLACK, rng.range(0.0, 0.12));
    pen.stamps(shade, Stamp::Cup, &[(head, 0.36 * size, 0.36 * size, lean / size)]);
    pen.line(mix(shade, BLACK, 0.2), 0.03 * size, &[(head.0, head.1 - 0.06 * size), (head.0, head.1 - 0.34 * size)]);
}

/// A small Dutch farm on the horizon: house, barn and trees.
fn farm(pen: &mut Pen, rng: &mut Random) {
    let ground = 170.0;
    crown(pen, rng, (30.0, ground - 9.0), 5.5, (110, 146, 104));
    crown(pen, rng, (61.0, ground - 8.0), 5.0, (118, 152, 108));
    // The barn, with a large dark roof.
    pen.fill((160, 82, 66), &[(42.0, ground), (42.0, ground - 6.0), (58.0, ground - 6.0), (58.0, ground)]);
    pen.fill((78, 74, 72), &[(40.5, ground - 5.5), (45.0, ground - 12.0), (55.0, ground - 12.0), (59.5, ground - 5.5)]);
    pen.fill((236, 232, 222), &[(48.0, ground), (48.0, ground - 3.6), (52.0, ground - 3.6), (52.0, ground)]);
    // The farmhouse in front of it, with a gable and a white window.
    pen.fill((184, 92, 72), &[(33.0, ground), (33.0, ground - 5.0), (43.0, ground - 5.0), (43.0, ground)]);
    pen.fill((96, 84, 80), &[(32.0, ground - 4.6), (38.0, ground - 10.5), (44.0, ground - 4.6)]);
    pen.fill(WHITE, &[(35.0, ground - 1.6), (35.0, ground - 3.4), (37.0, ground - 3.4), (37.0, ground - 1.6)]);
}
