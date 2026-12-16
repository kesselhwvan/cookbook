"""Generates assets/front.png, the pointillist front-page illustration:
a 19th-century French kitchen.

The scene is first painted in flat shapes, then rebuilt from coloured dots
in the style of Seurat: each dot takes the colour underneath with a random
shift, and some dots use a complementary accent. Dots thin out towards the
edges so the picture fades into the white page.

Run from the repository root:  python3 tools/front_illustration.py
"""

import colorsys
import math
import random

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

W, H = 1700, 1200  # 170 x 120 mm at 10 px/mm
SEED = 1874  # first Impressionist exhibition; fixed so the image is reproducible

rng = random.Random(SEED)


def scene() -> Image.Image:
    img = Image.new("RGB", (W, H), (236, 218, 176))
    d = ImageDraw.Draw(img)

    # Back wall: warm plaster, lighter near the window.
    wall = np.zeros((H, W, 3))
    xs = np.linspace(0, 1, W)[None, :]
    ys = np.linspace(0, 1, H)[:, None]
    light = np.clip(1.0 - 0.55 * np.hypot(xs - 0.18, ys - 0.30), 0, 1)
    for c, (dark, bright) in enumerate([(196, 246), (170, 228), (128, 184)]):
        wall[..., c] = dark + (bright - dark) * light
    img = Image.fromarray(wall.astype(np.uint8))
    d = ImageDraw.Draw(img)

    floor_y = int(H * 0.74)

    # Ceiling beams.
    for x in range(0, W, 260):
        d.rectangle([x, 0, x + 70, 55], fill=(110, 72, 44))
    d.rectangle([0, 55, W, 80], fill=(126, 84, 52))

    # Window with blue sky and a green garden.
    wx0, wy0, wx1, wy1 = 110, 170, 470, 660
    d.rectangle([wx0 - 25, wy0 - 25, wx1 + 25, wy1 + 25], fill=(214, 200, 170))
    d.rectangle([wx0, wy0, wx1, wy1], fill=(150, 196, 232))
    garden = Image.new("L", (W, H), 0)
    gd = ImageDraw.Draw(garden)
    gd.ellipse([wx0 - 60, wy0 + 300, wx1 + 80, wy1 + 200], fill=255)
    gd.rectangle([0, 0, W, wy0 - 1], fill=0)
    mask = Image.new("L", (W, H), 0)
    ImageDraw.Draw(mask).rectangle([wx0, wy0, wx1, wy1], fill=255)
    img.paste((116, 168, 96), (0, 0), Image.fromarray(np.minimum(np.asarray(garden), np.asarray(mask))))
    d = ImageDraw.Draw(img)
    for x in (wx0 + (wx1 - wx0) // 2,):
        d.rectangle([x - 9, wy0, x + 9, wy1], fill=(240, 236, 222))
    for y in (wy0 + 165, wy0 + 330):
        d.rectangle([wx0, y - 8, wx1, y + 8], fill=(240, 236, 222))
    d.rectangle([wx0 - 40, wy1 + 20, wx1 + 40, wy1 + 45], fill=(226, 214, 186))

    # Geraniums on the sill.
    for i, x in enumerate(range(wx0 + 20, wx1 - 20, 95)):
        d.rectangle([x, wy1 - 30, x + 60, wy1 + 20], fill=(190, 100, 60))
        d.ellipse([x - 15, wy1 - 95, x + 75, wy1 - 20], fill=(70, 130, 60))
        for _ in range(5):
            fx, fy = x + rng.randint(-5, 60), wy1 - rng.randint(50, 100)
            d.ellipse([fx, fy, fx + 22, fy + 22], fill=(220, 50, 60))

    # Brick hearth with a cast-iron range.
    hx0, hx1 = 880, 1560
    d.rectangle([hx0, 190, hx1, floor_y], fill=(176, 96, 70))
    for row, y in enumerate(range(190, floor_y, 34)):
        off = 0 if row % 2 else 40
        for x in range(hx0 + off - 80, hx1, 80):
            d.rectangle([x, y, x + 74, y + 28], fill=(186 + rng.randint(-14, 14), 100 + rng.randint(-10, 10), 72))
    d.rectangle([hx0 - 40, 160, hx1 + 40, 200], fill=(120, 80, 50))  # mantel
    d.rectangle([hx0 + 70, 420, hx1 - 70, floor_y], fill=(74, 80, 104))  # range
    d.rectangle([hx0 + 50, 400, hx1 - 50, 430], fill=(100, 104, 126))
    for x in (hx0 + 130, hx0 + 380):
        d.rectangle([x, 480, x + 170, floor_y - 40], fill=(60, 64, 86))
        d.ellipse([x + 55, 560, x + 115, 620], fill=(230, 140, 60))  # fire glow
        d.rectangle([x + 70, 520, x + 100, 540], fill=(200, 200, 210))

    # Pot on the range with steam.
    d.rectangle([hx0 + 160, 300, hx0 + 330, 405], fill=(92, 96, 116))
    d.ellipse([hx0 + 150, 285, hx0 + 340, 320], fill=(96, 96, 110))
    for i in range(7):
        cx = hx0 + 245 + 30 * math.sin(i * 1.3)
        cy = 260 - i * 30
        r = 26 + i * 7
        d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=(246, 242, 236))

    # Copper pans hanging from a rail.
    d.rectangle([560, 105, 1560, 115], fill=(90, 60, 40))
    for i, (x, r) in enumerate([(610, 45), (705, 52), (800, 40), (1420, 50), (1515, 40)]):
        d.line([x, 115, x, 150], fill=(90, 60, 40), width=5)
        d.ellipse([x - r, 150, x + r, 150 + 2 * r], fill=(210, 124, 62))
        d.ellipse([x - r * 0.6, 165, x - r * 0.1, 150 + r], fill=(244, 184, 120))  # shine
        
    # Shelf with blue and white plates and jars.
    d.rectangle([540, 395, 830, 410], fill=(120, 80, 50))
    for x in range(555, 820, 68):
        d.ellipse([x, 315, x + 60, 395], fill=(246, 244, 236))
        d.ellipse([x + 12, 331, x + 48, 379], fill=(70, 110, 180))
    d.rectangle([540, 560, 830, 575], fill=(120, 80, 50))
    for x, col in zip(range(555, 820, 58), [(200, 150, 70), (230, 220, 200), (110, 150, 80), (190, 90, 60), (230, 220, 200)]):
        d.rectangle([x, 485, x + 44, 560], fill=col)
        d.rectangle([x + 4, 475, x + 40, 488], fill=(150, 110, 70))

    # Garlic and herbs hanging by the window.
    for x in (500, 520):
        d.line([x, 80, x, 230], fill=(140, 110, 70), width=4)
    for i in range(6):
        d.ellipse([490 + (i % 2) * 22, 140 + i * 18, 518 + (i % 2) * 22, 168 + i * 18], fill=(244, 238, 220))

    # Tiled floor.
    d.rectangle([0, floor_y, W, H], fill=(214, 156, 116))
    rows = 7
    for r in range(rows):
        y0 = floor_y + (H - floor_y) * (r / rows) ** 1.3
        y1 = floor_y + (H - floor_y) * ((r + 1) / rows) ** 1.3
        n = 14
        for c in range(-4, n + 4):
            def px(col, y):
                t = (y - floor_y) / (H - floor_y)
                return W / 2 + (col - n / 2) * (W / n) * (0.75 + 0.6 * t)
            if (r + c) % 2:
                d.polygon([(px(c, y0), y0), (px(c + 1, y0), y0), (px(c + 1, y1), y1), (px(c, y1), y1)], fill=(176, 96, 70))

    # Wooden table in the foreground.
    top = [(240, 760), (1240, 760), (1360, 880), (130, 880)]
    d.polygon(top, fill=(196, 146, 88))
    d.rectangle([130, 880, 1360, 920], fill=(120, 78, 44))
    for x in (170, 1300):
        d.rectangle([x, 920, x + 45, H], fill=(110, 70, 40))
    d.rectangle([700, 920, 740, H - 60], fill=(100, 64, 38))

    # Food on the table.
    d.ellipse([300, 730, 560, 820], fill=(168, 98, 44))  # bread
    for i in range(4):
        d.line([340 + i * 55, 745, 370 + i * 55, 805], fill=(226, 180, 110), width=6)
    d.ellipse([620, 700, 780, 830], fill=(244, 242, 236))  # jug
    d.rectangle([660, 670, 740, 720], fill=(244, 242, 236))
    d.ellipse([675, 725, 725, 775], fill=(80, 120, 190))
    for x, y in [(840, 780), (900, 800), (870, 740), (950, 760)]:
        d.ellipse([x, y, x + 62, y + 58], fill=(214, 52, 44))  # tomatoes
        d.ellipse([x + 22, y - 4, x + 40, y + 10], fill=(70, 130, 60))
    d.ellipse([1020, 740, 1180, 850], fill=(120, 170, 90))  # cabbage
    d.ellipse([1045, 760, 1155, 830], fill=(160, 200, 120))
    for i in range(3):
        y = 845 + i * 10
        d.line([180 + i * 15, y, 300 + i * 15, y - 70], fill=(230, 230, 210), width=14)  # leeks
        d.line([300 + i * 15, y - 70, 340 + i * 15, y - 110], fill=(90, 150, 80), width=14)

    img = img.filter(ImageFilter.GaussianBlur(3))
    # Lighten towards the bright, airy palette of the pointillists.
    return Image.blend(img, Image.new("RGB", (W, H), (255, 250, 236)), 0.12)


