//! Drawing the boat: its shadow on the water, the hull and deck, the rooms on
//! each floor, and the floors above lifted a little with their walls showing.

use engine::prelude::*;

use crate::World;
use crate::boat::{Boat, BoatCell, CELL, FLOOR_LIFT, Room};
use crate::colors::*;

/// How far up floor `f` is drawn.
pub fn lift(f: u8) -> f32 {
    FLOOR_LIFT * f as f32
}

/// The boat's whole draw: shadow, wake, then floor by floor from the bottom.
pub fn boat(w: &World, d: &mut DrawList) {
    let b = &w.boat;
    let shake = if b.since_knock < 12 { if b.since_knock % 4 < 2 { 1.0 } else { -1.0 } } else { 0.0 };
    let off = vec2(0.0, shake);
    wake(w, d);
    // The shadow of the whole boat on the water, taller with each floor.
    for c in b.hull() {
        let r = b.cell_rect(c.col, c.row);
        let tall = b.cells.iter().filter(|o| o.col == c.col && o.row == c.row).count() as f32;
        d.rect(Rect::new(r.x + 3.0, r.y + 3.0, r.w + tall, r.h + tall), INK).blend(Blend::Darker).tag("boat_shadow", 0);
    }
    let top = w.shown_floor();
    for f in 0..=b.top_floor() {
        if f > top {
            break;
        }
        floor(w, d, f, off);
        crew_on_floor(w, d, f, off);
    }
    // Floors above the one shown: only their outline, so the boat's size still reads.
    for c in b.cells.iter().filter(|c| c.floor > top) {
        let r = b.cell_rect(c.col, c.row);
        let r = Rect::new(r.x, r.y - lift(c.floor) + off.y, r.w, r.h);
        d.rect_outline(r, CLOTH0).tag("ghost_floor", c.floor as u32);
    }
}

/// Foam trailing behind the stern.
fn wake(w: &World, d: &mut DrawList) {
    let b = &w.boat;
    let hull = b.hull_rect();
    let t = w.tick as f32;
    let rows = (hull.h / 4.0) as i32;
    for i in 0..rows {
        let y = hull.y + 2.0 + i as f32 * 4.0;
        let wave = ((t * 0.7 + i as f32 * 13.0) % 30.0).floor();
        let len = 6.0 + ((i * 7) % 11) as f32 + wave * 0.4;
        let start = hull.x - 2.0 - wave;
        d.rect(Rect::new(start - len, y, len, 1.0), WATER4).tag("wake", i as u32);
    }
    d.rect(Rect::new(hull.right(), hull.y - 1.0, 3.0, hull.h + 2.0), FOAM).tag("bow_wave", 0);
}

fn is(b: &Boat, f: u8, col: i32, row: i32) -> bool {
    b.has(f, col, row)
}

