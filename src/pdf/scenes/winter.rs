//! Basisrecepten: a Dutch winter. Skaters glide along a frozen canal
//! between snowy banks with bare pollard willows, towards a village with a
//! church; smoke rises from a farmhouse and snow is falling.

use super::prelude::*;

pub(super) fn winter(pen: &mut Pen, tint: Rgb) {
    let mut rng = Random(47);
    const H: f64 = 168.0;
    const V: Point = (100.0, H);
    let snow = (246, 248, 252);
    let shadow = mix(tint, WHITE, 0.45);

    // A pale winter sky.
    gradient(pen, TOP + 3.0, H, &[mix(tint, WHITE, 0.94), mix(tint, WHITE, 0.6)]);

    // The village on the horizon: bare trees, snowy roofs and a church.
    let far = (152, 160, 180);
    let mut x = 2.0;
    while x < PAGE_WIDTH {
        let (angle, length) = (rng.range(-0.1, 0.1), rng.range(2.5, 4.0));
        branches(pen, &mut rng, Limb { start: (x, H + 0.5), angle, length, width: 0.5 }, 3, mix(far, WHITE, 0.2));
        x += rng.range(4.0, 9.0);
    }
    for (x, w, h) in [(112.0, 6.0, 4.0), (120.0, 5.0, 3.2), (136.0, 7.0, 4.5), (171.0, 6.0, 3.8), (179.0, 5.0, 3.0)] {
        house(pen, (x, H + 0.5), w, h, far, mix(far, BLACK, 0.15), true);
    }
    church(pen, (152.0, H + 0.5), 24.0, far, mix(far, BLACK, 0.15));
    pen.fill(WHITE, &[(152.0, H + 0.5 - 24.0 * 0.28), (152.0 + 24.0 * 0.1, H + 0.5 - 24.0 * 0.44), (152.0 + 24.0 * 0.55, H + 0.5 - 24.0 * 0.44), (152.0 + 24.0 * 0.5, H + 0.5 - 24.0 * 0.36)]);

    // Snowy fields with soft blue shadows in the hollows.
    pen.fill(snow, &below(|_| H + 0.5));
    for (y, a) in [(182.0, 0.0), (206.0, 2.0), (238.0, 4.0)] {
        let fold = curve(|x| y + 3.0 * (x / 23.0 + a).sin());
        let mut band = fold.clone();
        band.extend(fold.iter().rev().map(|&(x, y)| (x, y + 1.5 + 1.2 * (x / 11.0).sin().abs())));
        pen.fill(shadow, &band);
    }

    // The frozen canal, running to the village.
    let (left, right) = (36.0, 168.0);
    let ice = mix(tint, (198, 216, 232), 0.55);
    pen.fill(ice, &wedge(V, left, right));
    let marks: Vec<(Point, Point)> = (0..40)
        .map(|_| {
            let d0: f64 = rng.range(0.05, 0.9);
            let d1 = (d0 + rng.range(0.05, 0.2)).min(1.0);
            let t = rng.range(0.08, 0.92);
            let bend = rng.range(-0.06, 0.06);
            let at = |d: f64, t: f64| (V.0 + (left + (right - left) * t - V.0) * d, H + d * (PAGE_HEIGHT - H));
            (at(d0, t), at(d1, t + bend))
        })
        .collect();
    pen.strokes(mix(ice, WHITE, 0.6), 0.3, &marks);
    // Snow banks along the canal.
    for (edge, outward) in [(left, -16.0), (right, 16.0)] {
        pen.fill(WHITE, &wedge(V, edge.min(edge + outward), edge.max(edge + outward)));
        pen.line(mix(ice, BLACK, 0.15), 0.5, &[V, (edge, PAGE_HEIGHT)]);
    }

    // A farmhouse with smoke from the chimney, and snowy pines.
    house(pen, (8.0, 204.0), 20.0, 11.0, (176, 96, 76), (92, 82, 82), true);
    pen.fill((130, 90, 80), &[(22.0, 190.0), (22.0, 185.0), (25.0, 185.0), (25.0, 191.5)]);
    let smoke: Vec<(Point, f64)> = (0..7).map(|k| {
        let k = f64::from(k);
        ((24.0 + 3.2 * k + 1.0 * (k * 1.3).sin(), 183.0 - 4.2 * k), 1.3 + 0.45 * k)
    }).collect();
    pen.circles(mix(tint, WHITE, 0.55), &smoke);
    for (x, y, h) in [(188.0, 196.0, 22.0), (200.0, 200.0, 18.0), (178.0, 204.0, 16.0)] {
        snowy_pine(pen, (x, y), h);
    }

    // Bare pollard willows with snow along both banks.
    let mut willows: Vec<(f64, f64)> = [0.12, 0.19, 0.29, 0.43, 0.63].iter().map(|&d| (d, left - 10.0)).collect();
    willows.extend([0.1, 0.16, 0.25, 0.37, 0.55, 0.8].iter().map(|&d| (d, right + 12.0)));
    willows.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (d, bx) in willows {
        let (x, y) = (V.0 + (bx - V.0) * d, H + d * (PAGE_HEIGHT - H));
        willow(pen, &mut rng, (x, y), (2.0 * d).min((y - TOP) / 16.0), false, true);
    }

    // Skaters on the ice.
    let coats: [Rgb; 5] = [(58, 70, 104), (160, 52, 52), (86, 108, 80), (110, 80, 120), (70, 66, 64)];
    let scarves: [Rgb; 4] = [(214, 60, 50), (238, 150, 40), (240, 200, 60), (70, 120, 190)];
    for (i, &(d, t, facing)) in [(0.12, 0.6, -1.0), (0.18, 0.35, 1.0), (0.27, 0.62, -1.0), (0.4, 0.4, 1.0), (0.55, 0.66, -1.0), (0.78, 0.34, 1.0)].iter().enumerate() {
        let x = V.0 + (left + (right - left) * t - V.0) * d;
        let y = H + d * (PAGE_HEIGHT - H);
        pen.fill(mix(ice, BLACK, 0.12), &ellipse((x, y), 6.0 * d + 0.5, 0.8 * d + 0.2));
        skater(pen, (x, y), 34.0 * d, facing, coats[i % coats.len()], scarves[i % scarves.len()]);
    }

    // Dry reeds sticking out of the snow in front, and falling snow.
    for (x, y) in [(6.0, 292.0), (22.0, 296.0), (188.0, 290.0), (204.0, 296.0), (176.0, 297.0)] {
        tuft(pen, &mut rng, (x, y), 14.0, &[(176, 150, 102), (150, 124, 86), (196, 176, 128)]);
    }
    let flakes: Vec<(Point, f64)> = (0..90).map(|_| ((rng.range(0.0, PAGE_WIDTH), rng.range(TOP + 2.0, PAGE_HEIGHT)), rng.range(0.35, 0.9))).collect();
    pen.circles(mix(tint, WHITE, 0.25), &flakes[..45]);
    pen.circles(WHITE, &flakes[45..]);
}

/// A pine under snow: dark tiers with white on top of each.
fn snowy_pine(pen: &mut Pen, (x, y): Point, height: f64) {
    pine(pen, (x, y), height, (70, 104, 88));
    let caps: Vec<Vec<Point>> = (0..3)
        .map(|k| {
            let k = f64::from(k);
            let bottom = y - height * (0.12 + 0.26 * k);
            let tip = bottom - height * (0.5 - 0.06 * k);
            let w = height * 0.42 * (1.0 - 0.27 * k) / 2.0;
            vec![(x, tip), (x + w * 0.55, bottom - (bottom - tip) * 0.42), (x + w * 0.1, bottom - (bottom - tip) * 0.5), (x - w * 0.35, bottom - (bottom - tip) * 0.38), (x - w * 0.55, bottom - (bottom - tip) * 0.45)]
        })
        .collect();
    pen.fill_all(WHITE, &caps);
}
