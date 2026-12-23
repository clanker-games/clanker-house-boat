//! Midwinter, once a year, in the middle of the snow. In the morning someone
//! sets a little tree on deck with presents under it. Of an evening the crew
//! sit round it, and at seven each of them has something from a shipmate, made
//! or found along the way. The tree stands one day more.

use engine::prelude::*;

use crate::birthday::year;
use crate::boat::Room;
use crate::colors::*;
use crate::crew::Spot;
use crate::draw::fl;
use crate::growth::{Pop, points};
use crate::river::hash3;
use crate::{Event, World};

/// The hour the tree goes up, and the hour of the presents.
pub const UP: f32 = 8.0;
pub const GIFTS: f32 = 19.0;

const THINGS: [&str; 12] = [
    "a carved duck",
    "a wool scarf",
    "a tin whistle",
    "a painted cup",
    "a jar of honey",
    "warm socks",
    "a bag of walnuts",
    "a rope mat",
    "a brass button",
    "a little kite",
    "a new pipe",
    "a candle",
];

/// The day of the year it falls on, from 0: the middle of the winter.
pub fn day_of(w: &World) -> u32 {
    let days = year(w) / 4;
    2 * days + days / 2
}

/// Whether today is midwinter.
pub fn today(w: &World) -> bool {
    (w.clock().0 - 1) % year(w) == day_of(w)
}

/// Whether the presents have been given, and the tree still stands.
pub fn given(w: &World) -> bool {
    tree(w).is_some() && (!today(w) || w.clock().1 >= GIFTS)
}

/// Why `m` is glad, when they are: a wish that came true in the last days, or
/// else what they had at midwinter.
pub fn why_glad(w: &World, m: &crate::crew::Member) -> &'static str {
    let day = w.clock().0;
    let wished = (w.wishes.had.iter()).any(|&(who, on)| who == m.id && day <= on + 3);
    if wished || day <= day_of(w) {
        "glad: a wish came true"
    } else {
        "glad of a present"
    }
}

/// The deck cell the tree stands on while it does: the bare cell under the
/// open sky with the most room to sit round it, not the snowman's.
pub fn tree(w: &World) -> Option<(i32, i32)> {
    let (day, hour) = w.clock();
    let since = ((day - 1) % year(w)).checked_sub(day_of(w))?;
    if since > 1 || (since == 0 && hour < UP) || w.crew.is_empty() {
        return None;
    }
    let b = &w.boat;
    let bare = |c: &&crate::boat::BoatCell| {
        c.floor == 0 && c.room == Room::Deck && b.cell(1, c.col, c.row).is_none()
    };
    let snowman = crate::boat_draw::snowman_cell(w);
    let mut out: Vec<(i32, i32)> = (b.cells.iter().filter(bare))
        .map(|c| (c.col, c.row))
        .collect();
    if out.len() > 1 {
        out.retain(|&c| Some(c) != snowman);
    }
    let clear =
        |(c, r): (i32, i32)| snowman.is_none_or(|(x, y)| (x - c).abs() > 1 || (y - r).abs() > 1);
    (out.into_iter()).max_by_key(|&t| (clear(t), around(w, t).len(), -t.0, -t.1))
}

/// Where they sit round it.
pub fn around(w: &World, (col, row): (i32, i32)) -> Vec<Spot> {
    let sides = [
        (0, 1),
        (-1, 0),
        (1, 0),
        (-1, 1),
        (1, 1),
        (0, -1),
        (-1, -1),
        (1, -1),
    ];
    (sides.into_iter())
        .map(|(c, r)| (col + c, row + r))
        .filter(|&(c, r)| {
            (w.boat.cell(0, c, r)).is_some_and(|c| {
                c.room.walkable()
                    && !matches!(
                        c.room,
                        Room::Stairs | Room::Lantern | Room::Bed | Room::Bunk
                    )
            })
        })
        .map(|(c, r)| (0, c, r))
        .collect()
}

/// Whether the clock has just come to `hour`.
fn struck(w: &mut World, hour: f32) -> bool {
    if w.clock().1 < hour || w.tick == 0 {
        return false;
    }
    w.tick -= 1;
    let (day, before) = w.clock();
    w.tick += 1;
    before < hour && day == w.clock().0
}

pub fn step(w: &mut World, events: &mut Vec<Event>) {
    if !today(w) || w.crew.is_empty() {
        return;
    }
    if struck(w, UP) {
        let who = w.crew[w.clock().0 as usize % w.crew.len()].name();
        w.say(if tree(w).is_some() {
            format!("Midwinter. {who} sets a little tree on deck.")
        } else {
            format!("Midwinter. {who} hangs a green branch by the door.")
        });
    }
    if struck(w, GIFTS) {
        presents(w);
        events.push(Event::Birthday);
    }
}

/// Who gives to whom: round the crew, each to one other, so nobody goes
/// without. The first gives to the one they like best.
pub fn round(w: &World) -> Vec<(u32, u32)> {
    let mut left: Vec<u32> = w.crew.iter().map(|m| m.id).collect();
    if left.len() < 2 {
        return Vec::new();
    }
    let first = left.remove(0);
    let (mut from, mut out) = (first, Vec::new());
    while !left.is_empty() {
        let k = (0..left.len())
            .max_by_key(|&k| (points(&w.growth.bonds, from, left[k]), left.len() - k))
            .unwrap_or(0);
        let to = left.remove(k);
        out.push((from, to));
        from = to;
    }
    out.push((from, first));
    out
}