/// One floor: the deck or roof of each cell, its rim, its walls and its rooms.
fn floor(w: &World, d: &mut DrawList, f: u8, off: Vec2) {
    let b = &w.boat;
    let up = vec2(0.0, -lift(f)) + off;
    let cells: Vec<&BoatCell> = b.cells.iter().filter(|c| c.floor == f).collect();
    // Shadows of this floor on the one below.
    if f > 0 {
        for c in &cells {
            let r = b.cell_rect(c.col, c.row);
            d.rect(Rect::new(r.x + 3.0, r.y - lift(f - 1) + off.y + 1.0, r.w, r.h), INK)
                .blend(Blend::Darker)
                .tag("floor_shadow", f as u32);
        }
    }
    // Walls: the face under a floor above the deck, where nothing on this floor is in front.
    if f > 0 {
        for c in &cells {
            if is(b, f, c.col, c.row + 1) {
                continue;
            }
            let r = b.cell_rect(c.col, c.row);
            let wall = Rect::new(r.x, r.bottom() - lift(f) + off.y, r.w, FLOOR_LIFT);
            d.rect(wall, WOOD1).tag("wall", f as u32);
            d.rect(Rect::new(wall.x, wall.y, wall.w, 1.0), WOOD0).tag("wall", f as u32);
            if (c.col + c.row) % 2 == 0 {
                d.rect(Rect::new(wall.x + 4.0, wall.y + 2.0, 4.0, 3.0), FIRE2).tag("window", f as u32);
            }
        }
    }
    for c in &cells {
        let r = b.cell_rect(c.col, c.row);
        let r = Rect::new(r.x + up.x, r.y + up.y, r.w, r.h);
        if f > 0 && c.room == Room::Cabin {
            roof(d, b, c, r);
        } else {
            deck(d, r, c, f);
        }
    }
    // Rims: a dark edge where the floor ends.
    for c in &cells {
        let r = b.cell_rect(c.col, c.row);
        let r = Rect::new(r.x + up.x, r.y + up.y, r.w, r.h);
        let rim = if f == 0 { WOOD0 } else { WOOD1 };
        if !is(b, f, c.col, c.row - 1) {
            d.rect(Rect::new(r.x, r.y, r.w, 2.0), rim).tag("rim", f as u32);
        }
        if !is(b, f, c.col, c.row + 1) {
            d.rect(Rect::new(r.x, r.bottom() - 2.0, r.w, 2.0), rim).tag("rim", f as u32);
        }
        if !is(b, f, c.col - 1, c.row) {
            d.rect(Rect::new(r.x, r.y, 2.0, r.h), rim).tag("rim", f as u32);
        }
        if !is(b, f, c.col + 1, c.row) {
            if f == 0 {
                // The prow: a thicker rounded edge facing downstream.
                d.rect(Rect::new(r.right() - 1.0, r.y, 3.0, r.h), WOOD1).tag("prow", 0);
                d.rect(Rect::new(r.right() + 2.0, r.y + 1.0, 1.0, r.h - 2.0), WOOD0).tag("prow", 0);
            } else {
                d.rect(Rect::new(r.right() - 2.0, r.y, 2.0, r.h), rim).tag("rim", f as u32);
            }
        }
    }
    for c in &cells {
        let r = b.cell_rect(c.col, c.row);
        let r = Rect::new(r.x + up.x, r.y + up.y, r.w, r.h);
        room(w, d, r, c);
        if c.leak > 0 {
            leak(w, d, r, c);
        }
    }
}

/// A plank deck.
fn deck(d: &mut DrawList, r: Rect, c: &BoatCell, f: u8) {
    let (base, line) = if f == 0 { (WOOD2, WOOD1) } else { (WOOD3, WOOD2) };
    d.rect(r, base).tag("deck", f as u32);
    let mut y = r.y + 3.0;
    while y < r.bottom() {
        d.rect(Rect::new(r.x, y, r.w, 1.0), line).tag("deck", f as u32);
        y += 4.0;
    }
    // Plank ends, staggered.
    let seam = if (c.row + c.col) % 2 == 0 { 4.0 } else { 9.0 };
    d.rect(Rect::new(r.x + seam, r.y, 1.0, 3.0), line).tag("deck", f as u32);
}

/// A cabin roof: two slopes meeting along the boat.
fn roof(d: &mut DrawList, b: &Boat, c: &BoatCell, r: Rect) {
    d.rect(r, ROOF2).tag("roof", c.floor as u32);
    d.rect(Rect::new(r.x, r.y + r.h * 0.5, r.w, r.h * 0.5), ROOF1).tag("roof", c.floor as u32);
    let mut x = r.x + 2.0;
    while x < r.right() {
        d.rect(Rect::new(x, r.y, 1.0, r.h), ROOF1).tag("roof", c.floor as u32);
        x += 4.0;
    }
    if !b.has(c.floor, c.col, c.row - 1) || !b.has(c.floor, c.col, c.row + 1) {
        d.rect(Rect::new(r.x, r.y + r.h * 0.5 - 1.0, r.w, 1.0), ROOF0).tag("roof", c.floor as u32);
    }
}

