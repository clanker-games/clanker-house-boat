//! How the country looks: the trees, the rocks in the rapids, what grows and
//! lies on the banks, and the edge where land and water meet. Everything is
//! worked out from the river's seed and the camera, like the rest of the land,
//! and drawn with the sprites that `tools/art/make.py` makes.

use engine::prelude::*;

use crate::colors::*;
use crate::draw::{Tree, trees_in};
use crate::river::{Region, River, hash, hash3, index_of, unit};
use crate::weather::Season;
use crate::{VIEW_H, VIEW_W, World};

/// Smooth noise from 0 to 1 along x, a hump about every `cell` pixels.
pub fn wander(seed: u32, x: f32, cell: f32) -> f32 {
    let k = index_of(x, cell);
    let t = x / cell - k as f32;
    let t = t * t * (3.0 - 2.0 * t);
    let a = unit(hash(seed, k as u32));
    let b = unit(hash(seed, (k + 1) as u32));
    a + (b - a) * t
}

// Trees.

/// The sprite and frame of a tree in a season.
fn tree_look(t: &Tree, season: Season) -> (&'static str, u32) {
    let h = hash3(0x7EE5, t.pos.x as i32 as u32, t.pos.y as i32 as u32);
    if t.pine {
        let name = if t.radius < 6.0 {
            "pine_s"
        } else if t.radius < 8.0 {
            "pine_m"
        } else {
            "pine_l"
        };
        let snow = if season == Season::Winter { 3 } else { 0 };
        return (name, snow + h % 3);
    }
    let name = if t.radius < 8.0 {
        "oak_s"
    } else if t.radius < 10.5 {
        "oak_m"
    } else {
        "oak_l"
    };
    (name, broad_frame(season, t.tint) + h % 2)
}

/// The first of the two frames of a broad tree of a tint in a season.
fn broad_frame(season: Season, tint: u32) -> u32 {
    match (season, tint) {
        (Season::Winter, _) => 14,
        (Season::Spring, 1) => 12,
        (Season::Autumn, k) => 6 + 2 * (k % 3),
        (_, k) => 2 * (k % 3),
    }
}

/// How far a tree's shadow falls from it, down and to the right.
fn shade_of(radius: f32) -> Vec2 {
    vec2(3.0, 3.0 + (radius * 0.2).floor())
}

/// The trees on screen, those further down the screen over those behind.
pub fn trees(w: &World, d: &mut DrawList, houses: &[(Rect, u32)]) {
    let cam = w.camera;
    let area = Rect::new(cam.x - 24.0, cam.y - 24.0, VIEW_W + 48.0, VIEW_H + 48.0);
    let mut trees = trees_in(&w.river, area);
    // None over a house of the old town or a landmark's.
    let clear = crate::landmarks_draw::clearings(w);
    trees.retain(|t| {
        !houses.iter().map(|(r, _)| r).chain(&clear).any(|r| {
            let near = t.radius + 2.0;
            t.pos.x > r.x - near
                && t.pos.x < r.right() + near
                && t.pos.y > r.y - near
                && t.pos.y < r.bottom() + near
        })
    });
    trees.sort_by(|a, b| {
        a.pos
            .y
            .total_cmp(&b.pos.y)
            .then(a.pos.x.total_cmp(&b.pos.x))
    });
    let season = w.season();
    for (i, t) in trees.iter().enumerate() {
        let (name, frame) = tree_look(t, season);
        d.sprite(name, t.pos + shade_of(t.radius))
            .frame(frame)
            .blend(Blend::Darker)
            .tag("tree_shadow", i as u32);
    }
    for (i, t) in trees.iter().enumerate() {
        let (name, frame) = tree_look(t, season);
        d.sprite(name, t.pos).frame(frame).tag("tree", i as u32);
    }
}

/// Tree `k` of a stand the crew can chop, at `at`.
pub fn stand_tree(d: &mut DrawList, at: Vec2, pine: bool, season: Season, k: u32, tag: u32) {
    let (name, frame) = if pine {
        let snow = if season == Season::Winter { 3 } else { 0 };
        ("pine_l", snow + k % 3)
    } else {
        ("oak_m", broad_frame(season, 2) + k % 2)
    };
    d.sprite(name, at + shade_of(9.0))
        .frame(frame)
        .blend(Blend::Darker)
        .tag("stand_shadow", tag);
    d.sprite(name, at).frame(frame).tag("stand", tag);
}

// Rocks.

