//! The landscapes in the lower half of the chapter opening pages, in the
//! same soft style as the dunes on the front page. Each chapter has its own
//! scene, in the tone of its chapter colour; a chapter without one gets
//! rolling hills.
//!
//! Nothing is drawn above `TOP`, so the chapter number and title above the
//! landscape stay on plain white.

use super::draw::{Pen, Point, Random, Rgb, Stamp, add_stamps, arc, below, below_fine, curve, ellipse, mix, scallop, underlay};
use super::{PAGE_HEIGHT, PAGE_WIDTH};
use anyhow::Result;
use std::f64::consts::PI;

/// Strength of the colours, as on the front page: 0 is white, 1 full colour.
const STRENGTH: f64 = 0.75;
/// The highest point any scene reaches, in mm from the top of the page.
const TOP: f64 = 125.0;

const WHITE: Rgb = (255, 255, 255);
const BLACK: Rgb = (30, 25, 20);
const GRASS: Rgb = (112, 150, 84);
const GRASS_DARK: Rgb = (84, 122, 70);
const BARK: Rgb = (96, 72, 56);

/// Draws the scene of each chapter on its opening page: `(page, folder
/// name, chapter colour)`, pages counted from 1.
pub(super) fn add(doc: &mut lopdf::Document, chapters: &[(usize, String, Rgb)]) -> Result<()> {
    let stamps = add_stamps(doc);
    for (page, slug, tint) in chapters {
        let mut pen = Pen::new(Some(STRENGTH));
        match slug.as_str() {
            "lunch" => tulips(&mut pen, *tint),
            "soepen" => forest(&mut pen, *tint),
            "dranken" => waterfall(&mut pen, *tint),
            _ => hills(&mut pen, *tint),
        }
        underlay(doc, *page as u32, pen.finish(), &[], &stamps)?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Shared parts

/// A tree trunk from `base` up to `height` mm, `width` mm wide at the foot.
fn trunk(pen: &mut Pen, (x, y): Point, height: f64, width: f64, color: Rgb) {
    let top = y - height;
    pen.fill(color, &[(x - width / 2.0, y), (x - width * 0.3, top), (x + width * 0.3, top), (x + width / 2.0, y)]);
}

/// A leafy crown of overlapping circles around `centre` with radius `r`:
/// shadow at the lower right, the colour itself, light at the upper left.
fn crown(pen: &mut Pen, rng: &mut Random, (cx, cy): Point, r: f64, color: Rgb) {
    let dark = mix(color, BLACK, 0.22);
    let light = mix(color, (255, 250, 225), 0.35);
    let lobes = |rng: &mut Random, n: usize, dx: (f64, f64), dy: (f64, f64), size: (f64, f64)| -> Vec<(Point, f64)> {
        (0..n)
            .map(|_| {
                let c = (cx + rng.range(dx.0, dx.1) * r, cy + rng.range(dy.0, dy.1) * r);
                (c, r * rng.range(size.0, size.1))
            })
            .collect()
    };
    let shadow = lobes(rng, 5, (-0.45, 0.6), (0.0, 0.45), (0.42, 0.6));
    let body = lobes(rng, 6, (-0.55, 0.5), (-0.5, 0.25), (0.4, 0.58));
    let shine = lobes(rng, 3, (-0.5, 0.05), (-0.55, -0.15), (0.18, 0.3));
    pen.circles(dark, &shadow);
    pen.circles(color, &body);
    pen.circles(light, &shine);
}

/// A pine tree: stacked triangles, `height` mm tall, standing on `base`.
fn pine(pen: &mut Pen, (x, y): Point, height: f64, color: Rgb) {
    let width = height * 0.42;
    pen.fill(mix(BARK, color, 0.3), &[(x - 0.5, y), (x - 0.4, y - height * 0.2), (x + 0.4, y - height * 0.2), (x + 0.5, y)]);
    let tiers: Vec<Vec<Point>> = (0..3)
        .map(|k| {
            let k = f64::from(k);
            let bottom = y - height * (0.12 + 0.26 * k);
            let w = width * (1.0 - 0.27 * k) / 2.0;
            vec![(x - w, bottom), (x, bottom - height * (0.5 - 0.06 * k)), (x + w, bottom)]
        })
        .collect();
    pen.fill_all(color, &tiers);
}

/// A tuft of grass blades growing from `(x, y)`, bent by the wind.
fn tuft(pen: &mut Pen, rng: &mut Random, (x, y): Point, size: f64, colors: &[Rgb]) {
    let wind = rng.range(-0.2, 0.35);
    for _ in 0..(rng.range(6.0, 11.0) as usize) {
        let length = rng.range(0.5, 1.0) * size;
        let lean = rng.range(-0.55, 0.55) + wind;
        let base = (x + rng.range(-0.15, 0.15) * size, y);
        let blade: Vec<Point> = (0..=5)
            .map(|i| {
                let t = f64::from(i) / 5.0;
                (base.0 + length * (lean * t + 0.3 * wind * t * t), base.1 - length * t * (1.0 - 0.15 * t))
            })
            .collect();
        pen.line(rng.pick(colors), 0.06 * size + 0.08, &blade);
    }
}

/// A soft cloud of overlapping circles around `centre`, `width` mm wide.
fn cloud(pen: &mut Pen, rng: &mut Random, (cx, cy): Point, width: f64, color: Rgb) {
    let puffs: Vec<(Point, f64)> = (0..9)
        .map(|i| {
            let t = f64::from(i) / 8.0 - 0.5;
            let r = width * (0.16 - 0.2 * t * t) * rng.range(0.85, 1.15);
            ((cx + t * width * 0.8, cy - r * 0.4 + rng.range(-0.5, 0.5)), r)
        })
        .collect();
    pen.circles(color, &puffs);
    // A flat underside.
    pen.fill(color, &[(cx - width * 0.42, cy), (cx + width * 0.42, cy), (cx + width * 0.42, cy - 1.5), (cx - width * 0.42, cy - 1.5)]);
}

/// A boulder: a rounded, slightly faceted shape with light on its upper
/// left, shade below and a cap of moss.
fn boulder(pen: &mut Pen, rng: &mut Random, (cx, cy): Point, rx: f64, ry: f64, color: Rgb, moss: bool) {
    let n = 16;
    let jitter: Vec<f64> = (0..n).map(|_| rng.range(0.9, 1.08)).collect();
    let shape = |scale: f64, dx: f64, dy: f64| -> Vec<Point> {
        (0..n)
            .map(|i| {
                let a = 2.0 * PI * i as f64 / n as f64;
                // Flatter at the bottom, where it rests on the ground.
                let sy = if a.sin() > 0.0 { 0.75 } else { 1.0 };
                (cx + dx + rx * scale * jitter[i] * a.cos(), cy + dy + ry * scale * sy * jitter[i] * a.sin())
            })
            .collect()
    };
    pen.fill(mix(color, BLACK, 0.25), &shape(1.0, 0.0, 0.0));
    pen.fill(color, &shape(0.9, -rx * 0.06, -ry * 0.1));
    pen.fill(mix(color, WHITE, 0.3), &shape(0.5, -rx * 0.3, -ry * 0.4));
    if moss {
        let cap: Vec<Point> = arc((cx - rx * 0.1, cy - ry * 0.55), rx * 0.62, ry * 0.42, PI * 1.05, PI * 1.95, 14);
        pen.fill(mix(GRASS, color, 0.15), &cap);
    }
}

// ---------------------------------------------------------------------------
// Soepen: an autumn forest with a path, mushrooms and falling leaves.

const AUTUMN: [Rgb; 5] = [(232, 122, 42), (204, 74, 44), (236, 180, 52), (208, 142, 58), (176, 104, 50)];

fn forest(pen: &mut Pen, tint: Rgb) {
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

// ---------------------------------------------------------------------------
// Dranken: a waterfall between rocks, falling into a clear pool.

/// Where the rock wall meets the pool.
fn bottom_of_rock() -> f64 {
    246.0
}

fn waterfall(pen: &mut Pen, tint: Rgb) {
    let mut rng = Random(29);
    const H: f64 = 168.0;
    let rock = (156, 146, 134);
    let deep = mix(tint, (40, 112, 128), 0.5);
    let fall = mix(tint, WHITE, 0.35);
    let foam = (250, 253, 253);

    // Mountains in the distance, with snow on the highest peaks.
    let peaks = [(-10.0, 152.0), (28.0, 138.0), (60.0, 150.0), (100.0, 131.0), (140.0, 149.0), (178.0, 136.0), (220.0, 152.0)];
    let mut ridge: Vec<Point> = peaks.to_vec();
    ridge.extend([(220.0, H), (-10.0, H)]);
    pen.fill((190, 206, 218), &ridge);
    for &(px, py) in &peaks[1..6] {
        if py < 140.0 {
            let snow = 5.0;
            pen.fill(WHITE, &[(px, py), (px + snow * 1.1, py + snow), (px + 2.0, py + snow * 0.7), (px - 1.5, py + snow * 1.1), (px - snow, py + snow * 0.8)]);
        }
    }
    // Wooded hills in front of them.
    let hill = |x: f64| 157.0 + 4.0 * (x / 19.0).sin() + 2.5 * (x / 7.0).cos();
    pen.fill((146, 176, 150), &below(hill));
    let mut x = 2.0;
    while x < PAGE_WIDTH {
        pine(pen, (x, hill(x) + 3.0), rng.range(6.0, 10.0), (92, 132, 104));
        x += rng.range(3.0, 6.0);
    }

    // The rock wall, with a gap in the middle where the water falls.
    let lip = 157.0;
    let top = |x: f64| {
        let side = (((x - 105.0).abs() - 16.0) / 30.0).clamp(0.0, 1.0);
        lip - 12.0 * side * side * (3.0 - 2.0 * side) + 1.6 * (x / 5.0).sin() * side
    };
    pen.fill(rock, &below_fine(top, 1.0));
    // Layers of rock with jagged edges, alternating in tone; each with a
    // light upper rim and a dark line of shade above it.
    let mut base = 163.0;
    let mut rims = Vec::new();
    for row in 0..9 {
        let phase = rng.range(0.0, 6.0);
        let tilt = rng.range(-0.025, 0.025);
        let jag: Vec<f64> = (0..=72).map(|_| rng.range(-1.3, 1.3)).collect();
        // Right of the water the layers have slipped down a little.
        let edge = |x: f64| {
            let fault = if x > 105.0 { 3.5 } else { 0.0 };
            (base + fault + tilt * (x - 105.0) + 2.2 * (x / 14.0 + phase).sin() + jag[((x / 3.0) as usize).min(72)])
                .max(top(x) + 2.0)
        };
        let tone = if row % 2 == 0 { mix(rock, WHITE, 0.12) } else { mix(rock, BLACK, 0.05) };
        pen.fill(tone, &below_fine(edge, 3.0));
        let rim: Vec<Point> = (0..=70).map(|i| f64::from(i) * 3.0).map(|x| (x, edge(x) + 0.5)).collect();
        pen.line(mix(rock, WHITE, 0.4), 0.5, &rim);
        let shade: Vec<Point> = rim.iter().map(|&(x, y)| (x, y - 1.0)).collect();
        pen.line(mix(rock, BLACK, 0.3), 0.45, &shade);
        rims.extend(rim.into_iter().filter(|p| p.1 > top(p.0) + 6.0 && p.1 < 238.0));
        base += rng.range(8.0, 12.5);
    }
    // The gorge around the water lies in shade.
    for side in [-1.0, 1.0] {
        let mut gorge: Vec<Point> = (0..=12)
            .map(|i| {
                let y = lip + (bottom_of_rock() - lip) * f64::from(i) / 12.0;
                (105.0 + side * (16.0 + 7.0 * (f64::from(i) * 1.7).sin().abs() + f64::from(i) * 0.8), y)
            })
            .collect();
        gorge.extend([(105.0 + side * 12.0, bottom_of_rock()), (105.0 + side * 12.0, lip)]);
        pen.fill(mix(rock, BLACK, 0.2), &gorge);
    }
    // Cracks running down the rock.
    for _ in 0..16 {
        let mut x = rng.range(0.0, PAGE_WIDTH);
        if (x - 105.0).abs() < 26.0 {
            continue;
        }
        let mut y = rng.range(top(x) + 4.0, 230.0);
        let mut crack = vec![(x, y)];
        for _ in 0..(rng.range(3.0, 6.0) as usize) {
            x += rng.range(-1.6, 1.6);
            y += rng.range(2.5, 5.0);
            crack.push((x, y));
        }
        pen.line(mix(rock, BLACK, 0.35), 0.4, &crack);
    }
    // Moss and small plants on some of the ledges.
    for _ in 0..14 {
        let (x, y) = rims[(rng.range(0.0, rims.len() as f64) as usize).min(rims.len() - 1)];
        if (x - 105.0).abs() > 26.0 {
            let r = rng.range(1.3, 2.4);
            crown(pen, &mut rng, (x, y - 0.8), r, mix(GRASS, rock, 0.2));
        }
    }
    // Grass along the top edge of the rocks.
    pen.line(mix(GRASS, tint, 0.15), 1.4, &curve(|x| top(x) + 0.5).into_iter().filter(|p| (p.0 - 105.0).abs() > 16.0).collect::<Vec<_>>());
    // Plants and pines along the top of the rocks.
    for _ in 0..22 {
        let x = rng.range(0.0, PAGE_WIDTH);
        if (x - 105.0).abs() > 20.0 {
            let r = rng.range(2.5, 5.0);
            crown(pen, &mut rng, (x, top(x) + r * 0.4), r, mix(GRASS, tint, 0.15));
        }
    }
    for (x, height) in [(22.0, 20.0_f64), (31.0, 15.0), (172.0, 22.0), (184.0, 16.0), (64.0, 12.0)] {
        pine(pen, (x, top(x) + 2.0), height.min(top(x) + 2.0 - TOP), (64, 106, 82));
    }

    // The waterfall: a sheet of water that widens as it falls, with streaks.
    let left = |y: f64| 90.0 - (y - lip) * 0.07;
    let right = |y: f64| 120.0 + (y - lip) * 0.07;
    let bottom = 244.0;
    let mut sheet: Vec<Point> = (0..=10).map(|i| f64::from(i) / 10.0).map(|t| (left(lip) + 30.0 * t, lip - 1.2 * (PI * t).sin())).collect();
    sheet.extend([(right(bottom), bottom), (left(bottom), bottom)]);
    pen.fill(fall, &sheet);
    for _ in 0..56 {
        let y0 = rng.range(lip, bottom - 12.0);
        let y1 = (y0 + rng.range(10.0, 45.0)).min(bottom);
        let t = rng.range(0.04, 0.96);
        let color = if rng.chance(0.65) { foam } else { mix(tint, deep, 0.25) };
        let width = rng.range(0.25, 0.85);
        let streak: Vec<Point> = (0..=8)
            .map(|i| {
                let y = y0 + (y1 - y0) * f64::from(i) / 8.0;
                (left(y) + (right(y) - left(y)) * t + 0.35 * (y / 3.0 + t * 9.0).sin(), y)
            })
            .collect();
        pen.line(color, width, &streak);
    }
    pen.line(foam, 1.0, &(0..=10).map(|i| f64::from(i) / 10.0).map(|t| (left(lip) + 30.0 * t, lip - 1.2 * (PI * t).sin() + 0.6)).collect::<Vec<_>>());
    // A thin second stream on the right.
    let thin = |y: f64| 153.0 + (y - 170.0) * 0.03;
    pen.fill(fall, &[(thin(top(153.0)) - 1.4, top(153.0) + 1.0), (thin(top(153.0)) + 1.4, top(153.0) + 1.0), (thin(bottom) + 2.4, bottom), (thin(bottom) - 2.4, bottom)]);
    for k in 0..3 {
        let dx = (f64::from(k) - 1.0) * 0.8;
        pen.line(foam, 0.35, &[(thin(top(153.0)) + dx, top(153.0) + 3.0), (thin(bottom) + dx * 1.6, bottom)]);
    }

    // The pool: deep in the middle, lighter towards the front.
    pen.fill(deep, &below(|x| bottom - 2.0 + 1.5 * (x / 9.0).sin()));
    pen.fill(mix(tint, deep, 0.3), &below(|x| 262.0 + 2.0 * (x / 15.0).sin()));
    // Ripples spreading from where the water lands.
    for k in 1..7 {
        let k = f64::from(k);
        for (a0, a1) in [(0.15, 0.9), (1.15, 1.95), (2.2, 2.95)] {
            pen.line(foam, 0.35, &arc((105.0, bottom + 2.0), 13.0 * k, 2.6 * k, a0, a1, 12));
        }
    }
    // Spray and mist at the foot of the fall.
    for color in [mix(fall, WHITE, 0.5), foam] {
        let mist: Vec<(Point, f64)> = (0..22)
            .map(|_| {
                let t = rng.range(-1.0, 1.0);
                ((105.0 + 28.0 * t, bottom - rng.range(-2.0, 7.0) * (1.0 - 0.5 * t.abs())), rng.range(1.8, 5.0) * (1.0 - 0.4 * t.abs()))
            })
            .collect();
        pen.circles(color, &mist);
    }

    // Boulders in and around the water, with grass and ferns.
    let front = (146, 136, 124);
    boulder(pen, &mut rng, (80.0, 253.0), 7.0, 4.0, front, false);
    boulder(pen, &mut rng, (133.0, 251.0), 8.0, 4.5, front, false);
    boulder(pen, &mut rng, (20.0, 272.0), 30.0, 20.0, front, true);
    boulder(pen, &mut rng, (54.0, 288.0), 17.0, 11.0, front, true);
    boulder(pen, &mut rng, (190.0, 268.0), 30.0, 21.0, front, true);
    boulder(pen, &mut rng, (158.0, 290.0), 15.0, 10.0, front, false);
    for (x, y, size) in [(8.0, 255.0, 9.0), (34.0, 256.0, 8.0), (60.0, 279.0, 7.0), (176.0, 250.0, 9.0), (203.0, 250.0, 8.0), (150.0, 283.0, 6.0)] {
        tuft(pen, &mut rng, (x, y), size, &[GRASS, GRASS_DARK, (138, 168, 96)]);
    }
}

// ---------------------------------------------------------------------------
// Lunch: tulip fields in stripes up to the horizon, with a ditch and a farm.

fn tulips(pen: &mut Pen, tint: Rgb) {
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

// ---------------------------------------------------------------------------
// Any other chapter: rolling hills with trees, in the chapter's colour.

fn hills(pen: &mut Pen, tint: Rgb) {
    let mut rng = Random(5);
    const H: f64 = 166.0;
    let sun = mix(tint, (250, 190, 90), 0.45);
    pen.circles(sun, &[((152.0, 150.0), 13.0)]);
    let greens: [Rgb; 4] = [(206, 224, 180), (176, 208, 150), (146, 188, 124), (120, 166, 104)];
    let layers: [fn(f64) -> f64; 4] = [
        |x| H + 4.0 * (x / 23.0).sin() + 3.0 * (x / 9.0 + 1.0).sin(),
        |x| H + 16.0 + 7.0 * (x / 31.0 + 2.0).sin() + 2.0 * (x / 11.0).sin(),
        |x| H + 38.0 + 9.0 * (x / 37.0 + 4.0).sin() + 2.5 * (x / 13.0).cos(),
        |x| H + 68.0 + 10.0 * (x / 43.0 + 1.0).sin() + 3.0 * (x / 17.0).cos(),
    ];
    for (k, (layer, green)) in layers.iter().zip(greens).enumerate() {
        pen.fill(mix(green, tint, 0.3), &below(layer));
        // Trees and hedges along the crest of each hill.
        let scale = 0.5 + 0.35 * k as f64;
        let mut x = rng.range(0.0, 20.0);
        while x < PAGE_WIDTH {
            let r = rng.range(2.5, 4.5) * scale;
            let foot = layer(x) + 1.5;
            let top = foot - 2.2 * r;
            if top > TOP {
                trunk(pen, (x, foot), r * 1.4, r * 0.35, mix(BARK, green, 0.3));
                crown(pen, &mut rng, (x, foot - r * 1.4), r, mix(mix(greens[3], tint, 0.25), BLACK, 0.1));
            }
            x += rng.range(14.0, 34.0) / scale;
        }
    }
    // Flowers and grass at the front.
    let flowers: Vec<(Point, f64)> = (0..60)
        .map(|_| ((rng.range(0.0, PAGE_WIDTH), rng.range(262.0, PAGE_HEIGHT)), rng.range(0.6, 1.2)))
        .collect();
    pen.circles(mix(tint, BLACK, 0.15), &flowers);
    for _ in 0..12 {
        let at = (rng.range(0.0, PAGE_WIDTH), rng.range(275.0, PAGE_HEIGHT + 2.0));
        tuft(pen, &mut rng, at, 8.0, &[GRASS, GRASS_DARK]);
    }
}
