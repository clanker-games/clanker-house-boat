"""Draws the game's sprite sheet: assets/art.png and assets/art.sprites.

    python tools/art/make.py

Trees, rocks and the small things that grow on the banks are worked out from
noise and a light from the top left; the pieces of the boat are drawn by hand
as rows of keys in rooms.txt. Every color comes from src/colors.rs, so the
sheet stays in the game's palette. Needs nothing but Python.
"""

import math
import random
import re
import struct
import zlib
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent


def colors():
    text = (ROOT / "src" / "colors.rs").read_text()
    return {
        name: tuple(int(h[i : i + 2], 16) for i in (0, 2, 4))
        for name, h in re.findall(r"pub const (\w+): Color = Color::hex\(0x(\w{6})\)", text)
    }


C = colors()


class Pic:
    """A small picture: a grid of color names, None where it is clear."""

    def __init__(self, w, h):
        self.w, self.h = w, h
        self.px = [[None] * w for _ in range(h)]

    def set(self, x, y, c):
        if 0 <= x < self.w and 0 <= y < self.h:
            self.px[y][x] = c

    def get(self, x, y):
        return self.px[y][x] if 0 <= x < self.w and 0 <= y < self.h else None


SPRITES = []  # (name, origin, frames)


def sprite(name, origin, frames):
    assert all(n != name for n, _, _ in SPRITES), f"two sprites called {name}"
    w, h = frames[0].w, frames[0].h
    assert all(f.w == w and f.h == h for f in frames), name
    SPRITES.append((name, origin, frames))


def tone(ramp, v):
    """The color of a ramp, dark to light, at v from 0 to 1."""
    return ramp[max(0, min(len(ramp) - 1, int(v * len(ramp))))]


def edges(pic, dark):
    """Darkens the pixels of the lower right edge, away from the light."""
    out = []
    for y in range(pic.h):
        for x in range(pic.w):
            if pic.get(x, y) and (not pic.get(x + 1, y) or not pic.get(x, y + 1)):
                out.append((x, y))
    for x, y in out:
        pic.set(x, y, dark)


def smooth_lone(pic):
    """Takes lone pixels away: one with no side neighbor of its color takes
    the color most of its neighbors have."""
    before = [row[:] for row in pic.px]
    for y in range(pic.h):
        for x in range(pic.w):
            c = before[y][x]
            around = [
                before[j][i]
                for i, j in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1))
                if 0 <= i < pic.w and 0 <= j < pic.h
            ]
            if c is None or c in around:
                continue
            solid = [a for a in around if a]
            if solid:
                pic.px[y][x] = max(sorted(set(solid)), key=solid.count)


# Trees.


def crown(r, ramp, seed, fleck=None):
    """A broad crown from above: a heap of round boughs lit from the top left."""
    rng = random.Random(seed)
    size = 2 * r + 5
    c = size / 2
    boughs = [(c, c, r * 0.62, r * 0.55)]
    n = 5 + (r > 8) + (r > 10)
    turn = rng.random() * 6.28
    for k in range(n):
        a = turn + (k + rng.uniform(-0.22, 0.22)) * 2 * math.pi / n
        far = r * rng.uniform(0.48, 0.62)
        boughs.append(
            (c + math.cos(a) * far, c + math.sin(a) * far, r * rng.uniform(0.40, 0.52), 0)
        )
    pic = Pic(size, size)
    for y in range(size):
        for x in range(size):
            best = None
            for bx, by, br, up in boughs:
                dx, dy = x + 0.5 - bx, y + 0.5 - by
                q = 1 - (dx * dx + dy * dy) / (br * br)
                if q <= 0:
                    continue
                h = math.sqrt(q) * br + up
                if best is None or h > best[0]:
                    best = (h, dx / br, dy / br)
            if best is None:
                continue
            _, nx, ny = best
            # The bough's own light, and the whole crown's.
            v = 0.50 - 0.34 * nx - 0.44 * ny
            v += -0.13 * (x + 0.5 - c) / r - 0.17 * (y + 0.5 - c) / r
            v += rng.uniform(-0.09, 0.09)
            pic.set(x, y, tone(ramp, min(0.999, max(0.0, v))))
    smooth_lone(pic)
    edges(pic, ramp[0])
    if fleck:
        spots = [(x, y) for y in range(2, size - 2) for x in range(2, size - 2) if pic.get(x, y) and pic.get(x, y) != ramp[0]]
        for x, y in rng.sample(spots, max(3, r - 3)):
            pic.set(x, y, fleck[rng.randrange(len(fleck))])
    return pic


