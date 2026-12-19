//! Soepen: an autumn forest on a rainy day, the sun half hidden behind the
//! clouds. A path swerves between tall trees under a closed canopy; a fox stands on the path, a squirrel climbs a tree, and
//! there are mushrooms everywhere.

use super::prelude::*;

const AUTUMN: [Rgb; 5] = [(232, 122, 42), (204, 74, 44), (236, 180, 52), (208, 142, 58), (176, 104, 50)];

pub(super) fn forest(pen: &mut Pen, tint: Rgb) {
    let mut rng = Random(41);
    const H: f64 = 176.0;
    let litter = (196, 150, 96);
    let bark = (104, 90, 80);

    // An autumn sky: the sun half hidden behind grey clouds.
    pen.circles(mix((250, 220, 130), WHITE, 0.45), &[((140.0, 136.0), 13.0)]);
    pen.circles((250, 208, 110), &[((140.0, 136.0), 8.5)]);
    for (at, width, shade) in [((120.0, 141.0), 46.0, 0.0), ((160.0, 137.0), 38.0, 0.06), ((52.0, 139.0), 34.0, 0.03)] {
        cloud(pen, &mut rng, at, width, mix((206, 210, 218), BLACK, shade));
    }

    // The far forest: a pale mass of crowns with thin trunks below.
    let mut circles = Vec::new();
    let mut x = -6.0;
    while x < PAGE_WIDTH + 6.0 {
        let r = rng.range(6.0, 10.0);
        circles.push((x, H - rng.range(15.0, 21.0), r));
        x += rng.range(4.0, 7.0);
    }
    let far = mix(tint, (226, 196, 160), 0.5);
    pen.fill(far, &below_fine(scallop(&circles, H), 0.5));
    let trunks: Vec<(Point, Point)> = (0..40).map(|_| {
        let x = rng.range(0.0, PAGE_WIDTH);
        ((x, H + 1.0), (x, H - rng.range(12.0, 20.0)))
    }).collect();
    pen.strokes(mix(far, bark, 0.3), 0.8, &trunks);

    // The forest floor, covered in leaves, darker towards the front.
    pen.fill(mix(litter, WHITE, 0.15), &below(|x| H + 0.6 * (x / 13.0).sin()));
    pen.fill(litter, &below(|x| 214.0 + 2.5 * (x / 23.0).sin()));
    pen.fill(mix(litter, BLACK, 0.08), &below(|x| 252.0 + 3.0 * (x / 29.0 + 1.0).sin()));

    // A path from the front that swerves to the right and then disappears
    // between the trees.
    const END: f64 = H + 14.0;
    let along = |t: f64| {
        let x = 128.0 * (1.0 - t).powi(2) + 2.0 * 182.0 * t * (1.0 - t) + 92.0 * t * t;
        (x, END + (PAGE_HEIGHT + 2.0 - END) * t)
    };
    let half = |t: f64| 1.5 + 32.0 * t.powf(1.4);
    let edge = |side: f64| -> Vec<Point> {
        (0..=64).map(|i| f64::from(i) / 64.0).map(|t| (along(t).0 + side * half(t), along(t).1)).collect()
    };
    let mut path = edge(-1.0);
    path.extend(edge(1.0).into_iter().rev());
    pen.fill((232, 206, 160), &path);
    let on_path = |x: f64, y: f64, margin: f64| {
        let t = ((y - END) / (PAGE_HEIGHT + 2.0 - END)).clamp(0.0, 1.0);
        y > END - 2.0 && (x - along(t).0).abs() < half(t) + margin
    };

    // Leaves on the ground, larger closer by.
    for _ in 0..160 {
        let y = rng.range(H + 2.0, PAGE_HEIGHT + 2.0);
        let d = (y - H) / (PAGE_HEIGHT - H);
        let color = mix(rng.pick(&AUTUMN), litter, 0.2 + 0.45 * (1.0 - d));
        let place = ((rng.range(0.0, PAGE_WIDTH), y), 1.0 + 3.2 * d, 0.5 + 1.4 * d, rng.range(0.0, PI));
        pen.stamps(color, Stamp::Leaf, &[place]);
    }

    // The forest itself: tall trunks under a closed canopy, the furthest
    // first, standing beside the path.
    let mut trees = Vec::new();
    while trees.len() < 26 {
        let y = rng.range(H + 1.0, H + 34.0);
        let x = rng.range(-6.0, PAGE_WIDTH + 6.0);
        if !on_path(x, y, 4.0) {
            trees.push((x, y));
        }
    }
    trees.sort_by(|a, b| a.1.total_cmp(&b.1));
    for (x, y) in trees {
        let d = (y - H) / 34.0;
        let r = 8.0 + 7.0 * d;
        let top = rng.range(150.0, 162.0).max(TOP + 16.0 + 1.25 * r);
        let haze = 0.45 * (1.0 - d);
        let wood = mix(bark, far, haze);
        let width = 1.4 + 3.2 * d;
        trunk(pen, (x, y), y - top, width, wood);
        pen.fill(mix(wood, BLACK, 0.2), &[(x + width * 0.1, y), (x + width * 0.05, top), (x + width * 0.3, top), (x + width * 0.5, y)]);
        let color = mix(rng.pick(&AUTUMN), far, haze);
        crown(pen, &mut rng, (x, top), r, color);
        // Low bushes and bracken at the foot of the nearer trees.
        if d > 0.3 && rng.chance(0.6) {
            let r = 2.0 + 2.5 * d;
            let at = (x + rng.range(-4.0, 4.0), y - r * 0.4);
            crown(pen, &mut rng, at, r, mix((176, 112, 52), litter, 0.3));
        }
    }
    // A bush where the path disappears.
    crown(pen, &mut rng, (along(0.02).0 - 3.0, END - 1.0), 4.0, mix((168, 104, 50), far, 0.2));

    // Two large trees frame the view, with a squirrel on the left one.
    for (x, top, r, width, color) in [(11.0, 160.0, 20.0, 14.0, AUTUMN[1]), (199.0, 162.0, 19.0, 12.0, AUTUMN[0])] {
        trunk(pen, (x, PAGE_HEIGHT + 2.0), PAGE_HEIGHT + 2.0 - top, width, bark);
        for k in 0..4 {
            let dx = (f64::from(k) - 1.5) * width * 0.18;
            let groove: Vec<Point> = (0..=12)
                .map(|i| {
                    let y = top + 10.0 + (PAGE_HEIGHT - top - 10.0) * f64::from(i) / 12.0;
                    (x + dx * (1.0 + (y - top) / 300.0) + 0.5 * (y / 7.0 + f64::from(k)).sin(), y)
                })
                .collect();
            pen.line(mix(bark, BLACK, 0.3), 0.5, &groove);
        }
        crown(pen, &mut rng, (x, top), r, color);
    }
    squirrel(pen, (14.0, 226.0), 13.0);

    // A fox on the path, and mushrooms all around.
    fox(pen, (74.0, 268.0), 20.0, 1.0);
    for (x, y, size) in [(40.0, 284.0, 15.0), (53.0, 290.0, 10.0), (30.0, 292.0, 7.0), (164.0, 232.0, 7.0), (171.0, 236.0, 5.0), (58.0, 228.0, 6.0)] {
        toadstool(pen, &mut rng, (x, y), size);
    }
    for (x, y, size) in [(162.0, 286.0, 11.0), (172.0, 292.0, 8.0), (150.0, 294.0, 6.0), (44.0, 246.0, 7.0), (190.0, 262.0, 8.0)] {
        bolete(pen, (x, y), size);
    }
    for (x, y) in [(24.0, 294.0), (66.0, 296.0), (146.0, 296.0), (184.0, 296.0), (120.0, 297.0), (36.0, 250.0), (180.0, 240.0)] {
        tuft(pen, &mut rng, (x, y), 9.0, &[(136, 132, 66), (156, 120, 60), GRASS_DARK]);
    }

    // Rain falling from the clouds, slanting in the wind.
    let rain: Vec<(Point, Point)> = (0..120)
        .map(|_| {
            let (x, y) = (rng.range(80.0, 200.0), rng.range(144.0, 236.0));
            let length = rng.range(3.0, 6.0);
            ((x, y), (x - length * 0.3, y + length))
        })
        .collect();
    pen.strokes((170, 190, 214), 0.25, &rain);

    // Leaves drifting down between the trees.
    for _ in 0..18 {
        let place = ((rng.range(36.0, 176.0), rng.range(160.0, 230.0)), rng.range(2.6, 4.0), rng.range(1.2, 1.8), rng.range(0.0, PI));
        pen.stamps(rng.pick(&AUTUMN), Stamp::Leaf, &[place]);
    }
}