fn presents(w: &mut World) {
    let day = w.tuning.day.length;
    let on = w.clock().0;
    let given = round(w);
    if given.is_empty() {
        w.say("Midwinter evening, a candle and the river. That is present enough.");
    }
    for (k, &(from, to)) in given.iter().enumerate() {
        w.growth.pops.push(Pop {
            who: to,
            skill: None,
            age: 0,
        });
        // The log has room for a few; the rest go without saying.
        if k < 3 {
            let name = |id| w.member(id).map_or("somebody", |m| m.name());
            let h = hash3(w.river.seed ^ 0x71EE, on, 0) as usize + k * 5;
            let line = format!(
                "{} gives {} {}.",
                name(from),
                name(to),
                THINGS[h % THINGS.len()]
            );
            w.say(line);
        }
    }
    for m in &mut w.crew {
        m.glad = m.glad.max(day);
    }
    for r in &mut w.fares.riders {
        r.joy = (r.joy + 0.15).min(1.0);
    }
}

/// The tree: three skirts of green in a tub, snow on its boughs, a star on
/// top, and the presents under it until they are given.
pub fn draw(w: &World, d: &mut DrawList, off: Vec2) {
    let Some((col, row)) = tree(w) else {
        return;
    };
    let p = fl(w.boat.cell_rect(col, row).center() + off);
    d.circle(p + vec2(2.0, 5.0), 6.0, INK)
        .blend(Blend::Darker)
        .tag("midwinter_tree", 0);
    let mut bar = |x: f32, y: f32, wide: f32, tall: f32, c: Color| {
        d.rect(Rect::new(p.x + x, p.y + y, wide, tall), c)
            .tag("midwinter_tree", 0);
    };
    bar(-2.0, 3.0, 5.0, 4.0, WOOD1);
    bar(-2.0, 3.0, 5.0, 1.0, WOOD3);
    // Rows from the foot up, each skirt narrower than the one under it.
    let half = [7, 7, 6, 5, 4, 6, 5, 4, 3, 5, 4, 3, 2, 3, 2, 2, 1, 1, 0, 0];
    for (k, &h) in half.iter().enumerate() {
        let (y, h) = (3.0 - k as f32, h as f32);
        bar(-h, y, 2.0 * h + 1.0, 1.0, LEAF1);
        if h > 0.0 {
            bar(-h, y, h + 1.0, 1.0, LEAF2);
            bar(-h + 1.0, y, (h * 0.5).ceil(), 1.0, LEAF3);
        }
        if matches!(k, 1 | 5 | 9 | 13) {
            bar(-h, y, 2.0, 1.0, SNOW2);
            bar(h - 1.0, y, 1.0, 1.0, SNOW1);
        }
    }
    bar(-1.0, -17.0, 3.0, 1.0, FIRE2);
    bar(0.0, -18.0, 1.0, 3.0, FIRE2);
    if !given(w) {
        let wraps = [(ROOF2, FIRE2), (WATER4, WHITE), (FIRE1, ROOF1)];
        for (k, x) in [-8.0, 4.0, -3.0].into_iter().take(w.crew.len()).enumerate() {
            let (paper, bow) = wraps[k];
            let y = if k == 2 { 6.0 } else { 4.0 };
            bar(x, y, 5.0, 4.0, paper);
            bar(x + 2.0, y, 1.0, 4.0, bow);
            bar(x + 1.0, y - 1.0, 3.0, 1.0, bow);
        }
    }
}

fn lit_hours(w: &World) -> bool {
    !(7.0..17.0).contains(&w.clock().1)
}

/// The glow of its candles on the deck and on those round it.
pub fn glow(w: &World, d: &mut DrawList) {
    if let Some((col, row)) = tree(w).filter(|_| lit_hours(w)) {
        let p = fl(w.boat.cell_rect(col, row).center());
        d.light(p, 38.0, Color::rgb(255, 205, 130))
            .bands(4)
            .dither()
            .tag("tree_glow", 0);
    }
}

/// Its candles, over the night's shade.
pub fn lights(w: &World, d: &mut DrawList) {
    let Some((col, row)) = tree(w) else {
        return;
    };
    let p = fl(w.boat.cell_rect(col, row).center());
    let dark = lit_hours(w);
    let at = [
        (-5.0, 1.0),
        (4.0, 0.0),
        (-1.0, 0.0),
        (-3.0, -4.0),
        (2.0, -4.0),
        (0.0, -7.0),
        (-2.0, -9.0),
        (1.0, -11.0),
    ];
    for (k, (x, y)) in at.into_iter().enumerate() {
        let lit = dark && !(w.tick / 40 + k as u64 * 3).is_multiple_of(7);
        let q = p + vec2(x, y);
        if lit {
            d.rect(
                Rect::new(q.x - 1.0, q.y - 1.0, 3.0, 3.0),
                Color::rgba(255, 200, 110, 120),
            )
            .tag("tree_light", k as u32);
        }
        let c = if lit {
            Color::rgb(255, 245, 200)
        } else {
            ROOF3
        };
        d.rect(Rect::new(q.x, q.y, 1.0, 1.0), c)
            .tag("tree_light", k as u32);
    }
}