def pine(r, seed, snow=False):
    """A pine from above: rings of pointed boughs, each lighter and smaller."""
    rng = random.Random(seed)
    size = 2 * r + 3
    c = size / 2
    n = 7 + (r > 6) + (r > 8)
    rings = [(1.0, "LEAF0"), (0.80, "LEAF1"), (0.56, "LEAF2"), (0.32, "LEAF3")]
    lit = {"LEAF0": "LEAF1", "LEAF1": "LEAF2", "LEAF2": "LEAF3", "LEAF3": "LEAF4"}
    if snow:
        rings = [(1.0, "LEAF0"), (0.84, "SNOW0"), (0.62, "LEAF1"), (0.42, "SNOW1")]
        lit = {"LEAF0": "LEAF1", "SNOW0": "SNOW2", "LEAF1": "LEAF2", "SNOW1": "SNOW2"}
    pic = Pic(size, size)
    turn = rng.random() * 6.28
    for k, (share, name) in enumerate(rings):
        rr = (r + 0.8) * share
        ox, oy = c - 0.35 * k, c - 0.5 * k
        a0 = turn + (k % 2) * math.pi / n
        for y in range(size):
            for x in range(size):
                dx, dy = x + 0.5 - ox, y + 0.5 - oy
                far = math.hypot(dx, dy)
                a = math.atan2(dy, dx) - a0
                point = abs(((a * n / (2 * math.pi)) % 1.0) - 0.5) * 2  # 1 at a tip
                if far <= rr * (0.70 + 0.30 * point):
                    bright = -(dx * 0.6 + dy * 0.8) > rr * 0.38
                    pic.set(x, y, lit[name] if bright else name)
    return pic


