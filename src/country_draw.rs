//! What people have built on the banks: houses with their roofs, walls and lit
//! windows, and the fields of the farmland. Seen a little from the south, as
//! the boat is, so a house shows its near wall under its roof.

use engine::prelude::*;

use crate::colors::*;
use crate::river::{Region, hash, hash3, index_of, unit};
use crate::weather::Season;
use crate::{VIEW_H, VIEW_W, World};

/// How tall the near wall of a house is, under its roof.
const WALL: f32 = 7.0;

/// A roof's colors: its shaded slope, its lit one, the line between two rows
/// of tiles on each, and the ridge.
struct Roof {
    dark: Color,
    light: Color,
    dark_row: Color,
    light_row: Color,
    ridge: Color,
}

fn roof_of(h: u32, season: Season) -> Roof {
    let (dark, light, dark_row, light_row, ridge) = if season == Season::Winter {
        (SNOW1, SNOW2, SNOW0, SNOW1, WHITE)
    } else if (h >> 5).is_multiple_of(5) {
        // Thatch.
        (FIELD1, FIELD2, FIELD0, FIELD1, FIELD3)
    } else if h.is_multiple_of(2) {
        (ROOF1, ROOF2, ROOF0, ROOF1, ROOF3)
    } else {
        (STONE1, STONE2, STONE0, STONE1, STONE3)
    };
    Roof {
        dark,
        light,
        dark_row,
        light_row,
        ridge,
    }
}

/// The near wall of a house standing in `r`.
fn wall_of(r: Rect) -> Rect {
    Rect::new(r.x + 1.0, r.bottom() - WALL, r.w - 2.0, WALL)
}

/// Where a house's door is, from the left of its wall.
fn door_at(r: Rect, h: u32) -> f32 {
    if (h >> 9).is_multiple_of(2) {
        (r.w * 0.5).floor() - 2.0
    } else {
        (r.w * 0.28).floor()
    }
}

/// The windows in a house's near wall, each 3 by 3.
pub fn windows(r: Rect, h: u32) -> Vec<Vec2> {
    let wall = wall_of(r);
    let door = door_at(r, h);
    let mut out = Vec::new();
    let mut x = 3.0;
    while x + 5.0 < wall.w {
        if !(door - 4.0..door + 5.0).contains(&x) {
            out.push(vec2(wall.x + x, wall.y + 2.0));
        }
        x += 6.0;
    }
    out
}