/// The boulders of the rapids, with foam where the water breaks on them and a
/// wake trailing off downstream.
pub fn rocks(w: &World, d: &mut DrawList) {
    let cam = w.camera;
    let rocks = w.river.rocks_between(cam.x - 24.0, cam.x + VIEW_W + 24.0);
    let snow = if w.season() == Season::Winter { 3 } else { 0 };
    let looks: Vec<(&'static str, &'static str, u32)> = rocks
        .iter()
        .map(|r| {
            let v = hash3(0x60CC, r.pos.x as i32 as u32, r.pos.y as i32 as u32) % 3;
            if r.radius < 7.2 {
                ("rock_s", "rock_s_foam", v)
            } else if r.radius < 9.4 {
                ("rock_m", "rock_m_foam", v)
            } else {
                ("rock_l", "rock_l_foam", v)
            }
        })
        .collect();
    let t = w.tick as f32 / 60.0;
    for (i, (rock, look)) in rocks.iter().zip(&looks).enumerate() {
        let i = i as u32;
        let (p, r) = (rock.pos, rock.radius);
        // The wake: two lines that part from the rock and close behind it.
        for (k, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            for step in 0..5 {
                let far = step as f32;
                let slip = (t * 14.0 + far * 7.0 + k as f32 * 4.0) % 9.0;
                let x = p.x + r * 0.5 + far * 6.0 + slip;
                let y = p.y + side * (r * 0.85 - far * r * 0.12);
                let long = 5.0 - far * 0.7;
                let color = if far < 2.0 { FOAM } else { WATER4 };
                d.rect(Rect::new(x.floor(), y.floor(), long.floor(), 1.0), color)
                    .tag("rock_foam", i);
            }
        }
        let beat = ((w.tick / 24 + u64::from(i)) % 2) as u32;
        d.sprite(look.1, p)
            .frame(look.2 * 2 + beat)
            .tag("rock_foam", i);
    }
    for (i, (rock, look)) in rocks.iter().zip(&looks).enumerate() {
        d.sprite(look.0, rock.pos + vec2(2.0, 3.0))
            .frame(look.2)
            .blend(Blend::Darker)
            .tag("rock_shadow", i as u32);
    }
    for (i, (rock, look)) in rocks.iter().zip(&looks).enumerate() {
        d.sprite(look.0, rock.pos)
            .frame(look.2 + snow)
            .tag("rock", i as u32);
    }
}

// The ground.