/// A room on its cell.
pub fn room(w: &World, d: &mut DrawList, r: Rect, c: &BoatCell) {
    let center = r.center();
    let f = c.floor as u32;
    match c.room {
        Room::Deck | Room::Cabin => {}
        Room::Crate => {
            d.rect(Rect::new(r.x + 2.0, r.y + 2.0, 8.0, 8.0), WOOD3).tag("crate", f);
            d.rect_outline(Rect::new(r.x + 2.0, r.y + 2.0, 8.0, 8.0), WOOD1).tag("crate", f);
            d.line(vec2(r.x + 3.0, r.y + 3.0), vec2(r.x + 8.0, r.y + 8.0), WOOD1).tag("crate", f);
        }
        Room::Barrel => {
            d.circle(center, 5.0, WOOD1).tag("barrel", f);
            d.circle(center, 4.0, WOOD3).tag("barrel", f);
            let full = c.fill > 0;
            d.circle(center, 3.0, if full { WATER3 } else { WOOD0 }).tag("barrel", f);
        }
        Room::Fishing => {
            d.rect(Rect::new(r.x + 3.0, r.y + 4.0, 4.0, 4.0), WOOD3).tag("fishing", f);
            let t = w.tick as f32 / 60.0;
            let tip = vec2(r.right() + 7.0, r.bottom() + 6.0 + trig::sin(t * 1.3 + r.x * 0.1));
            d.line(vec2(r.x + 6.0, r.y + 6.0), tip, WOOD4).tag("fishing", f);
            d.rect(Rect::new(tip.x, tip.y + 4.0, 1.0, 1.0), ROOF3).tag("bobber", f);
        }
        Room::Planter => {
            d.rect(Rect::new(r.x + 1.0, r.y + 1.0, 10.0, 10.0), WOOD1).tag("planter", f);
            d.rect(Rect::new(r.x + 2.0, r.y + 2.0, 8.0, 8.0), SAND0).tag("planter", f);
            let grown = (c.fill / 600).min(3);
            for i in 0..4 {
                let p = vec2(r.x + 3.5 + (i % 2) as f32 * 4.0, r.y + 3.5 + (i / 2) as f32 * 4.0);
                if grown > 0 {
                    d.circle(p, grown as f32 * 0.7, if grown >= 3 { LEAF4 } else { LEAF3 }).tag("planter", f);
                }
            }
        }
        Room::Bed => {
            d.rect(Rect::new(r.x + 1.0, r.y + 2.0, 10.0, 8.0), WOOD1).tag("bed", f);
            d.rect(Rect::new(r.x + 2.0, r.y + 3.0, 8.0, 6.0), CLOTH1).tag("bed", f);
            d.rect(Rect::new(r.x + 2.0, r.y + 3.0, 3.0, 6.0), CLOTH2).tag("bed", f);
        }
        Room::Stove => {
            d.rect(Rect::new(r.x + 2.0, r.y + 2.0, 8.0, 8.0), STONE0).tag("stove", f);
            d.rect(Rect::new(r.x + 3.0, r.y + 3.0, 6.0, 6.0), STONE1).tag("stove", f);
            if w.stove_lit() {
                let flick = if (w.tick / 6).is_multiple_of(2) { FIRE1 } else { FIRE2 };
                d.rect(Rect::new(r.x + 4.0, r.y + 4.0, 4.0, 4.0), flick).tag("stove", f);
            }
        }
        Room::Workbench => {
            d.rect(Rect::new(r.x + 1.0, r.y + 3.0, 10.0, 6.0), WOOD3).tag("workbench", f);
            d.rect(Rect::new(r.x + 2.0, r.y + 4.0, 3.0, 2.0), STONE2).tag("workbench", f);
            d.rect(Rect::new(r.x + 7.0, r.y + 5.0, 2.0, 3.0), STONE1).tag("workbench", f);
        }
        Room::Sail => {
            d.circle(center, 2.0, WOOD0).tag("mast", f);
            let billow = if (w.tick / 50).is_multiple_of(2) { 0.0 } else { 1.0 };
            d.rect(Rect::new(r.x + 5.0 + billow, r.y - 6.0, 3.0, r.h + 12.0), CLOTH2).tag("sail", f);
            d.rect(Rect::new(r.x + 7.0 + billow, r.y - 6.0, 1.0, r.h + 12.0), CLOTH1).tag("sail", f);
        }
        Room::Lantern => {
            d.circle(center, 2.5, WOOD0).tag("lantern", f);
            d.circle(center, 1.5, FIRE2).tag("lantern", f);
        }
        Room::Stairs => {
            for i in 0..4 {
                let y = r.y + 1.0 + i as f32 * 3.0;
                d.rect(Rect::new(r.x + 2.0, y, 8.0, 2.0), if i % 2 == 0 { WOOD3 } else { WOOD4 }).tag("stairs", f);
            }
        }
        Room::Lookout => {
            d.circle(center, 5.0, WOOD1).tag("lookout", f);
            d.circle(center, 4.0, WOOD3).tag("lookout", f);
            d.rect(Rect::new(center.x - 0.5, center.y - 8.0, 1.0, 6.0), WOOD0).tag("lookout", f);
            let wave = if (w.tick / 20).is_multiple_of(2) { 0.0 } else { 1.0 };
            d.rect(Rect::new(center.x + 0.5, center.y - 8.0 + wave, 4.0, 2.0), ROOF2).tag("flag", f);
        }
    }
}

