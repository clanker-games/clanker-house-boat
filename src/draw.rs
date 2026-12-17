//! Drawing the land, the water and what is on them. Everything here is worked
//! out from the river's seed and the camera, so none of it is kept in the state.

use engine::prelude::*;

use crate::colors::*;
use crate::river::{REACH, River, Region, hash, hash3, index_of, unit};
use crate::{VIEW_H, VIEW_W, World};

/// The width of a strip of water, in pixels.
const STRIP: f32 = 2.0;

/// The land's colors in a region, dark to light: the main tone is repeated so it
/// covers most of the ground.
fn land_colors(region: Region) -> [Color; 5] {
    match region {
        Region::Highland => [GRASS0, GRASS1, GRASS1, GRASS1, GRASS2],
        Region::Pines => [GRASS0, GRASS0, GRASS1, GRASS1, GRASS1],
        Region::Farmland => [GRASS1, GRASS2, GRASS2, GRASS2, GRASS3],
        Region::Town => [GRASS1, GRASS2, GRASS2, GRASS2, GRASS3],
        Region::Marsh => [MARSH0, MARSH1, MARSH1, MARSH2, MARSH2],
        Region::Delta => [SAND1, SAND2, SAND2, SAND2, SAND3],
    }
}

/// The bank's colors: the strip between grass and water.
fn bank_colors(region: Region) -> (Color, Color) {
    match region {
        Region::Highland => (STONE1, STONE2),
        Region::Pines => (SAND0, SAND1),
        Region::Farmland => (SAND1, SAND2),
        Region::Town => (STONE1, STONE2),
        Region::Marsh => (MARSH0, MARSH1),
        Region::Delta => (SAND2, SAND3),
    }
}

/// The world, in the order it stacks: land, water, rocks, the boat, trees, lights.
pub fn world(w: &World, d: &mut DrawList) {
    let cam = w.camera;
    d.clear(GRASS1);
    d.camera(cam);
    land(w, d);
    water(w, d);
    ripples(w, d);
    rocks(w, d);
    crate::boat_draw::boat(w, d);
    trees(w, d);
}

/// The ground of each region the screen shows.
fn land(w: &World, d: &mut DrawList) {
    let cam = w.camera;
    let size = crate::river::MILE * crate::river::REGION_MILES;
    let first = index_of(cam.x.max(0.0), size);
    let last = index_of((cam.x + VIEW_W).max(0.0), size);
    for n in first..=last {
        let region = w.river.region(n as f32 * size + 1.0);
        let colors = land_colors(region);
        let x0 = (n as f32 * size).max(cam.x - 40.0);
        let x1 = ((n + 1) as f32 * size).min(cam.x + VIEW_W + 40.0);
        if n == first {
            d.noise(Rect::new(x0, cam.y - 8.0, x1 - x0, VIEW_H + 16.0), &colors, 12, w.river.seed)
                .octaves(3)
                .tag("land", n as u32);
        } else {
            // A ragged edge between regions, row by row.
            let mut y = (cam.y / 8.0).floor() * 8.0;
            while y < cam.y + VIEW_H + 8.0 {
                let jitter = unit(hash3(w.river.seed, n as u32, (y / 8.0) as i32 as u32)) * 48.0 - 24.0;
                let start = x0 + jitter;
                d.noise(Rect::new(start, y, x1 - start, 8.0), &colors, 12, w.river.seed)
                    .octaves(3)
                    .tag("land", n as u32);
                y += 8.0;
            }
        }
    }
    fields_and_houses(w, d);
}

