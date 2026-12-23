//! The pieces a boat can do without, and is better for: a hen coop, a
//! bookshelf, a bath and a box of flowers. A shipwright at a town sells the
//! plans of one, and from then on the crew can build as many as the player
//! marks out. What the plans are of at each town comes from the seed, all four
//! within four towns.
//!
//! The hens that scratch about by day and the butterflies over the flowers are
//! worked out from the time and kept nowhere.

use engine::prelude::*;
use engine::trig;

use crate::boat::{Boat, Room};
use crate::boat_draw::lift;
use crate::crew::Spot;
use crate::draw::fl;
use crate::river::{hash3, unit};
use crate::stores::Good;
use crate::weather::Season;
use crate::{Event, World};

/// The pieces built from plans, and what the plans cost.
pub const PLANS: [(Room, u32); 4] = [
    (Room::Flowers, 60),
    (Room::Shelf, 90),
    (Room::Coop, 120),
    (Room::Tub, 140),
];

/// Eggs a coop has by morning.
pub const EGGS: u32 = 2;
/// The most boxes of flowers that lighten the day.
const BLOOMS: usize = 3;

/// What the plans of `r` cost, for a piece that takes them.
pub fn price(r: Room) -> Option<u32> {
    PLANS.iter().find(|p| p.0 == r).map(|p| p.1)
}

/// Whether the crew know how to build `r`.
pub fn known(w: &World, r: Room) -> bool {
    price(r).is_none() || w.purse.plans.contains(&r)
}

/// The piece whose plans the town after landmark `n` sells.
pub fn at_town(seed: u32, n: u32) -> Room {
    let k = (n / 2) as usize;
    let lap = (k / PLANS.len()) as u32;
    let mut order: Vec<Room> = PLANS.iter().map(|p| p.0).collect();
    order.sort_by_key(|&r| hash3(seed ^ 0x91A5, lap, r as u32));
    order[k % PLANS.len()]
}

/// What flowers aboard do: everyone tires a little more slowly.
pub fn help(b: &Boat, h: &mut crate::crew::Help) {
    h.awake *= 1.0 + 0.05 * b.count(Room::Flowers).min(BLOOMS) as f32;
}

/// Whether a bookshelf is in reach of someone reading at `s`, and whether
/// there is a lantern by that shelf.
pub fn shelf_by(b: &Boat, s: Spot) -> Option<bool> {
    b.cells
        .iter()
        .filter(|c| c.room == Room::Shelf && c.floor == s.0)
        .filter(|c| (c.col - s.1).abs() <= 1 && (c.row - s.2).abs() <= 1)
        .map(|c| crate::pairs::partner(b, crate::pairs::Pair::Nook, c.spot()).is_some())
        .max()
}

/// About half past six the hens have laid.
pub fn lay(w: &mut World) {
    for c in w.boat.cells.iter_mut().filter(|c| c.room == Room::Coop) {
        c.fill = EGGS;
    }
}

/// One of the crew has reached into the coop at `s`: the eggs go in the larder.
pub fn gather(w: &mut World, who: u32, s: Spot, events: &mut Vec<Event>) {
    let Some(c) = w.boat.cell_mut(s.0, s.1, s.2) else {
        return;
    };
    let eggs = std::mem::take(&mut c.fill);
    let caps = crate::stores::caps(&w.boat);
    let got = w.stores.add(Good::Food, eggs, &caps);
    let pos = w.boat.cell_rect(s.1, s.2).center() - vec2(0.0, lift(s.0));
    events.push(Event::Egg { x: pos.x, y: pos.y });
    if got == 0 {
        // No room in the larder: they are breakfast, there and then.
        if let Some(m) = w.crew.iter_mut().find(|m| m.id == who) {
            m.food = (m.food + 0.3).min(1.0);
        }
        return;
    }
    w.flotsam.popups.push(crate::flotsam::Popup {
        pos,
        good: Good::Food,
        amount: got,
        age: 0,
    });
}

/// Steps a hen stays about one cell, and takes to get to the next.
const PECK: u64 = 420;
const STEPS: u64 = 80;

/// Whether the hens are out: by day, in the dry.
fn out(w: &World) -> bool {
    let (_, hour) = w.clock();
    (6.7..19.5).contains(&hour) && !w.weather().wet()
}

/// Something that strays about `yard` on floor `f`, where `id` says which: a
/// stop, then a short walk to the next. Where it is, whether it walks, whether
/// it faces right, and how many steps into the stop it is.
pub fn stray(w: &World, f: u8, yard: &[(i32, i32)], id: u32) -> (Vec2, bool, bool, u64) {
    let t = w.tick + u64::from(hash3(id, 1, 0x4E6) % 400);
    let turn = (t / PECK) as u32;
    let at = |n: u32| {
        let h = hash3(id, n, 0x4E7);
        let (x, y) = yard[h as usize % yard.len()];
        w.boat.cell_rect(x, y).center()
            + vec2(
                unit(hash3(h, 2, 0)) * 8.0 - 4.0,
                unit(hash3(h, 3, 0)) * 8.0 - 4.0,
            )
    };
    let (from, to) = (at(turn), at(turn + 1));
    let into = t % PECK;
    let walk = into.saturating_sub(PECK - STEPS);
    let going = walk > 0;
    let p = from + (to - from) * (walk as f32 / STEPS as f32) - vec2(0.0, lift(f));
    let right = if going {
        to.x >= from.x
    } else {
        hash3(id, turn, 0x4E8).is_multiple_of(2)
    };
    (p, going, right, into)
}