/// A house from above and a little to the south: a pitched roof of tiles with
/// its chimney, and under it the near wall with a door and windows.
pub fn house(w: &World, d: &mut DrawList, r: Rect, h: u32) {
    let r = Rect::new(r.x.floor(), r.y.floor(), r.w.floor(), r.h.floor());
    let season = w.season();
    d.rect(Rect::new(r.x + 3.0, r.y + 4.0, r.w + 1.0, r.h), INK)
        .blend(Blend::Darker)
        .tag("house", 0);
    // The wall: plaster between timbers, or stone.
    let wall = wall_of(r);
    let stone = (h >> 11).is_multiple_of(3);
    let (face, joint) = if stone {
        (STONE3, STONE2)
    } else {
        (CLOTH1, WOOD1)
    };
    d.rect(wall, face).tag("house", 0);
    if stone {
        for k in 0..(wall.w / 4.0) as i32 {
            let y = wall.y + 2.0 + 2.0 * (k % 3) as f32;
            d.rect(Rect::new(wall.x + k as f32 * 4.0, y, 2.0, 1.0), joint)
                .tag("house", 0);
        }
    } else {
        for x in [0.0, wall.w - 1.0] {
            d.rect(Rect::new(wall.x + x, wall.y, 1.0, wall.h), joint)
                .tag("house", 0);
        }
    }
    d.rect(Rect::new(wall.x, wall.bottom() - 1.0, wall.w, 1.0), STONE1)
        .tag("house", 0);
    let door = wall.x + door_at(r, h);
    d.rect(Rect::new(door, wall.y + 1.0, 4.0, 6.0), WOOD0)
        .tag("house", 0);
    d.rect(
        Rect::new(door + 1.0, wall.y + 2.0, 2.0, 5.0),
        if (h >> 13).is_multiple_of(2) {
            WOOD2
        } else {
            WATER2
        },
    )
    .tag("house", 0);
    for p in windows(r, h) {
        d.rect(Rect::new(p.x, p.y, 3.0, 3.0), WOOD0).tag("house", 0);
        d.rect(Rect::new(p.x, p.y, 2.0, 2.0), WATER3)
            .tag("house", 0);
    }
    // The roof, hanging a pixel over the wall on each side.
    let c = roof_of(h, season);
    let roof = Rect::new(r.x, r.y, r.w, r.h - WALL + 1.0);
    let along = r.w >= 21.0 || (h >> 15).is_multiple_of(2);
    if along {
        let up = (roof.h * 0.45).floor();
        d.rect(roof, c.light).tag("house", 0);
        d.rect(Rect::new(roof.x, roof.y + up, roof.w, roof.h - up), c.dark)
            .tag("house", 0);
        // Rows of tiles, broken here and there.
        let mut y = 2.0;
        let mut k = 0u32;
        while y < roof.h - 1.0 {
            let row = if y < up { c.light_row } else { c.dark_row };
            let mut x = f32::from((k % 2) as u8) * 2.0;
            while x < roof.w {
                let long = 2.0 + f32::from((hash(h, k * 31 + x as u32) % 3) as u8);
                let long = long.min(roof.w - x);
                d.rect(Rect::new(roof.x + x, roof.y + y, long, 1.0), row)
                    .tag("house", 0);
                x += long + 2.0;
            }
            y += 3.0;
            k += 1;
        }
        d.rect(Rect::new(roof.x, roof.y + up - 1.0, roof.w, 1.0), c.ridge)
            .tag("house", 0);
    } else {
        // The ridge runs away from the eye: a slope on each side of it.
        let half = (roof.w * 0.5).floor();
        d.rect(roof, c.dark).tag("house", 0);
        d.rect(Rect::new(roof.x, roof.y, half, roof.h), c.light)
            .tag("house", 0);
        let mut x = 2.0;
        while x < roof.w - 1.0 {
            if (x - half).abs() > 1.0 {
                let row = if x < half { c.light_row } else { c.dark_row };
                d.rect(Rect::new(roof.x + x, roof.y + 1.0, 1.0, roof.h - 2.0), row)
                    .tag("house", 0);
            }
            x += 3.0;
        }
        d.rect(Rect::new(roof.x + half, roof.y, 1.0, roof.h), c.ridge)
            .tag("house", 0);
    }
    // The eaves: a dark line under the roof, and its shade on the wall.
    d.rect(
        Rect::new(roof.x, roof.bottom() - 1.0, roof.w, 1.0),
        c.dark_row,
    )
    .tag("house", 0);
    // The chimney, standing up from the far slope.
    let cx = (r.x + r.w * 0.7).floor();
    d.rect(Rect::new(cx + 1.0, r.y + 2.0, 4.0, 5.0), c.dark_row)
        .tag("house", 0);
    d.rect(Rect::new(cx - 1.0, r.y - 1.0, 5.0, 6.0), STONE1)
        .tag("house", 0);
    d.rect(Rect::new(cx - 1.0, r.y - 1.0, 5.0, 3.0), STONE3)
        .tag("house", 0);
    d.rect(Rect::new(cx, r.y, 3.0, 1.0), INK).tag("house", 0);
}

/// Whether the folk in a house are still up, with a lamp in the window.
fn up_late(w: &World, h: u32) -> bool {
    let (_, hour) = w.clock();
    let bed = 21.5 + 3.0 * unit(hash(h, 77));
    w.night() && (hour > 12.0 && hour < bed || hour < 12.0 && hour + 24.0 < bed)
}

/// The light a house's windows throw on the ground before it.
pub fn house_light(w: &World, d: &mut DrawList, r: Rect, h: u32) {
    if up_late(w, h) {
        d.light(
            vec2(r.center().x, r.bottom() - 1.0),
            20.0,
            Color::rgb(230, 170, 100),
        )
        .bands(4)
        .dither()
        .tag("house_light", h);
    }
}

/// A house's lit windows, over the dark.
pub fn house_glow(w: &World, d: &mut DrawList, r: Rect, h: u32) {
    if up_late(w, h) {
        let r = Rect::new(r.x.floor(), r.y.floor(), r.w.floor(), r.h.floor());
        for (k, p) in windows(r, h).into_iter().enumerate() {
            // One or two rooms are dark.
            if hash(h, k as u32).is_multiple_of(4) {
                continue;
            }
            d.rect(Rect::new(p.x, p.y, 3.0, 3.0), FIRE1)
                .tag("lit_window", h);
            d.rect(Rect::new(p.x, p.y, 2.0, 2.0), FIRE2)
                .tag("lit_window", h);
        }
    }
}