/// Water on the deck of a leaking cell.
fn leak(w: &World, d: &mut DrawList, r: Rect, c: &BoatCell) {
    let t = (w.tick / 15) as u32;
    for i in 0..c.leak as u32 {
        let x = r.x + 2.0 + ((i * 5 + t) % 7) as f32;
        let y = r.y + 3.0 + ((i * 3) % 6) as f32;
        d.rect(Rect::new(x, y, 3.0, 2.0), WATER3).tag("leak", c.floor as u32);
    }
}

/// The world point of a cell's middle on its floor, as drawn.
pub fn cell_center(b: &Boat, floor: u8, col: i32, row: i32) -> Vec2 {
    b.cell_rect(col, row).center() - vec2(0.0, lift(floor)) + vec2(0.0, CELL * 0.0)
}

const SKIN: [Color; 4] = [Color::hex(0xf1c7a0), Color::hex(0xd59a6a), Color::hex(0xa8683f), Color::hex(0x6e4128)];
const HAIR: [Color; 5] =
    [Color::hex(0x2a1d16), Color::hex(0x5a3820), Color::hex(0xb07a3a), Color::hex(0xd8c070), Color::hex(0x8a8a8a)];
const SHIRT: [Color; 6] = [
    Color::hex(0x3a6ea5),
    Color::hex(0xb8453a),
    Color::hex(0x4f8a4a),
    Color::hex(0xd8a640),
    Color::hex(0x7a4f9a),
    Color::hex(0xe0ddd0),
];

/// The crew standing, walking, working or asleep on floor `f`, seen from above.
fn crew_on_floor(w: &World, d: &mut DrawList, f: u8, off: Vec2) {
    for m in w.crew.iter().filter(|m| m.floor == f) {
        let p = crate::draw::fl(m.world(&w.boat) + off);
        let skin = SKIN[(m.look % 4) as usize];
        let hair = HAIR[((m.look / 4) % 5) as usize];
        let shirt = SHIRT[((m.look / 20) % 6) as usize];
        let id = m.id;
        let asleep = m.job == crate::crew::Job::Sleep && m.path.is_empty();
        if asleep {
            // Lying down, head toward the pillow end, a blanket over them.
            d.rect(Rect::new(p.x - 4.0, p.y - 2.0, 8.0, 4.0), shirt).tag("crew", id);
            d.rect(Rect::new(p.x - 1.0, p.y - 2.0, 5.0, 4.0), CLOTH1).tag("crew", id);
            d.circle(p + vec2(-4.0, 0.0), 2.0, skin).tag("crew", id);
            d.rect(Rect::new(p.x - 6.0, p.y - 2.0, 2.0, 4.0), hair).tag("crew", id);
            if (w.tick / 40).is_multiple_of(3) {
                d.text(p + vec2(2.0, -12.0), "z", WHITE).tag("zzz", id);
            }
            continue;
        }
        let walking = !m.path.is_empty();
        let step = if walking && (w.tick / 8 + u64::from(id)).is_multiple_of(2) { 1.0 } else { 0.0 };
        d.circle(p + vec2(1.0, 2.0), 3.0, INK).blend(Blend::Darker).tag("crew_shadow", id);
        // Shoulders, then the head with its hair, seen from above.
        d.rect(Rect::new(p.x - 3.0, p.y - 2.0 + step, 6.0, 4.0), shirt).tag("crew", id);
        d.rect(Rect::new(p.x - 3.0, p.y + 1.0 + step, 6.0, 1.0), INK).blend(Blend::Darker).tag("crew", id);
        d.circle(p + vec2(0.0, -1.0), 2.0, skin).tag("crew", id);
        d.rect(Rect::new(p.x - 2.0, p.y - 3.0, 4.0, 2.0), hair).tag("crew", id);
        if m.job == crate::crew::Job::Fish && m.path.is_empty() {
            let t = w.tick as f32 / 60.0 + id as f32;
            let tip = p + vec2(9.0, 9.0 + trig::sin(t * 1.7));
            d.line(p + vec2(2.0, 1.0), tip, WOOD4).tag("rod", id);
            d.rect(Rect::new(tip.x + 1.0, tip.y + 4.0, 1.0, 1.0), ROOF3).tag("bobber", id);
        }
        if m.job == crate::crew::Job::Repair && m.path.is_empty() && (w.tick / 10).is_multiple_of(2) {
            d.rect(Rect::new(p.x + 3.0, p.y - 3.0, 2.0, 2.0), STONE3).tag("hammer", id);
        }
        if m.food.min(m.water) < 0.12 {
            d.text(p + vec2(-3.0, -14.0), "!", FIRE2).tag("need", id);
        }
    }
}