def bare(r, seed):
    """A bare tree in winter: boughs reaching out, snow lying along them."""
    rng = random.Random(seed)
    size = 2 * r + 5
    c = size / 2
    pic = Pic(size, size)

    def limb(x, y, a, length, thick):
        steps = int(length * 2)
        for i in range(steps):
            x += math.cos(a) * 0.5
            y += math.sin(a) * 0.5
            a += rng.uniform(-0.10, 0.10)
            pic.set(int(x), int(y), "WOOD0" if thick else "WOOD1")
            if thick:
                pic.set(int(x) + 1, int(y), "WOOD0")
            if thick and i % 3 != 0:
                pic.set(int(x), int(y) - 1, "SNOW2")
            if thick and i in (steps // 2, steps * 3 // 4):
                side = 1 if i == steps // 2 else -1
                limb(x, y, a + side * rng.uniform(0.6, 0.9), length * 0.42, False)

    n = 5 + (r > 9)
    turn = rng.random() * 6.28
    for k in range(n):
        limb(c, c, turn + k * 2 * math.pi / n + rng.uniform(-0.2, 0.2), r * 0.98, True)
    for dx, dy, col in ((0, 0, "SNOW2"), (-1, 0, "SNOW2"), (0, -1, "SNOW2"), (-1, -1, "SNOW2"), (1, 0, "SNOW1"), (0, 1, "SNOW1")):
        pic.set(int(c) + dx, int(c) + dy, col)
    return pic


SUMMER = [
    ["LEAF0", "LEAF1", "LEAF2", "LEAF2", "LEAF3"],
    ["LEAF1", "LEAF2", "LEAF3", "LEAF3", "LEAF4"],
    ["LEAF0", "LEAF1", "LEAF2", "LEAF3", "LEAF4"],
]
AUTUMN = [
    ["ROOF0", "ROOF1", "ROOF2", "FIRE0", "FIRE1"],
    ["WOOD1", "FIRE0", "FIRE0", "FIRE1", "FIRE2"],
    ["FIELD0", "FIELD1", "FIELD2", "FIELD2", "FIELD3"],
]
BLOSSOM = ["ROOF0", "ROOF3", "CLOTH1", "CLOTH2", "WHITE"]


def trees():
    # Each sheet: 2 shapes of each look. Frames 0-5 summer by tint, 6-11
    # autumn by tint, 12-13 in blossom, 14-15 bare.
    for name, r in (("oak_s", 7), ("oak_m", 9), ("oak_l", 12)):
        frames = []
        for ramp in SUMMER + AUTUMN:
            frames += [crown(r, ramp, 100 + r * 7 + s) for s in range(2)]
        frames += [crown(r, SUMMER[1], 100 + r * 7 + s, ["CLOTH2", "WHITE", "ROOF3", "CLOTH2"]) for s in range(2)]
        frames += [bare(r, 40 + r + s) for s in range(2)]
        # Blossom lies thick on the crown, not as a few flecks.
        for f in frames[12:14]:
            rng = random.Random(r)
            for y in range(1, f.h - 1):
                for x in range(1, f.w - 1):
                    if f.get(x, y) in ("LEAF3", "LEAF4") and rng.random() < 0.62:
                        f.set(x, y, "BLOOM1" if f.get(x, y) == "LEAF4" or rng.random() < 0.4 else "BLOOM0")
            smooth_lone(f)
        w = frames[0].w
        sprite(name, (w // 2, w // 2), frames)
    # Pines: 3 shapes, then the same under snow.
    for name, r in (("pine_s", 5), ("pine_m", 7), ("pine_l", 9)):
        frames = [pine(r, 7 * r + s, snow) for snow in (False, True) for s in range(3)]
        w = frames[0].w
        sprite(name, (w // 2, w // 2), frames)


# Rocks.


def inside(poly, x, y):
    """Which edge's wedge of a convex outline round (0, 0) holds a point, and
    how far out it lies, 1 on the edge."""
    for k in range(len(poly)):
        (ax, ay), (bx, by) = poly[k], poly[(k + 1) % len(poly)]
        cross = ax * by - ay * bx
        u = (x * by - y * bx) / cross
        v = (ax * y - ay * x) / cross
        if u >= 0 and v >= 0:
            return k, u + v
    return 0, 0.0


def rock(r, seed, snow):
    """A boulder: a flat top and a ring of faces, each lit by the way it
    turns, with a smaller stone leaning on it."""
    rng = random.Random(seed)
    size = 2 * r + 5
    c = size / 2
    pic = Pic(size, size)

    def stone(cx, cy, rad, top):
        n = rng.choice((5, 6, 6))
        turn = rng.random() * 6.28
        wide, tall = rng.uniform(1.0, 1.12), rng.uniform(0.82, 0.95)
        poly = []
        for k in range(n):
            a = turn + (k + rng.uniform(-0.28, 0.28)) * 2 * math.pi / n
            poly.append((math.cos(a) * rad * wide, math.sin(a) * rad * tall))
        lift = (-rad * 0.10, -rad * 0.20)
        lid = [(x * top, y * top) for x, y in poly]
        for y in range(size):
            for x in range(size):
                px, py = x + 0.5 - cx, y + 0.5 - cy
                k, far = inside(poly, px, py)
                if far > 1:
                    continue
                _, on = inside(lid, px - lift[0], py - lift[1])
                if on <= 1:
                    # The lid's near rim catches the light.
                    col = "STONE3" if not snow else "SNOW2"
                    if on > 0.55 and (px - lift[0]) * 0.6 + (py - lift[1]) * 0.8 > 0 and not snow:
                        col = "STONE2"
                else:
                    (ax, ay), (bx, by) = poly[k], poly[(k + 1) % n]
                    mx, my = (ax + bx) / 2, (ay + by) / 2
                    m = math.hypot(mx, my)
                    v = 0.5 - 0.5 * (mx / m * 0.6 + my / m * 0.8)
                    col = "STONE0" if v < 0.16 else "STONE1" if v < 0.62 else "STONE2"
                    if snow and v > 0.62:
                        col = "SNOW0"
                pic.set(x, y, col)

    stone(c, c, r, 0.62)
    a = rng.uniform(0.3, 2.6)
    stone(c + math.cos(a) * r * 0.72, c + math.sin(a) * r * 0.66, r * 0.46, 0.55)
    if not snow:
        for _ in range(r // 3):
            a = rng.uniform(2.8, 5.4)
            mx = int(c + math.cos(a) * r * 0.62)
            my = int(c + math.sin(a) * r * 0.55)
            for ox, oy in ((0, 0), (1, 0), (0, 1), (1, 1)):
                if pic.get(mx + ox, my + oy) in ("STONE1", "STONE2"):
                    pic.set(mx + ox, my + oy, "MARSH2" if oy else "MARSH3")
    smooth_lone(pic)
    return pic


def rocks():
    for name, r in (("rock_s", 6), ("rock_m", 8), ("rock_l", 10)):
        frames = [rock(r, r * 11 + s, snow) for snow in (False, True) for s in range(3)]
        sprite(name, (frames[0].w // 2, frames[0].w // 2), frames)
        # Foam round the foot of each, broken, in two frames that take turns.
        foam = [foam_round(f, r * 5 + 2 * s + k, k) for s, f in enumerate(frames[:3]) for k in range(2)]
        sprite(name + "_foam", (foam[0].w // 2, foam[0].w // 2), foam)


def foam_round(pic, seed, phase):
    """A broken ring of foam a pixel or two off a silhouette, thicker
    upstream, where the water piles up."""
    rng = random.Random(seed)
    out = Pic(pic.w + 8, pic.h + 8)
    gaps = [rng.random() * 6.28 for _ in range(3)]
    for y in range(out.h):
        for x in range(out.w):
            px, py = x - 4, y - 4
            near = min(
                (
                    math.hypot(i - px, (j - py) * 1.1)
                    for j in range(py - 4, py + 5)
                    for i in range(px - 4, px + 5)
                    if pic.get(i, j)
                ),
                default=9,
            )
            a = math.atan2(y - out.h / 2, x - out.w / 2)
            up = math.cos(a) < -0.35
            if any(abs((a - g + math.pi) % (2 * math.pi) - math.pi) < 0.28 for g in gaps):
                continue
            if near <= 1.2 + phase * 0.3:
                out.set(x, y, "FOAM" if up or near <= 1 else "WATER4")
            elif up and 2 <= near <= 2.6 + phase * 0.5 and (x + y) % 3:
                out.set(x, y, "WATER4")
    return out


# What grows and lies on the ground, and the pieces of the boat: rows of keys.

KEYS = {
    "k": "INK", "W": "WHITE",
    "a": "WATER0", "b": "WATER1", "c": "WATER2", "d": "WATER3", "e": "WATER4", "f": "FOAM",
    "g": "GRASS0", "h": "GRASS1", "i": "GRASS2", "j": "GRASS3",
    "l": "FIELD0", "m": "FIELD1", "n": "FIELD2", "o": "FIELD3",
    "p": "SAND0", "q": "SAND1", "r": "SAND2", "s": "SAND3",
    "t": "MARSH0", "u": "MARSH1", "v": "MARSH2", "w": "MARSH3",
    "x": "STONE0", "y": "STONE1", "z": "STONE2", "A": "STONE3",
    "B": "WOOD0", "C": "WOOD1", "D": "WOOD2", "E": "WOOD3", "F": "WOOD4",
    "0": "LEAF0", "1": "LEAF1", "2": "LEAF2", "3": "LEAF3", "4": "LEAF4",
    "5": "ROOF0", "6": "ROOF1", "7": "ROOF2", "8": "ROOF3",
    "G": "CLOTH0", "H": "CLOTH1", "I": "CLOTH2",
    "J": "SNOW0", "K": "SNOW1", "L": "SNOW2",
    "X": "FIRE0", "Y": "FIRE1", "Z": "FIRE2",
    "P": "BLOOM0", "Q": "BLOOM1",
}


def by_hand(path):
    """Reads `sprite NAME X Y` and its frames of rows, a blank line between
    frames, `#` a comment."""
    name, origin, frames, rows = None, None, [], []

    def frame():
        nonlocal rows
        if rows:
            pic = Pic(len(rows[0]), len(rows))
            for y, row in enumerate(rows):
                assert len(row) == pic.w, f"{path.name}: {name}: row {y + 1} of a frame is {len(row)} wide, not {pic.w}"
                for x, key in enumerate(row):
                    if key != ".":
                        pic.set(x, y, KEYS[key])
            frames.append(pic)
            rows = []

    def done():
        nonlocal frames
        frame()
        if name:
            sprite(name, origin, frames)
            frames = []

    for line in path.read_text().splitlines():
        line = line.rstrip()
        if line.startswith("#"):
            continue
        if line.startswith("sprite "):
            done()
            _, name, x, y = line.split()
            origin = (int(x), int(y))
        elif not line:
            frame()
        else:
            rows.append(line)
    done()


def write_png(path, pic):
    raw = bytearray()
    for row in pic.px:
        raw.append(0)
        for c in row:
            raw += bytes(C[c] + (255,)) if c else b"\0\0\0\0"

    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

    head = struct.pack(">IIBBBBB", pic.w, pic.h, 8, 6, 0, 0, 0)
    path.write_bytes(
        b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", head) + chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b"")
    )


def main():
    trees()
    rocks()
    for path in sorted(HERE.glob("*.txt")):
        by_hand(path)
    wide = max(len(f) * f[0].w for _, _, f in SPRITES)
    tall = sum(f[0].h for _, _, f in SPRITES)
    sheet = Pic(wide, tall)
    lines = ["# Made by tools/art/make.py. Change the art there, not here.", ""]
    y = 0
    for name, (ox, oy), frames in SPRITES:
        w, h = frames[0].w, frames[0].h
        for i, f in enumerate(frames):
            for fy in range(h):
                sheet.px[y + fy][i * w : (i + 1) * w] = f.px[fy]
        many = f" {len(frames)}" if len(frames) > 1 else ""
        lines += [f"sprite {name}", f"origin {ox} {oy}", f"png art.png 0 {y} {w} {h}{many}", ""]
        y += h
    write_png(ROOT / "assets" / "art.png", sheet)
    (ROOT / "assets" / "art.sprites").write_text("\n".join(lines[:-1]) + "\n", newline="\n")
    print(f"{len(SPRITES)} sprites, {sum(len(f) for _, _, f in SPRITES)} frames, sheet {wide}x{tall}")


if __name__ == "__main__":
    main()
