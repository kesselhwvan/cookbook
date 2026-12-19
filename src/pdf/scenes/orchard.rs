//! Basisrecepten: an orchard in autumn. Rows of apple trees in yellow, orange
//! and red run towards the hills, sheep graze between them, and leaves
//! drift on the wind and cover the ground.

use super::prelude::*;

pub(super) fn orchard(pen: &mut Pen, tint: Rgb) {
    let mut rng = Random(31);
    const H: f64 = 166.0;
    const V: Point = (105.0, H);
    let blossom: [Rgb; 4] = [(222, 150, 62), (196, 104, 56), (230, 186, 76), (170, 158, 74)];

    for (at, width) in [((44.0, 140.0), 30.0), ((168.0, 134.0), 36.0)] {
        cloud(pen, &mut rng, at, width, mix(tint, WHITE, 0.6));
    }

    // Hills in the distance.
    let hill = |x: f64| H - 6.0 - 4.0 * (x / 27.0 + 1.0).sin() - 2.0 * (x / 11.0).sin();
    pen.fill((198, 222, 178), &below(hill));

    // The orchard floor, mown in stripes along the rows.
    let grass = mix((182, 198, 124), tint, 0.08);
    pen.fill(grass, &below(|_| H));
    let mut bx = -1500.0;
    let mut light = true;
    while bx < 1700.0 {
        pen.fill(mix(grass, if light { WHITE } else { BLACK }, if light { 0.1 } else { 0.04 }), &wedge(V, bx, bx + 75.0));
        bx += 75.0;
        light = !light;
    }

    // Rows of trees, the furthest first.
    let depths = [0.05, 0.075, 0.11, 0.16, 0.23, 0.33, 0.47, 0.67, 0.95];
    let mut trees: Vec<(f64, f64)> = Vec::new();
    for row in [-420.0, -150.0, 30.0, 180.0, 360.0, 630.0] {
        for &d in &depths {
            let x = V.0 + (row - V.0) * d;
            if (-25.0..PAGE_WIDTH + 25.0).contains(&x) {
                trees.push((x, d));
            }
        }
    }
    trees.sort_by(|a, b| a.1.total_cmp(&b.1));
    for (x, d) in trees {
        let y = H + d * (PAGE_HEIGHT - H);
        let r = 1.4 + 20.0 * d;
        let height = 1.2 + 13.0 * d;
        pen.fill(mix(grass, BLACK, 0.18), &ellipse((x, y + 0.2), r * 0.9, r * 0.14));
        let color = rng.pick(&blossom);
        fruit_tree(pen, &mut rng, (x, y), height, r, color, d > 0.2);
        // Leaves and a few apples fallen in the grass.
        if d > 0.2 {
            for _ in 0..(6.0 + 18.0 * d) as usize {
                let at = (x + rng.range(-1.4, 1.4) * r, y + rng.range(-0.1, 0.3) * r);
                let color = rng.pick(&blossom);
                pen.stamps(color, Stamp::Leaf, &[(at, 0.8 + 1.6 * d, 0.5 + 0.9 * d, rng.range(0.0, PI))]);
            }
            let apples: Vec<(Point, f64)> = (0..2).map(|_| ((x + rng.range(-0.9, 0.9) * r, y + rng.range(0.0, 0.2) * r), 0.3 + 0.6 * d)).collect();
            pen.circles((200, 50, 40), &apples);
        }
    }

    // Sheep grazing in the aisle between the rows.
    for (x, y, s, facing) in [(98.0, 226.0, 13.0, 1.0), (124.0, 246.0, 17.0, -1.0), (90.0, 278.0, 22.0, 1.0)] {
        sheep(pen, &mut rng, (x, y), s, facing);
    }

    // Daisies and dandelions in the grass at the front.
    for _ in 0..40 {
        let at = (rng.range(0.0, PAGE_WIDTH), rng.range(255.0, PAGE_HEIGHT));
        let r = rng.range(0.9, 1.6);
        if rng.chance(0.75) {
            let petals: Vec<_> = (0..8).map(|k| {
                let a = f64::from(k) * PI / 4.0;
                ((at.0 + r * 0.55 * a.cos(), at.1 + r * 0.55 * a.sin()), r * 0.7, r * 0.35, a)
            }).collect();
            pen.stamps(WHITE, Stamp::Leaf, &petals);
            pen.circles((246, 200, 60), &[(at, r * 0.28)]);
        } else {
            pen.circles((244, 206, 56), &[(at, r * 0.6)]);
        }
    }
    for _ in 0..8 {
        let at = (rng.range(0.0, PAGE_WIDTH), rng.range(272.0, PAGE_HEIGHT + 2.0));
        tuft(pen, &mut rng, at, 8.0, &[GRASS, GRASS_DARK, (140, 178, 100)]);
    }

    // Leaves drifting on the wind.
    for _ in 0..16 {
        let place = ((rng.range(30.0, 190.0), rng.range(TOP + 6.0, 205.0)), rng.range(1.6, 2.4), rng.range(1.0, 1.5), rng.range(0.0, PI));
        pen.stamps(rng.pick(&blossom), Stamp::Leaf, &[place]);
    }
}

/// An apple tree in autumn: a crooked trunk that forks into the crown,
/// with apples between the leaves.
fn fruit_tree(pen: &mut Pen, rng: &mut Random, (x, y): Point, height: f64, r: f64, color: Rgb, detail: bool) {
    let bark = (104, 82, 72);
    let width = 0.5 + r * 0.16;
    let fork = (x + rng.range(-0.15, 0.15) * r, y - height);
    pen.fill(bark, &[(x - width, y), (fork.0 - width * 0.6, fork.1), (fork.0 + width * 0.6, fork.1), (x + width, y)]);
    if detail {
        for side in [-1.0, 1.0] {
            let tip = (fork.0 + side * r * 0.55, fork.1 - r * 0.6);
            pen.line(bark, width * 0.7, &[fork, (fork.0 + side * r * 0.2, fork.1 - r * 0.35), tip]);
        }
    }
    crown(pen, rng, (fork.0, fork.1 - r * 0.45), r, color);
    if detail {
        // Apples between the leaves.
        let flowers: Vec<(Point, f64)> = (0..(r * 0.9) as usize)
            .map(|_| ((fork.0 + rng.range(-0.95, 0.95) * r, fork.1 - r * 0.45 + rng.range(-0.95, 0.7) * r), r * rng.range(0.03, 0.06)))
            .collect();
        pen.circles((204, 48, 40), &flowers);
    }
}
