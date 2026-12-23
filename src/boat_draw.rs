//! Drawing the boat: its shadow on the water, the hull and deck, the rooms on
//! each floor, and the floors above lifted a little with their walls showing.

use engine::prelude::*;

use crate::World;
use crate::boat::{Boat, BoatCell, CELL, FLOOR_LIFT, Room};
use crate::colors::*;
use crate::draw::fl;
use crate::figure_draw::{self, Pose};
use crate::towns::Look;

/// How far up floor `f` is drawn.
pub fn lift(f: u8) -> f32 {
    FLOOR_LIFT * f as f32
}

/// The boat's whole draw: shadow, wake, then floor by floor from the bottom.
pub fn boat(w: &World, d: &mut DrawList) {
    let b = &w.boat;
    let shake = if b.since_knock < 12 {
        if b.since_knock % 4 < 2 { 1.0 } else { -1.0 }
    } else {
        0.0
    };
    let off = vec2(0.0, shake);
    wake(w, d);
    rowboat(w, d);
    // The shadow of the whole boat on the water, taller with each floor.
    for c in b.hull() {
        let r = b.cell_rect(c.col, c.row);
        let tall = b
            .cells
            .iter()
            .filter(|o| o.col == c.col && o.row == c.row)
            .count() as f32;
        d.rect(
            Rect::new(r.x + 3.0, r.y + 3.0, r.w + tall, r.h + tall + FREEBOARD),
            INK,
        )
        .blend(Blend::Darker)
        .tag("boat_shadow", 0);
    }
    hull_side(w, d, off);
    let top = w.shown_floor();
    for f in 0..=b.top_floor() {
        if f > top {
            break;
        }
        // Building on a floor above: the floors under it are shaded, so it stands out.
        if f == top && f > 0 && w.build.open {
            under_shade(b, d, top, off);
        }
        floor(w, d, f, off);
        crate::chores_draw::marks(w, d, f, off);
        frost(w, d, f, off);
        if f == 0 {
            snowman(w, d, off);
            crate::midwinter::draw(w, d, off);
        }
        plans_on_floor(w, d, f, off);
        crate::fares_draw::on_floor(w, d, f, off);
        crate::comforts::hens(w, d, f, off);
        crew_on_floor(w, d, f, off);
        crate::cat::draw(w, d, f, off);
        crate::comforts::butterflies(w, d, f, off);
    }
    // Pieces marked out on a floor the boat does not have yet.
    for f in b.top_floor() + 1..crate::boat::FLOORS {
        if f <= top || !(w.build.open || w.folded()) {
            plans_on_floor(w, d, f, off);
        }
    }
    looks(w, d, off);
    // A floor still to build: all there is lies under it, and is shaded as such.
    if w.build.open && top > b.top_floor() {
        under_shade(b, d, top, off);
    }
    // Floors above the one shown: only their outline, so the boat's size still reads.
    for c in b.cells.iter().filter(|c| c.floor > top && !w.folded()) {
        let r = b.cell_rect(c.col, c.row);
        let r = Rect::new(r.x, r.y - lift(c.floor) + off.y, r.w, r.h);
        d.rect_outline(r, CLOTH0).tag("ghost_floor", c.floor as u32);
    }
}

/// The pieces marked out on floor `f`: a dashed outline where each will go,
/// the goods carried to it piled in a corner, the planks of a hull laid one by
/// one as the work goes on, and a bar of how far along it is.
fn plans_on_floor(w: &World, d: &mut DrawList, f: u8, off: Vec2) {
    let b = &w.boat;
    // Pieces in line for goods the stores do not hold yet show fainter.
    let waiting = crate::plans::waiting(&w.plans, &w.stores, &crate::plans::keep(&w.tuning.build));
    for p in w.plans.iter().filter(|p| p.floor == f) {
        let cell = b.cell_rect(p.col, p.row);
        let r = Rect::new(cell.x, cell.y - lift(f) + off.y, cell.w, cell.h);
        let id = p.id;
        let work = (p.work as f32 / p.need.max(1) as f32).min(1.0);
        if p.tool == crate::build::Tool::Hull {
            // Water seen through where the boards will be, and the boards laid
            // as the work goes on.
            d.rect(r, Color::rgba(146, 89, 42, 70)).tag("plan", id);
            let planks = (work * 4.0).floor() as i32;
            for k in 0..planks {
                let y = r.y + k as f32 * 4.0;
                d.rect(Rect::new(r.x, y, r.w, 3.0), WOOD2).tag("plan", id);
                d.rect(Rect::new(r.x, y + 3.0, r.w, 1.0), WOOD1)
                    .tag("plan", id);
            }
        }
        let inset = if p.tool == crate::build::Tool::Hull {
            0.0
        } else {
            2.0
        };
        dashed(
            d,
            Rect::new(
                r.x + inset,
                r.y + inset,
                r.w - 2.0 * inset,
                r.h - 2.0 * inset,
            ),
            if waiting.contains(&id) { STONE2 } else { FOAM },
            ("plan_outline", id),
        );
        // The goods carried so far, a little stack in the top-left corner.
        let mut n = 0;
        for g in crate::stores::Good::ALL {
            for _ in 0..p.brought.get(g).min(6) {
                if n >= 8 {
                    break;
                }
                let at = vec2(
                    r.x + 3.0 + (n % 4) as f32 * 3.0,
                    r.y + 3.0 + (n / 4) as f32 * 3.0,
                );
                d.rect(Rect::new(at.x, at.y, 2.0, 2.0), crate::draw::good_color(g))
                    .tag("plan_goods", id);
                n += 1;
            }
        }
        let done = p.progress();
        if done > 0.0 {
            let bar = Rect::new(r.x + 2.0, r.bottom() - 4.0, r.w - 4.0, 2.0);
            d.rect(bar, INK).tag("plan_bar", id);
            d.rect(Rect::new(bar.x, bar.y, bar.w * done, bar.h), FIELD3)
                .tag("plan_bar", id);
        }
    }
}