/// Strips of water across the screen, each from bank to bank.
fn water(w: &World, d: &mut DrawList) {
    let cam = w.camera;
    let river = &w.river;
    let mut x = (cam.x / STRIP).floor() * STRIP;
    while x < cam.x + VIEW_W + STRIP {
        let mid = x + STRIP * 0.5;
        let c = river.center(mid);
        let hw = river.half_width(mid);
        let col = (x / STRIP) as i32 as u32;
        let jt = unit(hash(river.seed ^ 0xE1, col)) * 2.0;
        let jb = unit(hash(river.seed ^ 0xE2, col)) * 2.0;
        let top = c - hw;
        let bottom = c + hw;
        let region = river.region_mixed(mid, top);
        let (bank_dark, bank_light) = bank_colors(region);
        // The bank: a lip of sand or stone on each side.
        d.rect(Rect::new(x, top - 7.0 - jt, STRIP, 7.0 + jt), bank_light).tag("bank", 0);
        d.rect(Rect::new(x, top - 2.0, STRIP, 2.0), bank_dark).tag("bank", 0);
        d.rect(Rect::new(x, bottom, STRIP, 6.0 + jb), bank_light).tag("bank", 1);
        d.rect(Rect::new(x, bottom + 4.0 + jb, STRIP, 2.0), bank_dark).tag("bank", 1);
        // The water, shallow at the edges and deep in the middle.
        d.rect(Rect::new(x, top, STRIP, bottom - top), WATER3).tag("water", 0);
        let mid_in = hw * 0.18 + jt;
        d.rect(Rect::new(x, top + mid_in, STRIP, (bottom - top) - mid_in * 2.0), WATER2).tag("water", 1);
        let deep_in = hw * 0.45 + jb;
        if bottom - top > deep_in * 2.0 {
            d.rect(Rect::new(x, top + deep_in, STRIP, (bottom - top) - deep_in * 2.0), WATER1).tag("water", 2);
        }
        // Foam where the water meets the bank, broken.
        let h = hash(river.seed ^ 0xF0, col);
        if !h.is_multiple_of(5) {
            d.rect(Rect::new(x, top, STRIP, 1.0), FOAM).tag("foam", 0);
        }
        if !(h >> 4).is_multiple_of(5) {
            d.rect(Rect::new(x, bottom - 1.0, STRIP, 1.0), WATER4).tag("foam", 1);
        }
        x += STRIP;
    }
}

/// Short streaks on the water that come and go and drift with the current.
fn ripples(w: &World, d: &mut DrawList) {
    let cam = w.camera;
    let river = &w.river;
    let (cw, ch) = (28.0, 9.0);
    let t = w.tick as f32 / 60.0;
    let c0 = index_of(cam.x - cw, cw);
    let c1 = index_of(cam.x + VIEW_W, cw);
    let r0 = index_of(cam.y, ch);
    let r1 = index_of(cam.y + VIEW_H, ch);
    for cx in c0..=c1 {
        for cy in r0..=r1 {
            let h = hash3(river.seed ^ 0xD5, cx as u32, cy as u32);
            if unit(h) > 0.4 {
                continue;
            }
            let period = 1.6 + unit(hash(h, 1)) * 1.6;
            let phase = (t / period + unit(hash(h, 2))).fract();
            if phase > 0.7 {
                continue;
            }
            let len = 3.0 + (unit(hash(h, 3)) * 6.0).floor();
            let x = cx as f32 * cw + unit(hash(h, 4)) * (cw - len) + phase * 10.0 * river.current(cx as f32 * cw);
            let y = cy as f32 * ch + (unit(hash(h, 5)) * (ch - 1.0)).floor();
            let edge = river.half_width(x) - 6.0;
            let off = y - river.center(x);
            if off.abs() > edge {
                continue;
            }
            let color = if off.abs() > edge * 0.55 || (phase > 0.2 && phase < 0.5) { WATER4 } else { WATER3 };
            d.rect(Rect::new(x.floor(), y, len, 1.0), color).tag("ripple", 0);
        }
    }
}

/// Rocks of the rapids, with their foam.
fn rocks(w: &World, d: &mut DrawList) {
    let cam = w.camera;
    let rocks = w.river.rocks_between(cam.x - 20.0, cam.x + VIEW_W + 20.0);
    let t = w.tick as f32 / 60.0;
    for (i, rock) in rocks.iter().enumerate() {
        let p = rock.pos;
        let r = rock.radius;
        let tail = 6.0 + (trig::sin(t * 3.0 + i as f32) + 1.0) * 3.0;
        d.rect(Rect::new(p.x, p.y - 1.0, r + tail, 2.0), WATER4).tag("rock_foam", i as u32);
        d.circle(p, r + 2.0, FOAM).tag("rock_foam", i as u32);
    }
    for (i, rock) in rocks.iter().enumerate() {
        d.circle(rock.pos + vec2(2.0, 2.0), rock.radius, WATER0).tag("rock_shadow", i as u32);
    }
    for (i, rock) in rocks.iter().enumerate() {
        let p = rock.pos;
        let r = rock.radius;
        d.circle(p, r, STONE1).tag("rock", i as u32);
        d.circle(p + vec2(-r * 0.25, -r * 0.25), r * 0.65, STONE2).tag("rock", i as u32);
        d.circle(p + vec2(-r * 0.4, -r * 0.4), (r * 0.25).max(1.0), STONE3).tag("rock", i as u32);
    }
}

