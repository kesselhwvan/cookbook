//! Soepen: an autumn forest with a path, mushrooms and falling leaves.

use super::prelude::*;

const AUTUMN: [Rgb; 5] = [(232, 122, 42), (204, 74, 44), (236, 180, 52), (208, 142, 58), (176, 104, 50)];

pub(super) fn forest(pen: &mut Pen, tint: Rgb) {
    let mut rng = Random(41);
    const H: f64 = 170.0;

    // Distant rows of trees, paler further away.
    for (k, color) in [(0.0, mix(tint, WHITE, 0.25)), (1.0, mix(tint, (214, 160, 104), 0.6))] {
        let base = H + 1.0;
        let mut circles = Vec::new();
        let mut x = -6.0;
        while x < PAGE_WIDTH + 6.0 {
            let r = rng.range(5.0, 9.0) - k;
            circles.push((x, base - rng.range(9.0, 15.0) + 4.0 * k, r));
            x += rng.range(4.5, 8.0);
        }
        // Thin trunks under the nearer row hint at a whole forest behind.
        if k > 0.0 {
            let trunks: Vec<(Point, Point)> = circles.iter().map(|&(x, y, _)| ((x, base + 1.0), (x, y))).collect();
            pen.strokes(mix(color, BARK, 0.35), 0.7, &trunks);
        }
        pen.fill(color, &below_fine(scallop(&circles, base), 0.5));
    }

    // The forest floor, darker towards the front.
    pen.fill((214, 178, 126), &below(|x| H + 0.6 * (x / 13.0).sin()));
    pen.fill((198, 152, 96), &below(|x| 206.0 + 2.5 * (x / 23.0).sin()));
    pen.fill((182, 132, 80), &below(|x| 248.0 + 3.0 * (x / 29.0 + 1.0).sin()));

    // A path that winds from the front into the forest.
    let centre = |y: f64| 106.0 + 20.0 * ((y - H) / 36.0).sin() * ((y - H) / 127.0);
    let half = |y: f64| 1.2 + (y - H) * 0.3;
    let edge = |side: f64| -> Vec<Point> {
        (0..=64).map(|i| H + 1.0 + (PAGE_HEIGHT - H) * f64::from(i) / 64.0).map(|y| (centre(y) + side * half(y), y)).collect()
    };
    let mut path = edge(-1.0);
    path.extend(edge(1.0).into_iter().rev());
    pen.fill((236, 212, 166), &path);

    // Fallen leaves on the ground, larger closer by.
    for _ in 0..100 {
        let y = rng.range(H + 4.0, PAGE_HEIGHT + 2.0);
        let d = (y - H) / (PAGE_HEIGHT - H);
        let color = mix(rng.pick(&AUTUMN), (198, 152, 96), 0.25 + 0.45 * (1.0 - d));
        let place = ((rng.range(0.0, PAGE_WIDTH), y), 1.2 + 3.4 * d, 0.5 + 1.4 * d, rng.range(0.0, PI));
        pen.stamps(color, Stamp::Leaf, &[place]);
    }

    // Trees in the middle distance, beside the path; the furthest first.
    let mut trees = Vec::new();
    while trees.len() < 17 {
        let y = rng.range(176.0, 222.0);
        let x = rng.range(8.0, PAGE_WIDTH - 8.0);
        if (x - centre(y)).abs() > half(y) + 7.0 {
            trees.push((x, y));
        }
    }
    trees.sort_by(|a, b| a.1.total_cmp(&b.1));
    for (x, y) in trees {
        let d = (y - H) / 52.0;
        let r = 7.0 + 9.0 * d;
        let height = (13.0 + 24.0 * d).min(y - TOP - 1.2 * r);
        let haze = 0.4 * (1.0 - d);
        trunk(pen, (x, y), height + r * 0.3, 1.4 + 2.2 * d, mix(BARK, (214, 178, 126), haze));
        let color = mix(rng.pick(&AUTUMN), mix(tint, WHITE, 0.3), haze);
        crown(pen, &mut rng, (x, y - height), r, color);
    }

    // Two large trees frame the view on the left and right.
    for (x, top, r, width, color) in [(13.0, 158.0, 22.0, 12.0, AUTUMN[1]), (198.0, 160.0, 21.0, 10.0, AUTUMN[0])] {
        trunk(pen, (x, PAGE_HEIGHT + 2.0), PAGE_HEIGHT + 2.0 - top, width, BARK);
        // Bark: a few darker grooves.
        for k in 0..4 {
            let dx = (f64::from(k) - 1.5) * width * 0.18;
            let groove: Vec<Point> = (0..=12)
                .map(|i| {
                    let y = top + 10.0 + (PAGE_HEIGHT - top - 10.0) * f64::from(i) / 12.0;
                    (x + dx * (1.0 + (y - top) / 300.0) + 0.5 * (y / 7.0 + f64::from(k)).sin(), y)
                })
                .collect();
            pen.line(mix(BARK, BLACK, 0.3), 0.5, &groove);
        }
        crown(pen, &mut rng, (x, top), r, color);
    }

    // Mushrooms by the path: fly agarics on the left, boletes on the right.
    for (x, y, size) in [(48.0, 284.0, 15.0), (61.0, 290.0, 10.0), (38.0, 292.0, 7.0)] {
        toadstool(pen, &mut rng, (x, y), size);
    }
    for (x, y, size) in [(166.0, 286.0, 11.0), (176.0, 291.0, 8.0)] {
        bolete(pen, (x, y), size);
    }
    for (x, y) in [(28.0, 293.0), (72.0, 296.0), (152.0, 295.0), (186.0, 296.0), (120.0, 297.0)] {
        tuft(pen, &mut rng, (x, y), 9.0, &[(136, 132, 66), (156, 120, 60), GRASS_DARK]);
    }

    // Leaves drifting down between the trees.
    for _ in 0..18 {
        let place = ((rng.range(36.0, 176.0), rng.range(TOP + 8.0, 215.0)), rng.range(2.6, 4.0), rng.range(1.2, 1.8), rng.range(0.0, PI));
        pen.stamps(rng.pick(&AUTUMN), Stamp::Leaf, &[place]);
    }
}