/// The squares of country that hold a field or a house each.
const PLOT: f32 = 56.0;

/// The houses of the old town's banks on screen, each with its own number.
pub fn town_houses(w: &World) -> Vec<(Rect, u32)> {
    plots(w, Region::Town, 0.6)
        .into_iter()
        .filter_map(|(x, y, h)| {
            let hw = 18.0 + (unit(hash(h, 2)) * 14.0).floor();
            let hh = 17.0 + (unit(hash(h, 3)) * 7.0).floor();
            let hx = x + unit(hash(h, 4)) * (PLOT - hw);
            let hy = y + unit(hash(h, 5)) * (PLOT - hh);
            let r = Rect::new(hx.floor(), hy.floor(), hw, hh);
            (off_water(w, r) >= 14.0).then_some((r, h))
        })
        .collect()
}

/// The plots on screen in a region that are built on or sown, `share` of them, clear of the towns' own ground: the corner
/// of each and its hash, those further down the screen last.
fn plots(w: &World, of: Region, share: f32) -> Vec<(f32, f32, u32)> {
    let cam = w.camera;
    let river = &w.river;
    let mut out = Vec::new();
    if river.region(cam.x - PLOT) != of && river.region(cam.x + VIEW_W + PLOT) != of {
        return out;
    }
    let towns = crate::towns::grounds(river.seed, cam.x - PLOT, cam.x + VIEW_W + PLOT);
    for cy in index_of(cam.y - PLOT, PLOT)..=index_of(cam.y + VIEW_H, PLOT) {
        for cx in index_of(cam.x - PLOT, PLOT)..=index_of(cam.x + VIEW_W, PLOT) {
            let h = hash3(river.seed ^ 0xFA, cx as u32, cy as u32);
            if unit(h) > share {
                continue;
            }
            let x = cx as f32 * PLOT;
            let y = cy as f32 * PLOT;
            let mid = vec2(x + PLOT * 0.5, y + PLOT * 0.5);
            if river.region(mid.x) == of && !crate::towns::clears(&towns, river, mid.x, mid.y) {
                out.push((x, y, h));
            }
        }
    }
    out
}

/// How far a rect stands off the river's water at its nearest corner.
fn off_water(w: &World, r: Rect) -> f32 {
    let near = |x: f32, y: f32| (y - w.river.center(x)).abs() - w.river.half_width(x);
    near(r.x, r.y)
        .min(near(r.right(), r.y))
        .min(near(r.x, r.bottom()))
        .min(near(r.right(), r.bottom()))
}

/// What a field holds.
#[derive(Clone, Copy, PartialEq)]
enum Crop {
    Wheat,
    Cabbages,
    Ploughed,
    Hay,
}

/// The fields of the farmland, back from the water: wheat, rows of cabbages,
/// ploughed earth and mown hay, some with a hedge along them.
pub fn fields(w: &World, d: &mut DrawList) {
    let season = w.season();
    for (n, (x, y, h)) in plots(w, Region::Farmland, 0.62).into_iter().enumerate() {
        let id = n as u32;
        let fw = 38.0 + (unit(hash(h, 2)) * 14.0).floor();
        let fh = 30.0 + (unit(hash(h, 3)) * 18.0).floor();
        let r = Rect::new(
            x + (unit(hash(h, 4)) * (PLOT - fw)).floor(),
            y + (unit(hash(h, 5)) * (PLOT - fh)).floor(),
            fw,
            fh,
        );
        if off_water(w, r) < 20.0 {
            continue;
        }
        let crop = match (season, hash(h, 1) % 5) {
            (Season::Winter, _) => Crop::Ploughed,
            (Season::Spring, 0..=1) => Crop::Cabbages,
            (Season::Spring, _) => Crop::Ploughed,
            (Season::Autumn, 0..=2) => Crop::Hay,
            (Season::Autumn, _) => Crop::Ploughed,
            (_, 0..=1) => Crop::Wheat,
            (_, 2) => Crop::Hay,
            (_, 3) => Crop::Cabbages,
            _ => Crop::Ploughed,
        };
        field(d, r, crop, season, h, id);
        if hash(h, 6).is_multiple_of(2) {
            hedge(d, r, season, h, id);
        }
    }
}