/// A tree or bush on land: where, how big, which kind.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tree {
    pub pos: Vec2,
    pub radius: f32,
    pub pine: bool,
    pub tint: u32,
}

/// How thick trees grow in a region, and whether they are pines.
fn tree_kind(region: Region) -> (f32, f32) {
    match region {
        Region::Highland => (0.38, 0.9),
        Region::Pines => (0.55, 0.85),
        Region::Farmland => (0.1, 0.0),
        Region::Town => (0.08, 0.0),
        Region::Marsh => (0.14, 0.0),
        Region::Delta => (0.05, 0.0),
    }
}

/// The trees in a world box, from the seed.
pub fn trees_in(river: &River, area: Rect) -> Vec<Tree> {
    let size = 20.0;
    let mut out = Vec::new();
    for cx in index_of(area.x, size)..=index_of(area.right(), size) {
        for cy in index_of(area.y, size)..=index_of(area.bottom(), size) {
            let h = hash3(river.seed ^ 0x7EE, cx as u32, cy as u32);
            let x = cx as f32 * size + unit(hash(h, 1)) * size;
            let y = cy as f32 * size + unit(hash(h, 2)) * size;
            let region = river.region(x);
            let (thick, pine) = tree_kind(region);
            let away = (y - river.center(x)).abs() - river.half_width(x);
            // Fewer right at the water, more further back.
            let near = (away / 80.0).clamp(0.3, 1.0);
            if unit(h) > thick * near {
                continue;
            }
            let pine = unit(hash(h, 3)) < pine;
            let radius = if pine { 4.0 + unit(hash(h, 4)) * 3.0 } else { 6.0 + unit(hash(h, 4)) * 5.0 };
            if away < radius + 6.0 {
                continue;
            }
            out.push(Tree { pos: vec2(x.floor(), y.floor()), radius, pine, tint: hash(h, 5) % 3 });
        }
    }
    out
}

fn trees(w: &World, d: &mut DrawList) {
    let cam = w.camera;
    let area = Rect::new(cam.x - 20.0, cam.y - 20.0, VIEW_W + 40.0, VIEW_H + 40.0);
    let trees = trees_in(&w.river, area);
    for (i, t) in trees.iter().enumerate() {
        d.circle(t.pos + vec2(3.0, 3.0), t.radius, INK).blend(Blend::Darker).tag("tree_shadow", i as u32);
    }
    for (i, t) in trees.iter().enumerate() {
        let r = t.radius;
        let p = t.pos;
        if t.pine {
            d.circle(p, r, LEAF1).tag("tree", i as u32);
            d.circle(p + vec2(-0.5, -0.5), r * 0.7, LEAF2).tag("tree", i as u32);
            d.circle(p + vec2(-1.0, -1.0), r * 0.35, LEAF3).tag("tree", i as u32);
        } else {
            let (dark, mid, light) = match t.tint {
                0 => (LEAF1, LEAF2, LEAF3),
                1 => (LEAF1, LEAF3, LEAF4),
                _ => (LEAF0, LEAF2, LEAF3),
            };
            d.circle(p, r, dark).tag("tree", i as u32);
            d.circle(p + vec2(-r * 0.15, -r * 0.2), r * 0.75, mid).tag("tree", i as u32);
            d.circle(p + vec2(-r * 0.35, -r * 0.4), r * 0.35, light).tag("tree", i as u32);
        }
    }
}