def complement(c):
    """Seurat-style accent: a dot of the opposite hue at similar lightness."""
    h, l, sat = colorsys.rgb_to_hls(*(v / 255 for v in c))
    r, g, b = colorsys.hls_to_rgb((h + 0.5) % 1, min(0.85, max(0.3, l)), max(0.35, sat * 0.7))
    return (int(r * 255), int(g * 255), int(b * 255))


def pointillize(base: Image.Image) -> Image.Image:
    px = np.asarray(base).astype(int)
    out = Image.new("RGB", (W, H), (255, 255, 255))
    d = ImageDraw.Draw(out)

    def keep(x, y):
        # Rounded-rectangle fade: full density inside, sparse at the edges.
        e = (abs(x - W / 2) / (W / 2 * 0.97)) ** 4 + (abs(y - H / 2) / (H / 2 * 0.95)) ** 4
        return rng.random() < np.clip((1.0 - e) / 0.6, 0, 1)

    passes = [(70_000, 7, 10), (140_000, 4, 6), (90_000, 2, 4)]
    for count, rmin, rmax in passes:
        for _ in range(count):
            x, y = rng.randrange(W), rng.randrange(H)
            if not keep(x, y):
                continue
            c = px[y, x]
            if rng.random() < 0.06:
                col = complement(c)
            else:
                j = rng.randint(-26, 26)
                col = tuple(int(np.clip(v + j + rng.randint(-14, 14), 0, 255)) for v in c)
            r = rng.uniform(rmin, rmax)
            d.ellipse([x - r, y - r, x + r, y + r], fill=col)
    return out


if __name__ == "__main__":
    pointillize(scene()).save("assets/front.png", optimize=True)
    print("Wrote assets/front.png")