/// A red fox standing, `s` mm long, facing right if `facing` is positive.
fn fox(pen: &mut Pen, (x, y): Point, s: f64, facing: f64) {
    let (fur, dark, white) = ((212, 104, 40), (62, 44, 36), (248, 240, 228));
    let f = facing;
    pen.fill(mix((196, 150, 96), BLACK, 0.2), &ellipse((x, y + 0.02 * s), 0.5 * s, 0.05 * s));
    // The bushy tail, with a white tip.
    pen.stamps(fur, Stamp::Leaf, &[((x - f * 0.55 * s, y - 0.3 * s), 0.6 * s, 0.22 * s, f * 0.35)]);
    pen.stamps(white, Stamp::Leaf, &[((x - f * 0.8 * s, y - 0.21 * s), 0.16 * s, 0.1 * s, f * 0.35)]);
    let legs: Vec<(Point, Point)> = [-0.25, -0.15, 0.17, 0.27].iter().map(|&dx| ((x + f * dx * s, y - 0.25 * s), (x + f * dx * s, y))).collect();
    pen.strokes(dark, 0.06 * s, &legs);
    pen.fill(fur, &ellipse((x, y - 0.33 * s), 0.34 * s, 0.13 * s));
    pen.fill(white, &ellipse((x + f * 0.24 * s, y - 0.28 * s), 0.1 * s, 0.07 * s));
    // Head with a pointed snout and ears.
    let head = (x + f * 0.4 * s, y - 0.46 * s);
    pen.fill(fur, &[(head.0 - f * 0.1 * s, head.1 - 0.08 * s), (head.0 + f * 0.24 * s, head.1 + 0.03 * s), (head.0 - f * 0.06 * s, head.1 + 0.1 * s)]);
    pen.fill(white, &[(head.0 + f * 0.04 * s, head.1 + 0.04 * s), (head.0 + f * 0.24 * s, head.1 + 0.03 * s), (head.0 - f * 0.02 * s, head.1 + 0.1 * s)]);
    pen.circles(dark, &[((head.0 + f * 0.24 * s, head.1 + 0.03 * s), 0.025 * s)]);
    for dx in [-0.08, 0.02] {
        pen.fill(fur, &[(head.0 + f * (dx - 0.04) * s, head.1 - 0.05 * s), (head.0 + f * dx * s, head.1 - 0.2 * s), (head.0 + f * (dx + 0.05) * s, head.1 - 0.05 * s)]);
    }
    pen.circles(dark, &[((head.0 + f * 0.06 * s, head.1 - 0.01 * s), 0.02 * s)]);
}

/// A red squirrel clinging to a tree trunk, `s` mm long, head up.
fn squirrel(pen: &mut Pen, (x, y): Point, s: f64) {
    let fur = (214, 104, 44);
    // The tail curls up behind the back.
    pen.stamps(fur, Stamp::Leaf, &[((x - 0.35 * s, y - 0.05 * s), 0.8 * s, 0.32 * s, -1.2)]);
    pen.fill(fur, &ellipse((x, y), 0.18 * s, 0.32 * s));
    pen.fill((236, 200, 160), &ellipse((x + 0.07 * s, y + 0.02 * s), 0.07 * s, 0.2 * s));
    pen.circles(fur, &[((x + 0.04 * s, y - 0.38 * s), 0.14 * s)]);
    pen.fill(fur, &[(x - 0.02 * s, y - 0.46 * s), (x + 0.02 * s, y - 0.62 * s), (x + 0.08 * s, y - 0.48 * s)]);
    pen.circles((40, 30, 26), &[((x + 0.1 * s, y - 0.4 * s), 0.025 * s)]);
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