/// A fly agaric: red cap with white spots on a white stem.
fn toadstool(pen: &mut Pen, rng: &mut Random, (x, y): Point, size: f64) {
    let stem = (247, 240, 226);
    let cap_y = y - size * 0.62;
    pen.fill(stem, &[(x - size * 0.16, y), (x - size * 0.11, cap_y), (x + size * 0.11, cap_y), (x + size * 0.16, y)]);
    pen.fill(stem, &ellipse((x, y - size * 0.4), size * 0.15, size * 0.05));
    pen.fill(mix(stem, BLACK, 0.12), &ellipse((x, cap_y), size * 0.44, size * 0.07));
    let mut cap = arc((x, cap_y), size * 0.5, size * 0.4, PI, 2.0 * PI, 24);
    cap.push((x - size * 0.5, cap_y));
    pen.fill((214, 44, 38), &cap);
    let spots: Vec<(Point, f64)> = (0..7)
        .map(|_| {
            let a = rng.range(PI * 1.12, PI * 1.88);
            let r = rng.range(0.35, 0.85);
            ((x + size * 0.5 * r * a.cos(), cap_y + size * 0.4 * r * a.sin()), size * rng.range(0.035, 0.06))
        })
        .collect();
    pen.circles(WHITE, &spots);
}

/// A bolete (eekhoorntjesbrood): brown cap on a thick pale stem.
fn bolete(pen: &mut Pen, (x, y): Point, size: f64) {
    let cap_y = y - size * 0.6;
    pen.fill((226, 208, 172), &[(x - size * 0.22, y), (x - size * 0.16, cap_y), (x + size * 0.16, cap_y), (x + size * 0.22, y)]);
    let mut cap = arc((x, cap_y), size * 0.46, size * 0.34, PI, 2.0 * PI, 24);
    cap.push((x - size * 0.46, cap_y));
    pen.fill((140, 86, 50), &cap);
    pen.fill((172, 112, 66), &arc((x - size * 0.1, cap_y - size * 0.16), size * 0.18, size * 0.08, 0.0, 2.0 * PI, 16));
}