/// An outline in short dashes, round `r`.
fn dashed(d: &mut DrawList, r: Rect, color: Color, tag: (&'static str, u32)) {
    let mut x = r.x;
    while x < r.right() {
        let w = (r.right() - x).min(3.0);
        d.rect(Rect::new(x, r.y, w, 1.0), color).tag(tag.0, tag.1);
        d.rect(Rect::new(x, r.bottom() - 1.0, w, 1.0), color)
            .tag(tag.0, tag.1);
        x += 5.0;
    }
    let mut y = r.y;
    while y < r.bottom() {
        let h = (r.bottom() - y).min(3.0);
        d.rect(Rect::new(r.x, y, 1.0, h), color).tag(tag.0, tag.1);
        d.rect(Rect::new(r.right() - 1.0, y, 1.0, h), color)
            .tag(tag.0, tag.1);
        y += 5.0;
    }
}

/// Shades the cells under floor `below`, so the floor being built on stands out.
fn under_shade(b: &Boat, d: &mut DrawList, below: u8, off: Vec2) {
    for c in b.cells.iter().filter(|c| c.floor < below) {
        // A cell under another that is shaded too goes dark with that one.
        if c.floor + 1 < below && is(b, c.floor + 1, c.col, c.row) {
            continue;
        }
        let r = b.cell_rect(c.col, c.row);
        let r = Rect::new(r.x, r.y - lift(c.floor) + off.y, r.w, r.h + lift(c.floor));
        d.rect(r, Color::rgba(90, 96, 120, 150))
            .blend(Blend::Multiply)
            .tag("under_shade", 0);
    }
}

/// Snow lying in winter where floor `f` is open to the sky: a white rim along
/// the top of each cell and a scatter of drifted flecks, deeper as the winter
/// goes on.
fn frost(w: &World, d: &mut DrawList, f: u8, off: Vec2) {
    use crate::weather::Season;
    if w.season() != Season::Winter {
        return;
    }
    let b = &w.boat;
    let (day, _) = w.clock();
    let days = w.tuning.day.season_days.max(1);
    // Days into winter: 1 on its first day.
    let into = (day.saturating_sub(1) % days) + 1;
    let flecks = 2 + into.min(4);
    let top = w.shown_floor();
    for c in b.cells.iter().filter(|c| c.floor == f) {
        // Covered by a floor above that is drawn.
        if c.floor < top && is(b, c.floor + 1, c.col, c.row) {
            continue;
        }
        let r = b.cell_rect(c.col, c.row);
        let r = Rect::new(r.x, r.y - lift(f) + off.y, r.w, r.h);
        let id = (c.col * 131 + c.row * 17 + i32::from(f)) as u32;
        if !is(b, f, c.col, c.row - 1) {
            d.rect(Rect::new(r.x, r.y, r.w, 1.0), SNOW2)
                .tag("frost", id);
        }
        for k in 0..flecks {
            let h = crate::river::hash3(id, k, 0xF205);
            let x = r.x + 1.0 + (h % 13) as f32;
            let y = r.y + 1.0 + ((h >> 8) % 13) as f32;
            let wide = if (h >> 16).is_multiple_of(3) {
                2.0
            } else {
                1.0
            };
            d.rect(Rect::new(x, y, wide, 1.0), SNOW1).tag("frost", id);
        }
    }
}

/// How much the bow bulges downstream on each two-pixel row of the hull's
/// front edge: `(x, y, bulge)`, the edge's own x and the row's top. Each run of
/// cells with open water before it is one rounded front.
fn bow(b: &Boat) -> Vec<(f32, f32, f32)> {
    let mut out = Vec::new();
    for c in b.hull() {
        let open = |row: i32| is(b, 0, c.col, row) && !is(b, 0, c.col + 1, row);
        // The top cell of a run stands for the whole of it.
        if !open(c.row) || open(c.row - 1) {
            continue;
        }
        let mut n = 1;
        while open(c.row + n) {
            n += 1;
        }
        let r = b.cell_rect(c.col, c.row);
        let tall = r.h * n as f32;
        let most = (3.0 + 1.5 * n as f32).min(9.0);
        let mut y = 0.0;
        while y < tall {
            let t = ((y + 1.0) / tall) * 2.0 - 1.0;
            let round = (1.0 - t * t * t * t).max(0.0).sqrt();
            out.push((r.right(), r.y + y, (most * round).round().max(1.0)));
            y += 2.0;
        }
    }
    out
}

/// How far the bow stands out at its middle, for what is fixed to it.
pub fn bow_most(b: &Boat) -> f32 {
    let right = b.hull_rect().right();
    bow(b)
        .into_iter()
        .filter(|(x, _, _)| *x >= right)
        .fold(0.0, |m, (_, _, k)| m.max(k))
}

/// The water round the hull: streaks trailing off each edge of the stern,
/// foam curling round the bow, and a broken line of it along the sides.
fn wake(w: &World, d: &mut DrawList) {
    let b = &w.boat;
    let t = w.tick as f32;
    // Held still, the river still slips by, but slower than the boat drives.
    let held = w.moor.is_some() || w.anchor.down;
    let long = if held { 0.35 } else { 1.0 };
    for c in b.hull() {
        let r = b.cell_rect(c.col, c.row);
        if !is(b, 0, c.col - 1, c.row) {
            for i in 0..4 {
                let n = c.row * 4 + i;
                let y = r.y + 2.0 + i as f32 * 4.0;
                let wave = ((t * 0.5 + n as f32 * 13.0) % 34.0).floor();
                let len = ((5.0 + ((n * 7).rem_euclid(11)) as f32 + wave * 0.35) * long).floor();
                let start = r.x - 2.0 - (wave * long).floor();
                let color = if wave < 10.0 { FOAM } else { WATER4 };
                d.rect(Rect::new(start - len, y, len, 1.0), color)
                    .tag("wake", n as u32);
            }
        }
        for (open, y) in [
            (!is(b, 0, c.col, c.row - 1), r.y - 1.0),
            (!is(b, 0, c.col, c.row + 1), r.bottom() + FREEBOARD),
        ] {
            if !open {
                continue;
            }
            // Flecks that slide back along the side.
            for i in 0..2 {
                let n = c.col * 2 + i;
                let slip = (t * 0.25 * long + (n * 5) as f32) % 8.0;
                let x = (r.right() - i as f32 * 8.0 - slip).floor();
                let len = 2.0 + (n % 3) as f32;
                d.rect(
                    Rect::new(x - len, y, len, 1.0),
                    if n % 2 == 0 { FOAM } else { WATER4 },
                )
                .tag("wake", n as u32);
            }
        }
    }
    let beat = f32::from((w.tick / 18 % 2) as u8);
    for (i, (x, y, k)) in bow(b).into_iter().enumerate() {
        let gap = (i as u64 + w.tick / 18).is_multiple_of(7);
        if !gap {
            let wide = if held { 1.0 } else { 1.0 + beat };
            d.rect(Rect::new(x + k + 1.0, y + 1.0, wide, 2.0), FOAM)
                .tag("bow_wave", 0);
        }
    }
}

/// How much of the hull's side shows over the water along its near edge.
const FREEBOARD: f32 = 4.0;

/// The hull's near side, down to the water, and its rounded bow, in the paint
/// it was given.
fn hull_side(w: &World, d: &mut DrawList, off: Vec2) {
    let b = &w.boat;
    let (dark, light) = w.purse.paint().map_or((WOOD0, WOOD1), paint_colors);
    for c in b.hull().filter(|c| !is(b, 0, c.col, c.row + 1)) {
        let r = b.cell_rect(c.col, c.row);
        let y = r.bottom() + off.y;
        d.rect(Rect::new(r.x, y, r.w, FREEBOARD), light)
            .tag("hull_side", 0);
        d.rect(Rect::new(r.x, y + FREEBOARD - 1.0, r.w, 1.0), dark)
            .tag("hull_side", 0);
        d.rect(Rect::new(r.x + 7.0, y, 1.0, FREEBOARD), dark)
            .tag("hull_side", 0);
    }
    let rows = bow(b);
    for (i, &(x, y, k)) in rows.iter().enumerate() {
        let y = y + off.y;
        let last = rows.get(i + 1).is_none_or(|n| n.1 != rows[i].1 + 2.0);
        // Boards running to the front, a pale rail round the edge.
        d.rect(Rect::new(x, y, k, 2.0), WOOD2).tag("prow", 0);
        if i % 2 == 1 {
            d.rect(Rect::new(x, y + 1.0, k, 1.0), SEAM0).tag("prow", 0);
        }
        d.rect(Rect::new(x + k - 2.0, y, 2.0, 2.0), light)
            .tag("prow", 0);
        d.rect(Rect::new(x + k, y, 1.0, 2.0), dark).tag("prow", 0);
        if last {
            // The bow's own side, under its near corner.
            d.rect(Rect::new(x, y + 2.0, k + 1.0, FREEBOARD - 1.0), light)
                .tag("prow", 0);
            d.rect(Rect::new(x, y + 1.0 + FREEBOARD, k, 1.0), dark)
                .tag("prow", 0);
        }
    }
    // The curve of the bow hides the near side of the rows under it.
    let mut n = 0;
    while n < rows.len() {
        let (x, y, k) = rows[n];
        let next = rows.get(n + 1).copied();
        if let Some((nx, ny, nk)) = next
            && nx == x
            && ny == y + 2.0
            && nk < k
        {
            d.rect(
                Rect::new(x + nk + 1.0, y + 2.0 + off.y, k - nk, FREEBOARD - 1.0),
                dark,
            )
            .tag("prow", 0);
        }
        n += 1;
    }
}

fn is(b: &Boat, f: u8, col: i32, row: i32) -> bool {
    b.has(f, col, row)
}

/// The top left of the glass of the window in the wall under a cell.
fn window_at(b: &Boat, c: &BoatCell) -> Vec2 {
    let r = b.cell_rect(c.col, c.row);
    vec2(r.x + 4.0, r.bottom() - lift(c.floor) + 2.0)
}

/// The boat's windows lit from inside after dark, over the night's shade,
/// where nobody on the deck stands before them.
pub fn lit_windows(w: &World, d: &mut DrawList) {
    if !w.night() {
        return;
    }
    let b = &w.boat;
    let top = w.shown_floor();
    for c in b.cells.iter().filter(|c| {
        c.floor > 0
            && c.floor <= top
            && (c.col + c.row) % 2 == 0
            && !is(b, c.floor, c.col, c.row + 1)
    }) {
        let at = window_at(b, c);
        let hidden = w.aboard().any(|m| {
            let p = m.world(b);
            m.floor + 1 == c.floor && (p.x - at.x - 3.0).abs() < 9.0 && (p.y - at.y).abs() < 10.0
        });
        if hidden {
            continue;
        }
        for (x, y, wide, tall, color) in [
            (0.0, 0.0, 3.0, 4.0, FIRE2),
            (4.0, 0.0, 3.0, 4.0, FIRE2),
            (0.0, 3.0, 3.0, 1.0, FIRE1),
            (4.0, 3.0, 3.0, 1.0, FIRE1),
        ] {
            d.rect(Rect::new(at.x + x, at.y + y, wide, tall), color)
                .tag("lit_window", c.floor as u32);
        }
    }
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
            d.rect(
                Rect::new(r.x + 3.0, r.y - lift(f - 1) + off.y + 1.0, r.w, r.h),
                INK,
            )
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
            // Upright boards under a beam, in the shade of the floor's edge.
            for k in 0..4 {
                d.rect(
                    Rect::new(
                        wall.x + 3.0 + k as f32 * 4.0,
                        wall.y + 1.0,
                        1.0,
                        wall.h - 1.0,
                    ),
                    WOOD0,
                )
                .tag("wall", f as u32);
            }
            d.rect(Rect::new(wall.x, wall.y, wall.w, 1.0), WOOD0)
                .tag("wall", f as u32);
            d.rect(Rect::new(wall.x, wall.bottom() - 1.0, wall.w, 1.0), WOOD0)
                .tag("wall", f as u32);
            if (c.col + c.row) % 2 == 0 {
                let at = window_at(b, c) + off;
                d.rect(Rect::new(at.x - 1.0, at.y - 1.0, 9.0, 6.0), WOOD3)
                    .tag("window", f as u32);
                d.rect(Rect::new(at.x, at.y, 7.0, 4.0), WATER2)
                    .tag("window", f as u32);
                d.rect(Rect::new(at.x, at.y, 3.0, 2.0), WATER4)
                    .tag("window", f as u32);
                d.rect(Rect::new(at.x + 3.0, at.y, 1.0, 4.0), WOOD3)
                    .tag("window", f as u32);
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
    // Rims: a dark edge where the floor ends, in the trim's paint on the hull.
    let paint = w.purse.paint().map(paint_colors);
    for c in &cells {
        let r = b.cell_rect(c.col, c.row);
        let r = Rect::new(r.x + up.x, r.y + up.y, r.w, r.h);
        let rim = match (f, paint) {
            (0, Some((dark, _))) => dark,
            (0, None) => WOOD0,
            _ => WOOD1,
        };
        if f == 0
            && let Some((_, light)) = paint
        {
            if !is(b, f, c.col, c.row - 1) {
                d.rect(Rect::new(r.x, r.y + 2.0, r.w, 1.0), light)
                    .tag("trim", 0);
            }
            if !is(b, f, c.col, c.row + 1) {
                d.rect(Rect::new(r.x, r.bottom() - 3.0, r.w, 1.0), light)
                    .tag("trim", 0);
            }
        }
        if !is(b, f, c.col, c.row - 1) {
            d.rect(Rect::new(r.x, r.y, r.w, 2.0), rim)
                .tag("rim", f as u32);
        }
        if !is(b, f, c.col, c.row + 1) {
            d.rect(Rect::new(r.x, r.bottom() - 2.0, r.w, 2.0), rim)
                .tag("rim", f as u32);
        }
        if !is(b, f, c.col - 1, c.row) {
            d.rect(Rect::new(r.x, r.y, 2.0, r.h), rim)
                .tag("rim", f as u32);
        }
        if !is(b, f, c.col + 1, c.row) {
            // The hull's front is its rounded bow.
            if f > 0 {
                d.rect(Rect::new(r.right() - 2.0, r.y, 2.0, r.h), rim)
                    .tag("rim", f as u32);
            }
        }
    }
    posts(b, d, f, &cells, up);
    dress(w, d, f, &cells, up);
    for c in &cells {
        let r = b.cell_rect(c.col, c.row);
        let r = Rect::new(r.x + up.x, r.y + up.y, r.w, r.h);
        room(w, d, r, c);
        if c.leak > 0 {
            leak(w, d, r, c);
        }
    }
}

/// The posts of the rail along a floor's open edges.
fn posts(b: &Boat, d: &mut DrawList, f: u8, cells: &[&BoatCell], up: Vec2) {
    let (top, foot) = if f == 0 {
        (WOOD3, WOOD1)
    } else {
        (WOOD4, WOOD2)
    };
    let mut post = |x: f32, y: f32| {
        d.rect(Rect::new(x, y, 2.0, 2.0), top).tag("post", f as u32);
        d.rect(Rect::new(x, y + 1.0, 2.0, 1.0), foot)
            .tag("post", f as u32);
    };
    for c in cells {
        let r = b.cell_rect(c.col, c.row);
        let r = Rect::new(r.x + up.x, r.y + up.y, r.w, r.h);
        for k in 0..2 {
            let far = k as f32 * 8.0;
            if !is(b, f, c.col, c.row - 1) {
                post(r.x + far, r.y);
            }
            if !is(b, f, c.col, c.row + 1) {
                post(r.x + far, r.bottom() - 2.0);
            }
            if !is(b, f, c.col - 1, c.row) {
                post(r.x, r.y + far);
            }
            if f > 0 && !is(b, f, c.col + 1, c.row) {
                post(r.right() - 2.0, r.y + far);
            }
        }
    }
}

/// The deck cell a snowman stands on in winter: a bare deck cell of the
/// lowest floor with open sky above, picked from the seed.
pub fn snowman_cell(w: &World) -> Option<(i32, i32)> {
    if w.season() != crate::weather::Season::Winter {
        return None;
    }
    let b = &w.boat;
    b.cells
        .iter()
        .filter(|c| c.floor == 0 && c.room == Room::Deck && !is(b, 1, c.col, c.row))
        .min_by_key(|c| crate::river::hash(w.river.seed, (c.col * 31 + c.row) as u32))
        .map(|c| (c.col, c.row))
}

/// A snowman on deck all winter.
fn snowman(w: &World, d: &mut DrawList, off: Vec2) {
    let Some((col, row)) = snowman_cell(w) else {
        return;
    };
    let p = fl(w.boat.cell_rect(col, row).center() + off);
    d.circle(p + vec2(2.0, 4.0), 5.0, INK)
        .blend(Blend::Darker)
        .tag("snowman", 0);
    d.line(p + vec2(-4.0, 0.0), p + vec2(-8.0, -3.0), WOOD0)
        .tag("snowman", 0);
    d.line(p + vec2(4.0, 0.0), p + vec2(8.0, -4.0), WOOD0)
        .tag("snowman", 0);
    d.circle(p + vec2(0.0, 2.0), 5.0, SNOW1).tag("snowman", 0);
    d.circle(p + vec2(-1.0, 1.0), 4.0, SNOW2).tag("snowman", 0);
    d.rect(Rect::new(p.x - 3.0, p.y - 2.0, 6.0, 2.0), ROOF2)
        .tag("snowman", 0);
    d.circle(p + vec2(0.0, -4.0), 3.5, SNOW1).tag("snowman", 0);
    d.circle(p + vec2(-0.5, -4.5), 2.5, SNOW2).tag("snowman", 0);
    d.rect(Rect::new(p.x - 2.0, p.y - 6.0, 1.0, 1.0), INK)
        .tag("snowman", 0);
    d.rect(Rect::new(p.x + 1.0, p.y - 6.0, 1.0, 1.0), INK)
        .tag("snowman", 0);
    d.rect(Rect::new(p.x, p.y - 4.0, 3.0, 1.0), FIRE1)
        .tag("snowman", 0);
}

/// What the crew dress the boat with when the stores are full to spare: a
/// painted stripe and flower boxes along the hull's near side, and bunting
/// round the top floor.
fn dress(w: &World, d: &mut DrawList, f: u8, cells: &[&BoatCell], up: Vec2) {
    let b = &w.boat;
    if w.dressed == 0 {
        return;
    }
    let edge = |c: &BoatCell| {
        Rect::new(
            b.cell_rect(c.col, c.row).x + up.x,
            b.cell_rect(c.col, c.row).y + up.y,
            CELL,
            CELL,
        )
    };
    let winter = w.season() == crate::weather::Season::Winter;
    if f == 0 {
        for c in cells.iter().filter(|c| !is(b, 0, c.col, c.row + 1)) {
            let r = edge(c);
            if w.dressed >= 3 {
                d.rect(Rect::new(r.x, r.bottom() - 4.0, r.w, 2.0), ROOF2)
                    .tag("paint", 0);
            }
            if w.dressed >= 2 && c.col % 2 == 0 && !is(b, 1, c.col, c.row) {
                d.rect(
                    Rect::new(r.x + 2.0, r.bottom() + 1.0, r.w - 4.0, 3.0),
                    WOOD1,
                )
                .tag("flower_box", 0);
                for i in 0..4 {
                    let x = r.x + 3.0 + i as f32 * 3.0;
                    d.rect(Rect::new(x, r.bottom(), 2.0, 2.0), LEAF3)
                        .tag("flower_box", 0);
                    // Bare of flowers in winter, with a cap of snow.
                    let bloom = if winter {
                        SNOW2
                    } else {
                        [ROOF3, CLOTH2, FIRE1][(c.col as usize + i) % 3]
                    };
                    d.rect(Rect::new(x, r.bottom() - 1.0, 1.0, 1.0), bloom)
                        .tag("flower_box", 0);
                }
            }
        }
        if w.dressed >= 3 {
            for (x, y, k) in bow(b) {
                d.rect(Rect::new(x + k - 1.0, y + up.y, 1.0, 2.0), ROOF2)
                    .tag("paint", 0);
            }
        }
    }
    if f != b.top_floor().min(w.shown_floor()) {
        return;
    }
    if w.dressed >= 5 {
        flag(w, d, cells, up);
    }
    // Bunting along the near and far rails and across the stern.
    let sway = |i: i32| ((w.tick / 24) as i32 + i).rem_euclid(2) as f32;
    let flags = [ROOF2, CLOTH2, WATER4, FIRE1];
    for c in cells {
        let r = edge(c);
        let mut rail = Vec::new();
        if !is(b, f, c.col, c.row - 1) {
            rail.push((vec2(r.x, r.y + 1.0), vec2(4.0, 0.0)));
        }
        if !is(b, f, c.col, c.row + 1) {
            rail.push((vec2(r.x, r.bottom() - 2.0), vec2(4.0, 0.0)));
        }
        if !is(b, f, c.col - 1, c.row) {
            rail.push((vec2(r.x + 1.0, r.y), vec2(0.0, 4.0)));
        }
        for (at, step) in rail {
            let end = at + step * 4.0;
            d.line(at, end, INK).tag("bunting", f as u32);
            for i in 0..4 {
                let p = at + step * (i as f32 + 0.25);
                let color = flags[((c.col + c.row) as usize + i) % flags.len()];
                let drop = if step.y == 0.0 {
                    vec2(0.0, 1.0)
                } else {
                    vec2(1.0, 0.0)
                };
                let s = sway(i as i32 + c.col);
                d.rect(
                    Rect::new(
                        p.x + drop.y * s,
                        p.y + drop.x * s,
                        2.0 + drop.x,
                        2.0 + drop.y,
                    ),
                    color,
                )
                .tag("bunting", f as u32);
            }
        }
    }
}

/// The little rowboat the crew tow behind once the boat is dressed, bobbing
/// on its rope off the stern.
fn rowboat(w: &World, d: &mut DrawList) {
    if w.dressed < 4 {
        return;
    }
    let hull = w.boat.hull_rect();
    let t = w.tick as f32;
    let bob = (trig::sin(t * 0.05) * 1.5).round();
    let tie = vec2(hull.x, hull.center().y);
    let at = fl(vec2(hull.x - 34.0, hull.center().y + 3.0 + bob));
    d.line(fl(tie), at + vec2(14.0, 0.0), WOOD0)
        .tag("rowboat", 0);
    d.rect(Rect::new(at.x - 1.0, at.y - 2.0, 18.0, 9.0), INK)
        .blend(Blend::Darker)
        .tag("rowboat", 0);
    d.ellipse(at + vec2(7.0, 1.0), 9.0, 4.0, WOOD1)
        .tag("rowboat", 0);
    d.ellipse(at + vec2(7.0, 1.0), 7.0, 2.5, WOOD3)
        .tag("rowboat", 0);
    d.rect(Rect::new(at.x + 6.0, at.y - 2.0, 2.0, 6.0), WOOD1)
        .tag("rowboat", 0);
    // The oars, shipped along its sides.
    d.line(at + vec2(1.0, -3.0), at + vec2(13.0, -3.0), WOOD0)
        .tag("rowboat", 0);
    d.line(at + vec2(1.0, 5.0), at + vec2(13.0, 5.0), WOOD0)
        .tag("rowboat", 0);
}

/// The flag over the top floor, on the stern-most cell, flying downstream.
fn flag(w: &World, d: &mut DrawList, cells: &[&BoatCell], up: Vec2) {
    let Some(c) = cells.iter().min_by_key(|c| (c.col, c.row)) else {
        return;
    };
    let r = w.boat.cell_rect(c.col, c.row);
    let foot = fl(vec2(r.x + 3.0, r.y + 4.0) + up);
    let top = foot - vec2(0.0, 16.0);
    d.line(foot, top, WOOD0).tag("flag", 0);
    let wave = ((w.tick / 15) % 3) as f32;
    for k in 0..5u32 {
        let x = top.x + 1.0 + k as f32 * 2.0;
        let dip = ((k as f32 + wave) % 3.0 - 1.0).abs();
        let color = if k % 2 == 0 { ROOF2 } else { SNOW1 };
        d.rect(Rect::new(x, top.y + dip, 2.0, 6.0), color)
            .tag("flag", 0);
    }
}

/// Points along the outer rails of the top floor shown, every few pixels,
/// for the string of lights.
pub fn rail_lights(w: &World) -> Vec<Vec2> {
    let b = &w.boat;
    let f = b.top_floor().min(w.shown_floor());
    if w.dressed < 6 {
        return Vec::new();
    }
    let up = vec2(0.0, -lift(f));
    let mut out = Vec::new();
    for c in b.cells.iter().filter(|c| c.floor == f) {
        let r = b.cell_rect(c.col, c.row);
        let (x, y) = (r.x + up.x, r.y + up.y);
        let sides = [
            (!is(b, f, c.col, c.row - 1), vec2(x, y), vec2(1.0, 0.0)),
            (
                !is(b, f, c.col, c.row + 1),
                vec2(x, y + CELL - 1.0),
                vec2(1.0, 0.0),
            ),
            (!is(b, f, c.col - 1, c.row), vec2(x, y), vec2(0.0, 1.0)),
            (
                !is(b, f, c.col + 1, c.row),
                vec2(x + CELL - 1.0, y),
                vec2(0.0, 1.0),
            ),
        ];
        for (open, start, step) in sides {
            if open {
                for i in 0..3 {
                    out.push(fl(start + step * (2.0 + i as f32 * 5.0)));
                }
            }
        }
    }
    out
}

/// The string of lights, after dark, over the night's shade.
pub fn fairy_lights(w: &World, d: &mut DrawList) {
    let dark = w.night();
    for (k, p) in rail_lights(w).into_iter().enumerate() {
        let color = match (dark, k % 3) {
            (false, _) => WOOD0,
            (true, 0) => FIRE1,
            (true, 1) => Color::rgb(255, 240, 190),
            (true, _) => FIRE2,
        };
        if dark {
            d.rect(
                Rect::new(p.x - 1.0, p.y - 1.0, 3.0, 3.0),
                Color::rgba(255, 210, 140, 70),
            )
            .tag("fairy_light", k as u32);
        }
        d.rect(Rect::new(p.x, p.y, 1.0, 1.0), color)
            .tag("fairy_light", k as u32);
    }
}

/// A plank deck: boards running along the boat, four pixels wide, their ends
/// meeting here and there at a pair of nails.
pub fn deck(d: &mut DrawList, r: Rect, c: &BoatCell, f: u8) {
    let (base, seam, nail) = if f == 0 {
        (WOOD2, SEAM0, WOOD1)
    } else {
        (WOOD3, SEAM1, WOOD2)
    };
    d.rect(r, base).tag("deck", f as u32);
    for k in 0..4 {
        let y = r.y + k as f32 * 4.0;
        d.rect(Rect::new(r.x, y + 3.0, r.w, 1.0), seam)
            .tag("deck", f as u32);
        // One board in three ends on this cell.
        let h = crate::river::hash3(c.col as u32, (c.row * 4 + k) as u32, u32::from(f));
        if h.is_multiple_of(3) {
            let x = r.x + 2.0 + ((h >> 4) % 12) as f32;
            d.rect(Rect::new(x, y, 1.0, 3.0), nail)
                .tag("deck", f as u32);
            d.rect(Rect::new(x - 2.0, y + 1.0, 1.0, 1.0), nail)
                .tag("deck", f as u32);
        }
    }
}

/// A cabin roof: two slopes of tiles meeting along the boat, one roof over
/// cabins side by side.
pub fn roof(d: &mut DrawList, b: &Boat, c: &BoatCell, r: Rect) {
    let f = c.floor as u32;
    let up = 7.0;
    d.rect(r, ROOF1).tag("roof", f);
    d.rect(Rect::new(r.x, r.y, r.w, up), ROOF2).tag("roof", f);
    for k in 0..5u32 {
        let y = 2.0 + 3.0 * k as f32;
        let row = if y < up { ROOF1 } else { ROOF0 };
        let mut x = if k % 2 == 0 { 0.0 } else { 2.0 };
        while x < r.w {
            d.rect(Rect::new(r.x + x, r.y + y, 3.0f32.min(r.w - x), 1.0), row)
                .tag("roof", f);
            x += 4.0;
        }
    }
    d.rect(Rect::new(r.x, r.y + up - 1.0, r.w, 1.0), ROOF3)
        .tag("roof", f);
    let cabin = |col: i32| {
        b.cell(c.floor, col, c.row)
            .is_some_and(|o| o.room == Room::Cabin)
    };
    if !cabin(c.col - 1) {
        d.rect(Rect::new(r.x + 2.0, r.y, 1.0, r.h), ROOF3)
            .tag("roof", f);
    }
    if !cabin(c.col + 1) {
        d.rect(Rect::new(r.right() - 1.0, r.y, 1.0, r.h), ROOF0)
            .tag("roof", f);
    }
}

/// Washing the crew hung out to dry on a line across the odd deck cell, on
/// fine days outside winter, flapping in the breeze.
fn laundry(w: &World, d: &mut DrawList, r: Rect, c: &BoatCell) {
    if c.tended == 0 || !crate::chores::washing_out(c, &crate::chores::Today::of(w)) {
        return;
    }
    let h = crate::river::hash3(c.col as u32, c.row as u32, 0x1A0D + c.floor as u32);
    const CLOTH: [(u8, u8, u8); 5] = [
        (236, 232, 220),
        (200, 80, 70),
        (80, 130, 200),
        (230, 190, 80),
        (120, 170, 110),
    ];
    let f = c.floor as u32;
    let y = r.y + 3.0;
    d.rect(Rect::new(r.x + 1.0, y - 1.0, 1.0, 3.0), WOOD0)
        .tag("laundry", f);
    d.rect(Rect::new(r.x + 14.0, y - 1.0, 1.0, 3.0), WOOD0)
        .tag("laundry", f);
    d.rect(
        Rect::new(r.x + 1.0, y, 14.0, 1.0),
        Color::rgb(220, 214, 196),
    )
    .tag("laundry", f);
    for k in 0..3u32 {
        let (cr, cg, cb) = CLOTH[(crate::river::hash(h, k) % 5) as usize];
        let flap = (w.tick / 12 + u64::from(k) + u64::from(h % 5)).is_multiple_of(3);
        let x = r.x + 2.5 + k as f32 * 4.0;
        let (cw, ch) = if flap { (3.0, 3.0) } else { (3.0, 4.0) };
        d.rect(
            Rect::new(crate::draw::snap(x), y + 1.0, cw, ch),
            Color::rgb(cr, cg, cb),
        )
        .tag("laundry", f);
    }
}

/// A room on its cell: its sprite with a shadow on the boards, and what moves.
pub fn room(w: &World, d: &mut DrawList, r: Rect, c: &BoatCell) {
    let center = r.center();
    let f = c.floor as u32;
    let mut stand = |name: &'static str, frame: u32| {
        d.sprite(name, vec2(r.x + 1.0, r.y + 1.0))
            .frame(frame)
            .blend(Blend::Darker)
            .tag("room_shadow", f);
        d.sprite(name, vec2(r.x, r.y)).frame(frame).tag(name, f);
    };
    match c.room {
        Room::Deck => laundry(w, d, r, c),
        Room::Cabin => {}
        Room::Crate => stand("crate", 0),
        Room::Woodpile => stand("woodpile", 0),
        Room::ScrapBin => stand("scrap_bin", 0),
        Room::Chest => stand("chest", 0),
        Room::Pantry => stand("pantry", 0),
        Room::Barrel => stand("barrel", u32::from(c.fill > 0)),
        Room::Planter => stand("planter", (c.fill / 600).min(3)),
        Room::Workbench => stand("workbench", 0),
        Room::Lantern => stand("lantern", 0),
        Room::Stairs => stand("stairs", 0),
        // Neighbors' quilts differ.
        Room::Bed => stand("bed", (c.col * 2 + c.row).rem_euclid(3) as u32),
        Room::Bunk => stand("bunk", 0),
        Room::Table => stand("table", 0),
        // The morning's eggs show in the door till they are fetched.
        Room::Coop => stand("coop", u32::from(c.fill > 0)),
        Room::Shelf => stand("shelf", 0),
        Room::Tub => stand("tub", 0),
        Room::Flowers => stand(
            "flowerbox",
            u32::from(w.season() == crate::weather::Season::Winter),
        ),
        Room::Fishing => {
            stand("fishing", 0);
            let t = w.tick as f32 / 60.0;
            let tip = vec2(
                r.right() + 9.0,
                r.bottom() + 8.0 + trig::sin(t * 1.3 + r.x * 0.1),
            );
            d.line(vec2(r.x + 8.0, r.y + 8.0), tip, WOOD4)
                .tag("fishing", f);
            d.rect(Rect::new(tip.x, tip.y + 5.0, 1.0, 1.0), ROOF3)
                .tag("bobber", f);
        }
        Room::Stove => {
            let lit = w.stove_lit();
            stand("stove", if lit { 1 + (w.tick / 8 % 2) as u32 } else { 0 });
            crate::cooking_draw::pot(w, d, r, c.spot());
            if lit {
                // Smoke drifting off downstream.
                let t = (w.tick % 120) as f32 / 120.0;
                for k in 0..3 {
                    let s = (t + k as f32 / 3.0) % 1.0;
                    let p = vec2(r.x + 12.0 + s * 14.0, r.y - s * 11.0);
                    d.circle(
                        fl(p),
                        1.0 + s * 2.0,
                        Color::rgba(210, 210, 210, (140.0 * (1.0 - s)) as u8),
                    )
                    .tag("smoke", f * 3 + k);
                }
            }
        }
        Room::Sail => {
            // A striped sail bellying out from its yard, seen from above.
            let puff = 5.0 + trig::sin(w.tick as f32 * 0.03 + r.x) * 1.2;
            let tall = r.h + 16.0;
            let top = r.y - 8.0;
            d.rect(Rect::new(r.x + 10.0, top + 5.0, 6.0, tall - 6.0), INK)
                .blend(Blend::Darker)
                .tag("sail_shadow", f);
            d.circle(center, 2.5, WOOD0).tag("mast", f);
            for i in 0..(tall / 2.0) as i32 {
                let t = (i as f32 * 2.0 + 1.0) / tall * 2.0 - 1.0;
                let out = (2.0 + puff * (1.0 - t * t)).round();
                let y = top + i as f32 * 2.0;
                let (cloth, fold) = if (i / 2) % 4 == 1 {
                    (ROOF2, ROOF1)
                } else {
                    (CLOTH2, CLOTH1)
                };
                d.rect(Rect::new(r.x + 8.0, y, out, 2.0), cloth)
                    .tag("sail", f);
                d.rect(Rect::new(r.x + 8.0 + out - 2.0, y, 2.0, 2.0), fold)
                    .tag("sail", f);
            }
            d.rect(Rect::new(r.x + 6.0, top - 1.0, 2.0, tall + 2.0), WOOD0)
                .tag("boom", f);
            d.rect(Rect::new(r.x + 6.0, top - 1.0, 1.0, tall + 2.0), WOOD2)
                .tag("boom", f);
        }
        Room::Lookout => {
            stand("lookout", 0);
            d.rect(Rect::new(center.x - 0.5, center.y - 14.0, 1.0, 11.0), WOOD0)
                .tag("lookout", f);
            let wave = if (w.tick / 20).is_multiple_of(2) {
                0.0
            } else {
                1.0
            };
            for (k, (x, y)) in [(0.5, 0.0), (3.5, wave), (6.5, 1.0 - wave)]
                .into_iter()
                .enumerate()
            {
                d.rect(
                    Rect::new(center.x + x, center.y - 14.0 + y, 3.0, 4.0 - k as f32 * 0.5),
                    if k == 1 { ROOF1 } else { ROOF2 },
                )
                .tag("flag", f);
            }
        }
    }
}

/// Water on the deck of a leaking cell.
fn leak(w: &World, d: &mut DrawList, r: Rect, c: &BoatCell) {
    let t = (w.tick / 15) as u32;
    for i in 0..c.leak as u32 {
        let x = r.x + 2.0 + ((i * 5 + t) % 10) as f32;
        let y = r.y + 3.0 + ((i * 3) % 9) as f32;
        d.rect(Rect::new(x, y, 3.0, 2.0), WATER3)
            .tag("leak", c.floor as u32);
    }
}

/// The world point of a cell's middle on its floor, as drawn.
pub fn cell_center(b: &Boat, floor: u8, col: i32, row: i32) -> Vec2 {
    b.cell_rect(col, row).center() - vec2(0.0, lift(floor)) + vec2(0.0, CELL * 0.0)
}

pub const SKIN: [Color; 4] = [
    Color::hex(0xf1c7a0),
    Color::hex(0xd59a6a),
    Color::hex(0xa8683f),
    Color::hex(0x6e4128),
];
pub const HAIR: [Color; 5] = [
    Color::hex(0x2a1d16),
    Color::hex(0x5a3820),
    Color::hex(0xb07a3a),
    Color::hex(0xd8c070),
    Color::hex(0x8a8a8a),
];
pub const SHIRT: [Color; 6] = [
    Color::hex(0x2f7fcf),
    Color::hex(0xd84a3c),
    Color::hex(0x4aa64c),
    Color::hex(0xf0b63a),
    Color::hex(0x9256c2),
    Color::hex(0xe0ddd0),
];

/// The crew standing, walking, working or asleep on floor `f`, seen from above.
fn crew_on_floor(w: &World, d: &mut DrawList, f: u8, off: Vec2) {
    if f == 0
        && let Some(pet) = &w.pet
    {
        dog(w, d, pet, off);
    }
    let gathered = |m: &crate::crew::Member| m.job == crate::crew::Job::Gather && m.path.is_empty();
    // A fiddler among the passengers plays before any of the crew does.
    let fiddler = w
        .fares
        .riders
        .iter()
        .filter(|r| r.trade == crate::fares::Trade::Fiddler && gathered(&r.m))
        .map(|r| r.m.id)
        .min()
        .or_else(|| w.crew.iter().filter(|m| gathered(m)).map(|m| m.id).min());
    // Cold enough to see your breath: winter mornings and evenings.
    // A steamer close alongside: those on deck wave to it.
    let alongside = w
        .steamer
        .is_some_and(|s| (s.pos.x - w.boat.center().x).abs() < 110.0);
    let winter = w.season() == crate::weather::Season::Winter;
    let wet = matches!(
        w.weather(),
        crate::weather::Weather::Rain | crate::weather::Weather::Storm
    );
    let cold = winter && {
        let (_, hour) = w.clock();
        !(9.0..18.0).contains(&hour)
    };
    for m in w.aboard().filter(|m| m.floor == f) {
        let rider = w.fares.riders.iter().find(|r| r.m.id == m.id);
        // Those listening sway a little to the tune.
        let sway = if gathered(m) && Some(m.id) != fiddler {
            (trig::sin(w.tick as f32 * 0.1 + m.id as f32) * 1.2).round()
        } else {
            0.0
        };
        let p = match m.land {
            Some(at) => crate::draw::fl(at),
            None => {
                crate::draw::fl(m.world(&w.boat) + off)
                    + vec2(sway, 0.0)
                    + crate::chores_draw::seat(m)
            }
        };
        let skin = SKIN[(m.look % 4) as usize];
        let hair = HAIR[((m.look / 4) % 5) as usize];
        let shirt = SHIRT[((m.look / 20) % 6) as usize];
        let id = m.id;
        let asleep = (m.job == crate::crew::Job::Sleep || crate::chores_draw::dozing(m))
            && m.path.is_empty();
        if asleep {
            // Lying down, head on the pillow, a blanket over them.
            d.rect(Rect::new(p.x - 4.0, p.y - 3.0, 4.0, 7.0), shirt)
                .tag("crew", id);
            d.rect(Rect::new(p.x - 2.0, p.y - 4.0, 9.0, 8.0), CLOTH1)
                .tag("crew", id);
            d.rect(Rect::new(p.x - 2.0, p.y + 2.0, 9.0, 2.0), CLOTH0)
                .tag("crew", id);
            d.rect(Rect::new(p.x - 2.0, p.y - 4.0, 1.0, 8.0), CLOTH2)
                .tag("crew", id);
            d.rect(Rect::new(p.x + 1.0, p.y - 1.0, 5.0, 1.0), CLOTH2)
                .tag("crew", id);
            d.rect(Rect::new(p.x - 6.0, p.y - 2.0, 4.0, 5.0), skin)
                .tag("crew", id);
            d.rect(Rect::new(p.x - 7.0, p.y - 3.0, 2.0, 6.0), hair)
                .tag("crew", id);
            d.rect(Rect::new(p.x - 5.0, p.y - 3.0, 2.0, 1.0), hair)
                .tag("crew", id);
            if (w.tick / 40).is_multiple_of(3) {
                d.text(p + vec2(2.0, -12.0), "z", WHITE).tag("zzz", id);
            }
            continue;
        }
        let walking = !m.path.is_empty();
        let step = if walking && (w.tick / 8 + u64::from(id)).is_multiple_of(2) {
            1.0
        } else {
            0.0
        };
        figure_draw::shadow(d, p, "crew_shadow", id);
        let waving = alongside && !walking;
        let pose = Pose {
            step: if walking { 1 + step as u32 } else { 0 },
            right: !waving,
            ..Pose::STAND
        };
        figure_draw::figure(d, p, m.look, pose, "crew", id);
        if waving {
            // Waving to the steamer going by, the arm up and down.
            let up = (w.tick / 12 + u64::from(id)).is_multiple_of(2);
            let tip = if up { vec2(7.0, -5.0) } else { vec2(8.0, -2.0) };
            d.line(p + vec2(4.0, 1.0), p + tip, skin)
                .tag("crew_wave", id);
        }
        if winter {
            // A knitted scarf and woolly hat, each in its own colors.
            const WOOL: [Color; 5] = [
                Color::rgb(220, 60, 52),
                Color::rgb(50, 122, 204),
                Color::rgb(240, 190, 50),
                Color::rgb(70, 166, 92),
                Color::rgb(172, 90, 192),
            ];
            let scarf = WOOL[(m.look % 5) as usize];
            let cap = WOOL[((m.look / 5 + 2) % 5) as usize];
            d.rect(Rect::new(p.x - 3.0, p.y + 1.0, 7.0, 1.0), scarf)
                .tag("scarf", id);
            d.rect(Rect::new(p.x + 1.0, p.y + 2.0, 1.0, 3.0), scarf)
                .tag("scarf", id);
            d.rect(Rect::new(p.x - 3.0, p.y - 4.0, 7.0, 2.0), cap)
                .tag("scarf", id);
            d.rect(Rect::new(p.x - 2.0, p.y - 5.0, 5.0, 1.0), cap)
                .tag("scarf", id);
            d.rect(Rect::new(p.x, p.y - 6.0, 1.0, 1.0), WHITE)
                .tag("scarf", id);
        }
        if let Some(r) = rider
            && !(wet || winter)
        {
            crate::fares_draw::wear(d, p, r.trade, id);
        }
        if wet && !winter {
            // A yellow oilskin hat in the rain: a wide brim, its back flap
            // over the neck, a crown with a crease, and a wet shine on top.
            const OIL0: Color = Color::rgb(168, 118, 30);
            const OIL1: Color = Color::rgb(226, 178, 48);
            const OIL2: Color = Color::rgb(252, 222, 110);
            d.rect(Rect::new(p.x - 4.0, p.y - 4.0, 8.0, 3.0), OIL1)
                .tag("rain_hat", id);
            d.rect(Rect::new(p.x - 3.0, p.y - 5.0, 6.0, 1.0), OIL1)
                .tag("rain_hat", id);
            d.rect(Rect::new(p.x - 4.0, p.y - 2.0, 8.0, 1.0), OIL0)
                .tag("rain_hat", id);
            // And the coat that goes with it.
            d.rect(Rect::new(p.x - 3.0, p.y + 2.0, 7.0, 3.0), OIL1)
                .tag("rain_hat", id);
            d.rect(Rect::new(p.x + 3.0, p.y + 2.0, 1.0, 3.0), OIL0)
                .tag("rain_hat", id);
            d.rect(Rect::new(p.x, p.y + 2.0, 1.0, 3.0), OIL0)
                .tag("rain_hat", id);
            d.rect(Rect::new(p.x - 2.0, p.y - 6.0, 4.0, 3.0), OIL1)
                .tag("rain_hat", id);
            d.rect(Rect::new(p.x - 2.0, p.y - 3.0, 4.0, 1.0), OIL0)
                .tag("rain_hat", id);
            d.rect(Rect::new(p.x - 2.0, p.y - 6.0, 2.0, 1.0), OIL2)
                .tag("rain_hat", id);
            d.rect(Rect::new(p.x - 3.0, p.y - 4.0, 1.0, 1.0), OIL2)
                .tag("rain_hat", id);
        }
        if cold {
            // Breath clouding in the cold air, now and then.
            let phase = (w.tick + u64::from(id) * 37) % 150;
            if phase < 30 {
                let k = phase as f32 / 30.0;
                let a = (170.0 * (1.0 - k)) as u8;
                let r = 2.0 + k * 2.0;
                d.rect(
                    Rect::new(p.x + 3.0 + k * 4.0, p.y - 5.0 - k * 4.0, r, r - 1.0),
                    Color::rgba(235, 240, 250, a),
                )
                .tag("breath", id);
            }
        }
        if crate::birthday::hat(w, m) {
            // A paper party hat, striped, with a bobble on top.
            let hat = [
                Color::rgb(245, 120, 175),
                Color::rgb(255, 225, 90),
                Color::rgb(130, 200, 250),
            ][(id % 3) as usize];
            d.rect(Rect::new(p.x - 2.0, p.y - 5.0, 4.0, 2.0), hat)
                .tag("party_hat", id);
            d.rect(Rect::new(p.x - 1.0, p.y - 7.0, 2.0, 2.0), hat)
                .tag("party_hat", id);
            d.rect(Rect::new(p.x - 1.0, p.y - 5.0, 2.0, 1.0), WHITE)
                .tag("party_hat", id);
            d.rect(Rect::new(p.x, p.y - 8.0, 1.0, 1.0), WHITE)
                .tag("party_hat", id);
        }
        if m.land.is_some() && rider.is_none() {
            crate::moor::draw_tool(w, d, m, p);
        }
        if let Some(r) = rider {
            crate::fares_draw::luggage(d, r, p);
        }
        if let Some(l) = w.fares.in_arms(id)
            && rider.is_none()
        {
            crate::fares_draw::in_arms(w, d, l, p);
        }
        if m.job == crate::crew::Job::Fish && m.path.is_empty() {
            let t = w.tick as f32 / 60.0 + id as f32;
            let tip = p + vec2(9.0, 9.0 + trig::sin(t * 1.7));
            d.line(p + vec2(2.0, 1.0), tip, WOOD4).tag("rod", id);
            d.rect(Rect::new(tip.x + 1.0, tip.y + 4.0, 1.0, 1.0), ROOF3)
                .tag("bobber", id);
        }
        crate::chores_draw::props(w, d, m, p);
        // An armful of goods for a piece marked out, held up over the head.
        if let Some(g) = crate::stores::Good::ALL
            .into_iter()
            .find(|&g| m.carry.get(g) > 0)
        {
            let load = Rect::new(p.x - 3.0, p.y - 9.0 + step, 7.0, 4.0);
            d.rect(load, crate::draw::good_color(g)).tag("load", id);
            d.rect(Rect::new(load.x, load.bottom() - 1.0, load.w, 1.0), INK)
                .blend(Blend::Darker)
                .tag("load", id);
        }
        let working = matches!(m.job, crate::crew::Job::Repair | crate::crew::Job::Build);
        if working && m.path.is_empty() && (w.tick / 10).is_multiple_of(2) {
            d.rect(Rect::new(p.x + 3.0, p.y - 3.0, 2.0, 2.0), STONE3)
                .tag("hammer", id);
        }
        if Some(id) == fiddler && gathered(m) {
            fiddle(w, d, p, id);
        }
        if m.food.min(m.water) < 0.12 {
            d.text(p + vec2(-3.0, -14.0), "!", FIRE2).tag("need", id);
        }
    }
}

/// A fiddle under the chin, the bow going, and notes rising off it.
fn fiddle(w: &World, d: &mut DrawList, p: Vec2, id: u32) {
    d.rect(Rect::new(p.x + 2.0, p.y - 1.0, 5.0, 3.0), WOOD3)
        .tag("fiddle", id);
    d.rect(Rect::new(p.x + 6.0, p.y, 3.0, 1.0), WOOD0)
        .tag("fiddle", id);
    let bow = trig::sin(w.tick as f32 * 0.2) * 3.0;
    d.line(p + vec2(1.0 + bow, 4.0), p + vec2(7.0 + bow, -3.0), CLOTH2)
        .tag("bow", id);
    for k in 0..3u32 {
        let phase = (w.tick as f32 / 90.0 + k as f32 / 3.0) % 1.0;
        let n = crate::draw::fl(
            p + vec2(
                4.0 + phase * 6.0 + trig::sin(phase * 9.0 + k as f32) * 2.0,
                -8.0 - phase * 16.0,
            ),
        );
        let a = (230.0 * (1.0 - phase)) as u8;
        let c = Color::rgba(242, 239, 230, a);
        d.rect(Rect::new(n.x, n.y, 2.0, 2.0), c)
            .tag("note", id * 4 + k);
        d.rect(Rect::new(n.x + 1.0, n.y - 4.0, 1.0, 4.0), c)
            .tag("note", id * 4 + k);
        if k == 1 {
            d.rect(Rect::new(n.x + 2.0, n.y - 4.0, 2.0, 1.0), c)
                .tag("note", id * 4 + k);
        }
    }
}

/// The ship's dog, seen from above: trotting with its tail up, sniffing, or
/// curled up asleep.
fn dog(w: &World, d: &mut DrawList, pet: &crate::pet::Pet, off: Vec2) {
    let p = crate::draw::fl(w.boat.pos + pet.at * crate::boat::CELL + off);
    let s = if pet.right { 1.0 } else { -1.0 };
    d.circle(p + vec2(1.0, 2.0), 4.0, INK)
        .blend(Blend::Darker)
        .tag("dog_shadow", 0);
    if pet.asleep(w.night()) {
        d.circle(p, 4.0, SAND2).tag("dog", 0);
        d.circle(p + vec2(s * 2.0, 1.0), 2.0, SAND3).tag("dog", 0);
        d.rect(Rect::new(p.x - s * 4.0 - 1.0, p.y + 1.0, 3.0, 2.0), SAND1)
            .tag("dog", 0);
        if (w.tick / 50).is_multiple_of(3) {
            d.text(p + vec2(2.0, -11.0), "z", WHITE).tag("zzz", 99);
        }
        return;
    }
    let trot = pet.trotting() && (w.tick / 6).is_multiple_of(2);
    let leg = if trot { 1.0 } else { 0.0 };
    // Legs, body, head with ears, and a wagging tail.
    for (dx, dy) in [(-2.0, -3.0), (2.0, -3.0), (-2.0, 2.0), (2.0, 2.0)] {
        let shift = if dx * s > 0.0 { leg } else { -leg };
        d.rect(Rect::new(p.x + dx + shift, p.y + dy, 1.0, 2.0), SAND0)
            .tag("dog", 0);
    }
    d.rect(Rect::new(p.x - 4.0, p.y - 2.0, 8.0, 4.0), SAND2)
        .tag("dog", 0);
    let head = p + vec2(s * 5.0, -1.0);
    d.circle(head, 2.5, SAND2).tag("dog", 0);
    d.rect(
        Rect::new(head.x + s * 2.0 - 0.5, head.y - 0.5, 1.0, 1.0),
        INK,
    )
    .tag("dog", 0);
    d.rect(Rect::new(head.x - 1.0, head.y - 3.0, 2.0, 1.0), SAND0)
        .tag("dog", 0);
    d.rect(Rect::new(head.x - 1.0, head.y + 2.0, 2.0, 1.0), SAND0)
        .tag("dog", 0);
    let wag = if (w.tick / 5).is_multiple_of(2) {
        -1.0
    } else {
        1.0
    };
    d.line(
        p + vec2(-s * 4.0, 0.0),
        p + vec2(-s * 7.0, wag * 2.0),
        SAND1,
    )
    .tag("dog_tail", 0);
}

/// The trim's paint, dark and light.
pub fn paint_colors(l: Look) -> (Color, Color) {
    match l {
        Look::BluePaint => (WATER0, WATER2),
        Look::RedPaint => (ROOF1, ROOF2),
        Look::GreenPaint => (LEAF1, LEAF3),
        _ => (FIELD1, FIRE2),
    }
}

/// The looks bought at the towns, on the boat: a swan at the prow, a bell on
/// the bow, lanterns along the near rail and a weathervane over the top floor.
fn looks(w: &World, d: &mut DrawList, off: Vec2) {
    let b = &w.boat;
    let hull = b.hull_rect();
    let hull = Rect::new(hull.x, hull.y + off.y, hull.w, hull.h);
    let t = w.tick as f32;
    copper(w, d, off);
    if w.purse.has(Look::Swan) {
        let p = fl(vec2(hull.right() + 5.0 + bow_most(b), hull.center().y));
        let bob = (trig::sin(t * 0.05) * 0.6).round();
        let p = p + vec2(0.0, bob);
        d.ellipse(p + vec2(2.0, 3.0), 6.0, 3.0, INK)
            .blend(Blend::Darker)
            .tag("swan", 0);
        d.ellipse(p, 6.0, 3.0, SNOW1).tag("swan", 0);
        d.ellipse(p + vec2(-1.0, -1.0), 5.0, 2.0, WHITE)
            .tag("swan", 0);
        // The neck, curved up and over, and the head looking downstream.
        for (a, z) in [
            (vec2(3.0, -1.0), vec2(4.0, -6.0)),
            (vec2(4.0, -6.0), vec2(6.0, -9.0)),
        ] {
            d.line(p + a, p + z, WHITE).tag("swan", 0);
            d.line(p + a + vec2(1.0, 0.0), p + z + vec2(1.0, 0.0), SNOW1)
                .tag("swan", 0);
        }
        d.rect(Rect::new(p.x + 6.0, p.y - 11.0, 3.0, 3.0), WHITE)
            .tag("swan", 0);
        d.rect(Rect::new(p.x + 9.0, p.y - 10.0, 2.0, 1.0), FIRE1)
            .tag("swan", 0);
        d.rect(Rect::new(p.x + 7.0, p.y - 11.0, 1.0, 1.0), INK)
            .tag("swan", 0);
    }
    if w.purse.has(Look::Bell) {
        let foot = fl(vec2(hull.right(), hull.y + 3.0));
        let top = foot - vec2(0.0, 9.0);
        d.line(foot, top, WOOD0).tag("bell", 0);
        d.line(top, top + vec2(-4.0, 0.0), WOOD0).tag("bell", 0);
        // It swings a while after it is rung, coming into a town.
        let rung = w.purse.seen > 0 && w.tick.saturating_sub(w.purse.arrived) < 90;
        let swing = if rung && (w.tick / 6).is_multiple_of(2) {
            1.0
        } else {
            0.0
        };
        let at = top + vec2(-5.0 + swing, 1.0);
        d.rect(Rect::new(at.x, at.y, 3.0, 4.0), FIELD2)
            .tag("bell", 0);
        d.rect(Rect::new(at.x - 1.0, at.y + 3.0, 5.0, 1.0), FIELD1)
            .tag("bell", 0);
        d.rect(Rect::new(at.x, at.y, 1.0, 2.0), FIRE2)
            .tag("bell", 0);
    }
    if w.purse.has(Look::Lanterns) {
        let dark = w.night();
        for (k, p) in lantern_spots(w).into_iter().enumerate() {
            let p = p + off;
            d.line(p - vec2(0.0, 2.0), p, WOOD0)
                .tag("paper_lantern", k as u32);
            let (body, band) = match (dark, k % 3) {
                (false, 0) => (ROOF2, ROOF1),
                (false, 1) => (FIELD2, FIELD1),
                (false, _) => (CLOTH2, CLOTH1),
                (true, 0) => (ROOF3, FIRE1),
                (true, 1) => (FIRE2, FIRE1),
                (true, _) => (Color::rgb(255, 240, 200), FIRE2),
            };
            d.rect(Rect::new(p.x - 1.0, p.y, 4.0, 4.0), body)
                .tag("paper_lantern", k as u32);
            d.rect(Rect::new(p.x - 1.0, p.y + 2.0, 4.0, 1.0), band)
                .tag("paper_lantern", k as u32);
        }
    }
    if w.purse.has(Look::Vane) {
        let f = b.top_floor().min(w.shown_floor());
        let Some(c) = b
            .cells
            .iter()
            .filter(|c| c.floor == f)
            .max_by_key(|c| (c.col, -c.row))
        else {
            return;
        };
        let r = b.cell_rect(c.col, c.row);
        let foot = fl(vec2(r.center().x, r.y + 4.0 - lift(f)) + off);
        let top = foot - vec2(0.0, 14.0);
        d.line(foot, top, STONE0).tag("vane", 0);
        d.rect(Rect::new(top.x - 2.0, top.y + 4.0, 5.0, 1.0), STONE1)
            .tag("vane", 0);
        // A fish on a pin, turning slowly, and quicker in a storm.
        let quick = if matches!(w.weather(), crate::weather::Weather::Storm) {
            0.06
        } else {
            0.012
        };
        let a = t * quick + trig::sin(t * 0.031) * 0.9;
        let (sn, cs) = trig::sin_cos(a);
        let dir = vec2(cs, sn * 0.5);
        let head = top + dir * 5.0;
        let tail = top - dir * 5.0;
        d.line(fl(tail), fl(head), STONE0).tag("vane", 0);
        d.rect(
            Rect::new(
                crate::draw::snap(head.x) - 1.0,
                crate::draw::snap(head.y) - 1.0,
                3.0,
                2.0,
            ),
            FIELD2,
        )
        .tag("vane", 0);
        let side = vec2(-dir.y, dir.x) * 2.0;
        d.line(fl(tail + side), fl(tail - side), FIELD2)
            .tag("vane", 0);
    }
}

/// The shipwright's copper on the hull's edges: the bow's end, then the near
/// side and the far side as the grades go up.
fn copper(w: &World, d: &mut DrawList, off: Vec2) {
    let g = w.purse.grade(crate::towns::Fitting::Copper);
    if g == 0 {
        return;
    }
    let b = &w.boat;
    for (x, y, k) in bow(b) {
        d.rect(Rect::new(x + k - 1.0, y + off.y, 2.0, 2.0), FIRE0)
            .tag("copper", 0);
    }
    for c in b.cells.iter().filter(|c| c.floor == 0) {
        let r = b.cell_rect(c.col, c.row);
        let r = Rect::new(r.x + off.x, r.y + off.y, r.w, r.h);
        let mut edge = |e: Rect| {
            d.rect(e, FIRE0).tag("copper", 0);
        };
        if g >= 2 && !is(b, 0, c.col, c.row + 1) {
            edge(Rect::new(r.x, r.bottom() + FREEBOARD - 2.0, r.w, 1.0));
        }
        if g >= 3 && !is(b, 0, c.col, c.row - 1) {
            edge(Rect::new(r.x, r.y - 1.0, r.w, 2.0));
        }
        if g >= 3 && !is(b, 0, c.col - 1, c.row) {
            edge(Rect::new(r.x - 1.0, r.y, 2.0, r.h));
        }
    }
}

/// Where the paper lanterns hang: from the near rail of the hull, on every
/// other cell, clear of the flower boxes.
pub fn lantern_spots(w: &World) -> Vec<Vec2> {
    if !w.purse.has(Look::Lanterns) {
        return Vec::new();
    }
    let b = &w.boat;
    b.cells
        .iter()
        .filter(|c| c.floor == 0 && !is(b, 0, c.col, c.row + 1) && c.col.rem_euclid(2) == 1)
        .map(|c| {
            let r = b.cell_rect(c.col, c.row);
            fl(vec2(r.x + 7.0, r.bottom() + 2.0))
        })
        .collect()
}

/// The glow of the paper lanterns after dark.
pub fn lantern_lights(w: &World, d: &mut DrawList) {
    for (k, p) in lantern_spots(w).into_iter().enumerate() {
        d.light(p + vec2(1.0, 2.0), 22.0, Color::rgb(255, 200, 130))
            .bands(4)
            .dither()
            .tag("paper_lantern_light", k as u32);
    }
}