fn field(d: &mut DrawList, r: Rect, crop: Crop, season: Season, h: u32, id: u32) {
    let winter = season == Season::Winter;
    let (ground, row): ([Color; 4], Color) = match crop {
        Crop::Wheat => ([FIELD1, FIELD2, FIELD2, FIELD3], FIELD1),
        Crop::Hay => ([GRASS2, FIELD1, FIELD1, FIELD2], FIELD0),
        _ if winter => ([SNOW0, SNOW1, SNOW1, SNOW2], SNOW0),
        _ => ([SAND0, SAND0, SAND0, SAND1], WOOD0),
    };
    // Two passes, one a little shorter and wider, so the corners are not sharp.
    for (dx, dy) in [(0.0, 2.0), (2.0, 0.0)] {
        d.noise(
            Rect::new(r.x + dx, r.y + dy, r.w - 2.0 * dx, r.h - 2.0 * dy),
            &ground,
            4,
            h,
        )
        .octaves(2)
        .tag("field", id);
    }
    // The rows, along the field, their ends uneven.
    let mut k = 0u32;
    let mut y = r.y + 2.0;
    while y < r.bottom() - 2.0 {
        let a = 1.0 + f32::from((hash(h, 100 + k) % 4) as u8);
        let b = 1.0 + f32::from((hash(h, 200 + k) % 4) as u8);
        d.rect(Rect::new(r.x + a, y, r.w - a - b, 1.0), row)
            .tag("field", id);
        if crop == Crop::Cabbages {
            let mut x = r.x + 3.0;
            while x < r.right() - 4.0 {
                if !hash(h, k * 64 + x as u32).is_multiple_of(9) {
                    d.rect(Rect::new(x, y + 1.0, 3.0, 2.0), LEAF2)
                        .tag("field", id);
                    d.rect(Rect::new(x, y + 1.0, 2.0, 1.0), LEAF4)
                        .tag("field", id);
                }
                x += 5.0;
            }
        } else if crop == Crop::Ploughed && !winter {
            d.rect(Rect::new(r.x + a, y + 1.0, r.w - a - b, 1.0), SAND1)
                .tag("field", id);
        }
        y += 4.0;
        k += 1;
    }
    if crop == Crop::Hay {
        // Round bales left where they were rolled.
        for i in 0..3u32 {
            let q = hash(h, 300 + i);
            let bx = (r.x + 6.0 + unit(q) * (r.w - 18.0)).floor();
            let by = (r.y + 5.0 + i as f32 * (r.h - 14.0) / 3.0).floor();
            d.sprite("bale", vec2(bx + 2.0, by + 2.0))
                .blend(Blend::Darker)
                .tag("field", id);
            d.sprite("bale", vec2(bx, by)).tag("field", id);
        }
    }
}

/// A hedge along a field's far side and one end.
fn hedge(d: &mut DrawList, r: Rect, season: Season, h: u32, id: u32) {
    let (dark, mid, light) = match season {
        Season::Winter => (WOOD0, WOOD1, SNOW2),
        Season::Autumn => (LEAF1, FIELD0, FIELD1),
        _ => (LEAF1, LEAF2, LEAF3),
    };
    let mut clump = |x: f32, y: f32, k: u32| {
        let q = hash(h, 400 + k);
        let up = f32::from((q % 2) as u8);
        d.rect(Rect::new(x, y - up, 4.0, 4.0 + up), dark)
            .tag("hedge", id);
        d.rect(Rect::new(x, y - up, 4.0, 2.0), mid).tag("hedge", id);
        d.rect(
            Rect::new(x + f32::from((q >> 4) as u8 % 3), y - up, 2.0, 1.0),
            light,
        )
        .tag("hedge", id);
    };
    let mut x = r.x - 3.0;
    let mut k = 0;
    while x < r.right() {
        // A gap for the gate.
        if k != 3 + h % 4 {
            clump(x, r.y - 4.0, k);
        }
        x += 4.0;
        k += 1;
    }
    let mut y = r.y;
    while y < r.bottom() {
        clump(r.x - 4.0, y, k);
        y += 3.0;
        k += 1;
    }
}