/// The bare deck within two cells of a place, where a creature may stray.
pub fn yard(b: &Boat, (f, col, row): Spot) -> Vec<(i32, i32)> {
    (-2..=2)
        .flat_map(|dr| (-2..=2).map(move |dc| (col + dc, row + dr)))
        .filter(|&(x, y)| b.cell(f, x, y).is_some_and(|o| o.room == Room::Deck))
        .collect()
}

/// The hens of floor `f`, scratching about the deck round their coop.
pub fn hens(w: &World, d: &mut DrawList, f: u8, off: Vec2) {
    use crate::colors::INK;
    if !out(w) {
        return;
    }
    let b = &w.boat;
    for c in b
        .cells
        .iter()
        .filter(|c| c.floor == f && c.room == Room::Coop)
    {
        let yard = yard(b, c.spot());
        if yard.is_empty() {
            continue;
        }
        for k in 0..2u32 {
            let id = (c.col * 64 + c.row * 4) as u32 + k;
            let (p, going, right, into) = stray(w, f, &yard, id);
            let p = fl(p + off);
            let frame = if going {
                [0, 2][(w.tick / 6 % 2) as usize]
            } else {
                // A peck or two, a look up.
                u32::from((into / 14) % 5 < 2)
            };
            d.rect(Rect::new(p.x - 3.0, p.y + 3.0, 7.0, 2.0), INK)
                .blend(Blend::Darker)
                .tag("hen_shadow", id);
            d.sprite("hen", p)
                .frame(frame)
                .flip_x(!right)
                .tag("hen", id);
        }
    }
}

/// Butterflies over the flowers of floor `f`, on a fair day out of winter.
pub fn butterflies(w: &World, d: &mut DrawList, f: u8, off: Vec2) {
    use crate::colors::{BLOOM1, FIRE2, WHITE};
    if !out(w) || w.season() == Season::Winter {
        return;
    }
    let up = off - vec2(0.0, lift(f));
    let boxes = (w.boat.cells.iter()).filter(|c| c.floor == f && c.room == Room::Flowers);
    for c in boxes {
        let mid = w.boat.cell_rect(c.col, c.row).center() + up;
        for k in 0..2u32 {
            let id = (c.col * 64 + c.row * 4) as u32 + k;
            let t = w.tick as f32 * 0.02 + id as f32 * 1.7;
            let p = fl(mid
                + vec2(
                    trig::sin(t) * 9.0 + trig::sin(t * 2.3) * 3.0,
                    trig::cos(t * 0.8) * 6.0 - 6.0 + trig::sin(t * 3.1) * 2.0,
                ));
            let color = [WHITE, FIRE2, BLOOM1][(id % 3) as usize];
            // Wings open and shut.
            let open = (w.tick / 6 + u64::from(id)).is_multiple_of(2);
            let wide = if open { 3.0 } else { 1.0 };
            let x = if open { p.x - 1.0 } else { p.x };
            d.rect(Rect::new(x, p.y, wide, 1.0), color)
                .tag("butterfly", id);
            if open {
                d.rect(Rect::new(p.x - 1.0, p.y - 1.0, 1.0, 1.0), color)
                    .tag("butterfly", id);
                d.rect(Rect::new(p.x + 1.0, p.y - 1.0, 1.0, 1.0), color)
                    .tag("butterfly", id);
            }
        }
    }
}

/// The near side of the bath over whoever sits in it, and the steam.
pub fn bath(w: &World, d: &mut DrawList, s: Spot, warm: bool, id: u32) {
    let r = w.boat.cell_rect(s.1, s.2);
    let p = fl(vec2(r.x, r.y - lift(s.0)));
    d.sprite("tub", p).frame(1).tag("bath", id);
    let puffs = if warm { 5 } else { 2 };
    for k in 0..puffs {
        let t = ((w.tick + k * 100 / puffs) % 100) as f32 / 100.0;
        let x = p.x + 3.0 + (k as f32 * 3.7) % 11.0 + trig::sin(t * 5.0 + k as f32) * 1.5;
        let y = p.y + 4.0 - t * 14.0;
        let a = (120.0 * (1.0 - t)) as u8;
        d.circle(fl(vec2(x, y)), 1.0 + t * 1.5, Color::rgba(230, 236, 240, a))
            .tag("steam", id);
    }
}