/// Fields in farmland and houses in the town, back from the water.
fn fields_and_houses(w: &World, d: &mut DrawList) {
    let cam = w.camera;
    let river = &w.river;
    let size = 56.0;
    for cx in index_of(cam.x - size, size)..=index_of(cam.x + VIEW_W, size) {
        for cy in index_of(cam.y - size, size)..=index_of(cam.y + VIEW_H, size) {
            let x = cx as f32 * size;
            let y = cy as f32 * size;
            let region = river.region(x + size * 0.5);
            let h = hash3(river.seed ^ 0xFA, cx as u32, cy as u32);
            let near = |px: f32, py: f32| (py - river.center(px)).abs() - river.half_width(px);
            match region {
                Region::Farmland => {
                    if unit(h) > 0.55 {
                        continue;
                    }
                    let (fw, fh) = (size - 6.0, size - 10.0);
                    if near(x, y + fh * 0.5).min(near(x + fw, y + fh * 0.5)) < fh * 0.5 + 18.0 {
                        continue;
                    }
                    let (dark, light) = match hash(h, 1) % 3 {
                        0 => (FIELD1, FIELD2),
                        1 => (FIELD2, FIELD3),
                        _ => (GRASS2, GRASS3),
                    };
                    d.rect(Rect::new(x + 3.0, y + 5.0, fw, fh), dark).tag("field", 0);
                    let mut row = y + 6.0;
                    while row < y + 5.0 + fh - 1.0 {
                        d.rect(Rect::new(x + 4.0, row, fw - 2.0, 1.0), light).tag("field", 0);
                        row += 3.0;
                    }
                }
                Region::Town => {
                    if unit(h) > 0.6 {
                        continue;
                    }
                    let hw = 18.0 + (unit(hash(h, 2)) * 14.0).floor();
                    let hh = 14.0 + (unit(hash(h, 3)) * 8.0).floor();
                    let hx = x + unit(hash(h, 4)) * (size - hw);
                    let hy = y + unit(hash(h, 5)) * (size - hh);
                    if near(hx, hy + hh * 0.5).min(near(hx + hw, hy + hh * 0.5)) < hh * 0.5 + 10.0 {
                        continue;
                    }
                    house(d, Rect::new(hx.floor(), hy.floor(), hw, hh), hash(h, 6));
                }
                _ => {}
            }
        }
    }
}

/// A house from above: a pitched roof in two shades and a chimney.
pub fn house(d: &mut DrawList, r: Rect, h: u32) {
    d.rect(Rect::new(r.x + 3.0, r.y + 3.0, r.w, r.h), INK).blend(Blend::Darker).tag("house", 0);
    let (dark, light) = if h.is_multiple_of(2) { (ROOF1, ROOF2) } else { (STONE1, STONE2) };
    d.rect(r, light).tag("house", 0);
    d.rect(Rect::new(r.x, r.y + (r.h * 0.5).floor(), r.w, (r.h * 0.5).ceil()), dark).tag("house", 0);
    d.rect(Rect::new(r.x, r.y + (r.h * 0.5).floor() - 1.0, r.w, 1.0), ROOF0).tag("house", 0);
    d.rect(Rect::new(r.x + r.w * 0.7, r.y + 2.0, 3.0, 3.0), STONE0).tag("house", 0);
}

/// The reach number at the middle of the screen, for the HUD.
pub fn reach_on_screen(w: &World) -> i32 {
    index_of(w.camera.x + VIEW_W * 0.5, REACH)
}

/// The line across the top: where the boat is and who has the helm.
pub fn hud(w: &World, d: &mut DrawList) {
    d.camera(Vec2::ZERO);
    let region = w.river.region(w.boat.center().x);
    let mile = format!("MILE {:.1}  {}", w.mile(), region.name().to_uppercase());
    d.rect(Rect::new(0.0, 0.0, crate::VIEW_W, 12.0), INK).blend(Blend::Darker).tag("hud", 0);
    d.text(vec2(4.0, 2.0), mile, WHITE).tag("hud", 0);
    let helm = if w.helm_is_auto() { "HELM: AUTO" } else { "HELM: YOU" };
    d.text(vec2(crate::VIEW_W - 8.0 * helm.len() as f32 - 4.0, 2.0), helm, if w.helm_is_auto() { FIELD3 } else { WHITE })
        .tag("hud", 1);
}