/// What may stand on a patch of ground, with its frame, from a roll of 0 to 1
/// and a hash; `None` leaves the patch bare.
fn growth(region: Region, season: Season, roll: f32, h: u32) -> Option<(&'static str, u32)> {
    let winter = season == Season::Winter;
    let tuft = match season {
        Season::Winter => 6,
        Season::Autumn => 3,
        _ => 0,
    } + h % 3;
    let flower = |k: u32| (season == Season::Summer || season == Season::Spring).then_some(k);
    // Each line: the share of patches up to it, and what stands there.
    let pick = |list: &[(f32, Option<(&'static str, u32)>)]| {
        list.iter()
            .find(|(upto, _)| roll < *upto)
            .and_then(|(_, what)| *what)
    };
    let green = |what: (&'static str, u32)| (!winter).then_some(what);
    match region {
        Region::Highland => pick(&[
            (0.16, Some(("tuft", tuft))),
            (0.24, Some(("pebbles", h % 2))),
            (0.29, flower(3).map(|k| ("flowers", k))),
            (0.32, green(("shrub", h % 2))),
        ]),
        Region::Pines => pick(&[
            (0.12, green(("fern", h % 2))),
            (0.20, Some(("tuft", tuft))),
            (0.212, green(("mushrooms", 0))),
            (0.219, Some(("fallen_log", 0))),
            (0.225, Some(("stump", 0))),
            (0.245, Some(("pebbles", h % 2))),
        ]),
        Region::Farmland => pick(&[
            (0.16, Some(("tuft", tuft))),
            (0.22, flower(h % 3).map(|k| ("flowers", k))),
            (0.24, green(("shrub", h % 2))),
        ]),
        Region::Town => pick(&[
            (0.14, Some(("tuft", tuft))),
            (0.19, flower(h % 4).map(|k| ("flowers", k))),
            (0.23, green(("shrub", h % 2))),
        ]),
        Region::Marsh => pick(&[
            (0.16, Some(("tuft", tuft))),
            (
                0.24,
                Some((
                    "reeds",
                    if winter || season == Season::Autumn {
                        2
                    } else {
                        0
                    } + h % 2,
                )),
            ),
            (0.25, Some(("fallen_log", 0))),
            (0.29, green(("shrub", h % 2))),
        ]),
        Region::Delta => pick(&[
            // Marram grass, green in summer.
            (0.22, Some(("tuft", tuft))),
            (0.25, Some(("pebbles", h % 2))),
            (0.262, Some(("driftwood", 0))),
            (0.275, green(("shells", 0))),
            (0.30, green(("shrub", h % 2))),
        ]),
    }
}

/// Grass, flowers, ferns, stones and fallen wood scattered over the land,
/// gathered in patches with bare ground between: on the banks, or on the
/// islands in the river, which are drawn after the water.
pub fn ground(w: &World, d: &mut DrawList, islands: bool) {
    let cam = w.camera;
    let river = &w.river;
    let season = w.season();
    let size = 13.0;
    let towns = crate::towns::grounds(river.seed, cam.x - 20.0, cam.x + VIEW_W + 20.0);
    for cy in index_of(cam.y - 12.0, size)..=index_of(cam.y + VIEW_H + 12.0, size) {
        for cx in index_of(cam.x - 12.0, size)..=index_of(cam.x + VIEW_W + 12.0, size) {
            let h = hash3(river.seed ^ 0x6A55, cx as u32, cy as u32);
            // Patches about five cells across, thick or thin.
            let patch = unit(hash3(
                river.seed ^ 0x9A7C,
                index_of(cx as f32 * size, 64.0) as u32,
                index_of(cy as f32 * size, 48.0) as u32,
            ));
            let roll = unit(hash(h, 1)) / (0.35 + 1.1 * patch);
            if roll >= 0.30 {
                continue;
            }
            let x = (cx as f32 * size + unit(hash(h, 2)) * size).floor();
            let y = (cy as f32 * size + unit(hash(h, 3)) * size).floor();
            if ((y - river.center(x)).abs() < river.half_width(x)) != islands {
                continue;
            }
            if river.dry_distance(x, y) < 17.0 || crate::towns::clears(&towns, river, x, y) {
                continue;
            }
            if let Some((name, frame)) = growth(river.region(x), season, roll, hash(h, 4)) {
                d.sprite(name, vec2(x, y)).frame(frame).tag("growth", h);
            }
        }
    }
}

/// Stones and weed on the river's bed, seen through the shallows by the banks
/// while the water runs clear.
pub fn bed(w: &World, d: &mut DrawList) {
    if w.flood() {
        return;
    }
    let cam = w.camera;
    let river = &w.river;
    let size = 24.0;
    for cx in index_of(cam.x - 12.0, size)..=index_of(cam.x + VIEW_W + 12.0, size) {
        for side in 0..2u32 {
            let h = hash3(river.seed ^ 0xBED, cx as u32, side);
            if unit(h) > 0.55 {
                continue;
            }
            let x = (cx as f32 * size + unit(hash(h, 1)) * size).floor();
            let reach = river.half_width(x) * 0.15 - 7.0;
            if reach <= 0.0 {
                continue;
            }
            let into = 7.0 + unit(hash(h, 2)) * reach;
            let y = if side == 0 {
                river.top(x) + into
            } else {
                river.bottom(x) - into
            };
            let name = if hash(h, 3).is_multiple_of(5) && w.season() != Season::Winter {
                "weed"
            } else {
                "riverbed"
            };
            d.sprite(name, vec2(x, y.floor()))
                .frame(hash(h, 4) % 2)
                .tag("riverbed", h);
        }
    }
}

// The banks.

/// What a bank is made of in a region: the earth in its shadow, the beach, the
/// light grains on it, and the blades along its lip.
#[derive(Clone, Copy)]
pub struct Bank {
    pub dark: Color,
    pub beach: Color,
    /// How tall the face of earth is at least, and how much it varies.
    face: (f32, f32),
    grain: Color,
    lip: Color,
}

pub fn bank_look(region: Region, season: Season) -> Bank {
    let (dark, beach, grain, lip) = match region {
        Region::Highland => (STONE1, STONE2, STONE3, GRASS2),
        Region::Pines => (SAND0, SAND1, SAND2, GRASS2),
        Region::Farmland => (SAND0, SAND2, SAND3, GRASS3),
        Region::Town => (STONE1, STONE2, STONE3, GRASS3),
        Region::Marsh => (MARSH0, SAND0, MARSH2, MARSH3),
        Region::Delta => (SAND1, SAND3, CLOTH2, SAND2),
    };
    let lip = match season {
        Season::Winter => SNOW2,
        Season::Autumn if region != Region::Delta => FIELD1,
        _ => lip,
    };
    // The delta's sand slopes into the water; elsewhere the river has cut in.
    let face = if region == Region::Delta {
        (0.0, 2.0)
    } else {
        (3.0, 3.0)
    };
    Bank {
        dark,
        beach,
        face,
        grain,
        lip,
    }
}

/// How wide the beach is at x on a bank, from nearly none under a steep bank
/// to a broad spit.
fn beach_width(seed: u32, x: f32) -> f32 {
    let slow = wander(seed, x, 46.0);
    let fast = wander(seed ^ 0x33, x, 9.0);
    (1.0 + 6.0 * slow * slow + 2.0 * fast).floor()
}

/// One strip of a bank with the land above it: the grass's lip hanging over a
/// face of earth, then the beach, down to the water's edge at `y`.
pub fn bank_above(d: &mut DrawList, seed: u32, x: f32, wide: f32, y: f32, look: Bank, tag: u32) {
    let h = hash(seed ^ 0x81, (x / wide) as i32 as u32);
    let beach = beach_width(seed, x);
    let face = look.face.0 + (wander(seed ^ 0x52, x, 14.0) * look.face.1).floor();
    let y = crate::draw::snap(y);
    let top = y - beach - face;
    d.rect(Rect::new(x, top, wide, face), look.dark)
        .tag("bank", tag);
    d.rect(Rect::new(x, y - beach, wide, beach), look.beach)
        .tag("bank", tag);
    if beach >= 3.0 && h.is_multiple_of(5) {
        let at = 1.0 + ((h >> 6) % (beach as u32 - 2).max(1)) as f32;
        d.rect(Rect::new(x, y - beach + at, wide, 1.0), look.grain)
            .tag("bank", tag);
    }
    // The lip, with blades that hang down over the face.
    let hang = [1.0, 1.0, 2.0, 1.0, 3.0, 2.0][((h >> 10) % 6) as usize];
    d.rect(Rect::new(x, top - 1.0, wide, hang), look.lip)
        .tag("bank", tag);
}

/// One strip of a bank with the land below it: the beach from the water's edge
/// at `y`, then blades of grass standing up in front of it.
pub fn bank_below(d: &mut DrawList, seed: u32, x: f32, wide: f32, y: f32, look: Bank, tag: u32) {
    let h = hash(seed ^ 0x82, (x / wide) as i32 as u32);
    let beach = 2.0 + beach_width(seed ^ 0x9, x);
    let y = crate::draw::snap(y);
    d.rect(Rect::new(x, y, wide, beach), look.beach)
        .tag("bank", tag);
    d.rect(Rect::new(x, y, wide, 1.0), look.dark)
        .tag("bank", tag);
    if beach >= 4.0 && h.is_multiple_of(5) {
        let at = 2.0 + ((h >> 6) % (beach as u32 - 3).max(1)) as f32;
        d.rect(Rect::new(x, y + at, wide, 1.0), look.grain)
            .tag("bank", tag);
    }
    let blade = [1.0, 2.0, 1.0, 3.0, 1.0, 2.0][((h >> 10) % 6) as usize];
    d.rect(Rect::new(x, y + beach - blade, wide, blade + 1.0), look.lip)
        .tag("bank", tag);
}

/// Flood water, shallow to deep.
const MUD: [Color; 3] = [
    Color::hex(0x8a7650),
    Color::hex(0x73664a),
    Color::hex(0x5f5945),
];

/// One strip of the water from bank to bank at `y0` to `y1`: shallow by the
/// banks, then deeper, each step dithered into the next and wandering a little
/// so it never runs along the bank like a line on a map.
pub fn depths(
    d: &mut DrawList,
    river: &River,
    x: f32,
    wide: f32,
    (y0, y1): (f32, f32),
    flood: bool,
) {
    // A spring flood runs muddy brown, and nothing shows through it.
    let [shallow, middle, deep] = if flood { MUD } else { [WATER3, WATER2, WATER1] };
    let tag = if flood { "flood" } else { "water" };
    let half = (y1 - y0) * 0.5;
    let y0 = crate::draw::snap(y0);
    let y1 = crate::draw::snap(y1);
    d.rect(Rect::new(x, y0, wide, y1 - y0), shallow).tag(tag, 0);
    let soft = (half * 0.14).clamp(4.0, 16.0).floor();
    let place = |salt: u32, share: f32| {
        let n = wander(river.seed ^ salt, x, 70.0) - 0.5;
        (half * (share + 0.12 * n) - soft * 0.5).floor()
    };
    // Each edge: where the next shade begins from the top bank and the bottom.
    for (k, (share, from, to)) in [(0.17, shallow, middle), (0.46, middle, deep)]
        .into_iter()
        .enumerate()
    {
        let a = y0 + place(0xD0 + k as u32, share);
        let b = y1 - place(0xE0 + k as u32, share);
        if b - a <= soft * 2.0 {
            continue;
        }
        d.gradient(Rect::new(x, a, wide, soft), &[from, to])
            .tag(tag, 1 + k as u32);
        d.rect(Rect::new(x, a + soft, wide, b - a - soft * 2.0), to)
            .tag(tag, 1 + k as u32);
        d.gradient(Rect::new(x, b - soft, wide, soft), &[to, from])
            .tag(tag, 1 + k as u32);
    }
}
