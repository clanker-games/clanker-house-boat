//! The river map, the first page of the book: the next miles from the boat,
//! with the landmarks, the regions and the forks, each fork's two ways and
//! what they bring. Up and down, or a tap on a way, pick the way round the
//! next island; the helm takes it.

use engine::prelude::*;

use crate::colors::*;
use crate::draw::BOOK;
use crate::forks::{self, Fork};
use crate::landmarks::{self, Landmark};
use crate::river::MILE;
use crate::{VIEW_H, VIEW_W, World};

/// How many miles the map shows ahead of the boat.
pub const SHOW_MILES: f32 = 8.0;
pub const WIDE: f32 = 440.0;
pub const TALL: f32 = 206.0;

pub fn panel() -> Rect {
    Rect::new(
        ((VIEW_W - WIDE) * 0.5).floor(),
        ((VIEW_H - TALL) * 0.5).floor(),
        WIDE,
        TALL,
    )
}

/// The band of the map the river runs along.
fn strip() -> Rect {
    let p = panel();
    Rect::new(p.x + 24.0, p.y + 96.0, p.w - 48.0, 10.0)
}

/// Where the map starts, in the world.
fn start(w: &World) -> f32 {
    w.boat.center().x - MILE * 0.4
}

/// The map's x for a world x.
fn px(w: &World, x: f32) -> f32 {
    let s = strip();
    s.x + (x - start(w)) / (SHOW_MILES * MILE) * s.w
}

/// The short name of a landmark, to fit the map.
fn short(l: Landmark) -> &'static str {
    match l {
        Landmark::Landing => "LANDING",
        Landmark::Barge => "BARGE",
        Landmark::Market => "MARKET",
        Landmark::Lock => "LOCK",
        Landmark::Bridge => "BRIDGE",
        Landmark::Herons => "HERONS",
        Landmark::Lighthouse => "LIGHT",
        Landmark::Mill => "MILL",
        Landmark::Ferry => "FERRY",
        Landmark::Lanterns => "LANTERNS",
    }
}

/// The forks the map shows.
pub fn forks_shown(w: &World) -> Vec<Fork> {
    let x0 = start(w);
    forks::between(w.river.seed, x0, x0 + SHOW_MILES * MILE)
        .into_iter()
        .filter(|f| px(w, (f.x0 + f.x1) * 0.5) < strip().right() - 10.0)
        .collect()
}

/// The fork whose way can still be picked: the next one whose island the boat
/// has not reached.
pub fn pickable(w: &World) -> Option<Fork> {
    let right = w.boat.hull_rect().right();
    w.fork_ahead().filter(|f| right < f.x0)
}

/// The label of a fork's way on the map: above the strip for the upper way,
/// below for the lower one.
pub fn way_rect(w: &World, f: &Fork, side: i8) -> Rect {
    let s = strip();
    let mid = px(w, (f.x0 + f.x1) * 0.5);
    let wide = 124.0;
    let x = (mid - wide * 0.5).clamp(s.x - 16.0, s.right() + 16.0 - wide);
    let y = if side < 0 { s.y - 46.0 } else { s.y + 26.0 };
    Rect::new(x, y, wide, 22.0)
}

/// The way picked for a fork on the map, if one was.
fn picked(w: &World, f: &Fork) -> Option<i8> {
    w.picks.iter().find(|(n, _)| *n == f.n).map(|&(_, s)| s)
}

/// Picks a way round the next fork. Returns whether there was one to pick.
pub fn pick(w: &mut World, side: i8) -> bool {
    let Some(f) = pickable(w) else {
        return false;
    };
    w.picks.retain(|(n, _)| *n != f.n);
    w.picks.push((f.n, side));
    if w.picks.len() > 4 {
        w.picks.remove(0);
    }
    let way = f.way(side);
    w.say(format!(
        "The helm will take {} round the island, for {}.",
        way.name(),
        way.brings()
    ));
    true
}

/// The map's page of the book.
pub fn draw(w: &World, d: &mut DrawList, head: impl Fn(&mut DrawList, Rect)) {
    let p = panel();
    d.rect(p, BOOK).tag("journal", 0);
    d.rect_outline(p, WOOD3).tag("journal", 0);
    head(d, p);
    let s = strip();
    let x_end = start(w) + SHOW_MILES * MILE;
    // The regions along the top, each in its color.
    let size = MILE * crate::river::REGION_MILES;
    let mut x = (start(w) / size).floor() * size;
    while x < x_end {
        let region = w.river.region(x + 1.0);
        let a = px(w, x).max(s.x);
        let b = px(w, x + size).min(s.right());
        if b > a {
            let color = match region {
                crate::river::Region::Highland => STONE2,
                crate::river::Region::Pines => LEAF3,
                crate::river::Region::Farmland => FIELD2,
                crate::river::Region::Town => ROOF1,
                crate::river::Region::Marsh => MARSH2,
                crate::river::Region::Delta => SAND2,
            };
            d.rect(Rect::new(a, s.y - 70.0, b - a - 1.0, 3.0), color)
                .tag("map_region", 0);
            let name = region.name().to_uppercase();
            if b - a > 8.0 * name.len() as f32 {
                d.text(vec2(a + 2.0, s.y - 66.0), name, color)
                    .tag("map_region", 0);
            }
        }
        x += size;
    }
    // The river: one band, split round each island.
    let shown = forks_shown(w);
    let mut x = start(w);
    let step = MILE * 0.05;
    while x < x_end {
        let a = px(w, x);
        let b = px(w, x + step) + 0.5;
        let fork = shown.iter().find(|f| {
            let (s0, s1) = f.span();
            x + step > s0 && x < s1
        });
        let spread = fork.map_or(0.0, |f| forks::widening(f, x + step * 0.5));
        let gap = spread * 9.0;
        if gap < 1.0 {
            d.rect(Rect::new(a, s.y, b - a, s.h), WATER2)
                .tag("map_river", 0);
        } else {
            let f = fork.unwrap();
            let chosen = w.way_side(f);
            for side in [-1i8, 1] {
                let y = s.y + s.h * 0.5 + side as f32 * gap - 3.0;
                let color = if side == chosen { WATER4 } else { WATER1 };
                d.rect(Rect::new(a, y, b - a, 6.0), color)
                    .tag("map_river", side as u32);
            }
            if gap > 4.0 {
                d.rect(
                    Rect::new(a, s.y + s.h * 0.5 - gap + 3.0, b - a, gap * 2.0 - 6.0),
                    LEAF2,
                )
                .tag("map_island", 0);
            }
        }
        x += step;
    }
    // Mile marks under the river.
    let mut m = (start(w) / MILE).ceil();
    while m * MILE < x_end {
        let x = px(w, m * MILE);
        d.rect(Rect::new(x, s.bottom() + 2.0, 1.0, 3.0), STONE2)
            .tag("map_mile", 0);
        m += 1.0;
    }
    // The landmarks, a mark on the river and a name under it.
    for (i, (n, kind, lx)) in landmarks::between(start(w), x_end).into_iter().enumerate() {
        let x = px(w, lx).floor();
        let passed = n < w.landmarks.next;
        let color = if passed { STONE1 } else { FIRE2 };
        d.rect(Rect::new(x - 2.0, s.y - 3.0, 5.0, s.h + 6.0), color)
            .tag("map_landmark", i as u32);
        let name = short(kind);
        let tx = (x - 4.0 * name.len() as f32)
            .clamp(p.x + 4.0, p.right() - 4.0 - 8.0 * name.len() as f32);
        d.text(vec2(tx, s.y + 56.0), name, color)
            .tag("map_landmark", i as u32);
    }
    // The towns: a roof on the bank they stand on, the name and what they
    // pay three times over for under the landmarks.
    for (i, t) in crate::towns::between(w.river.seed, start(w), x_end)
        .into_iter()
        .enumerate()
    {
        let x = px(w, t.x).floor();
        if x > s.right() - 4.0 {
            continue;
        }
        let y = if t.top { s.y - 6.0 } else { s.bottom() + 1.0 };
        d.rect(Rect::new(x - 3.0, y, 7.0, 5.0), ROOF2)
            .tag("map_town", i as u32);
        d.rect(Rect::new(x - 2.0, y + 2.0, 5.0, 3.0), CLOTH1)
            .tag("map_town", i as u32);
        let passed = w.purse.seen > t.n;
        let name = t.name.to_uppercase();
        // How many passengers and parcels aboard are for it, on a flag.
        let bound = w.fares.riders.iter().filter(|r| r.to == t.n).count()
            + w.fares.loads.iter().filter(|l| l.to == t.n).count();
        if bound > 0 && !passed {
            let fy = if t.top { y - 9.0 } else { y + 6.0 };
            d.rect(Rect::new(x - 5.0, fy - 1.0, 10.0, 10.0), ROOF1)
                .tag("map_bound", i as u32);
            d.text(vec2(x - 4.0, fy), bound.min(9).to_string(), WHITE)
                .tag("map_bound", i as u32);
        }
        let wants = format!(
            "{} {}",
            t.wants[0].name().to_uppercase(),
            t.wants[1].name().to_uppercase()
        );
        let most = name.len().max(wants.len()) as f32 * 8.0;
        let tx = (x - most * 0.5).clamp(p.x + 4.0, p.right() - 4.0 - most);
        d.text(
            vec2(tx, s.y + 68.0),
            name,
            if passed { STONE2 } else { ROOF3 },
        )
        .tag("map_town", i as u32);
        d.text(
            vec2(tx, s.y + 78.0),
            wants,
            if passed { STONE2 } else { FIELD3 },
        )
        .tag("map_town", i as u32);
    }
    // Each fork's ways, above and below.
    let next = pickable(w);
    for (i, f) in shown.iter().enumerate() {
        let chosen = w.way_side(f);
        for side in [-1i8, 1] {
            let r = way_rect(w, f, side);
            let way = f.way(side);
            let on = side == chosen;
            let open = next.is_some_and(|n| n.n == f.n);
            if on {
                d.rect(r, INK)
                    .tag("map_way", i as u32 * 2 + (side > 0) as u32);
                d.rect_outline(r, if open { FIRE2 } else { WOOD3 })
                    .tag("map_way", i as u32 * 2 + (side > 0) as u32);
            }
            let name = way.name().trim_start_matches("the ").to_uppercase();
            let color = if on { WHITE } else { STONE2 };
            d.text(vec2(r.x + 4.0, r.y + 2.0), name, color)
                .tag("map_way", i as u32 * 2 + (side > 0) as u32);
            d.text(
                vec2(r.x + 4.0, r.y + 12.0),
                way.brings().to_uppercase(),
                if on { FIELD3 } else { STONE2 },
            )
            .tag("map_way", i as u32 * 2 + (side > 0) as u32);
            if crate::tolls::toll_side(w.river.seed, f) == Some(side) {
                let toll = format!("TOLL {}", crate::tolls::price(w, crate::tolls::Toll::Way));
                let at = vec2(r.right() - 4.0 - 8.0 * toll.len() as f32, r.y + 12.0);
                d.text(at, toll, if on { FIRE2 } else { STONE2 })
                    .tag("map_toll", i as u32 * 2 + (side > 0) as u32);
            }
        }
    }
    // The boat.
    let bx = px(w, w.boat.center().x).floor();
    let by = s.y + s.h * 0.5;
    d.rect(Rect::new(bx - 4.0, by - 3.0, 9.0, 6.0), WOOD3)
        .tag("map_boat", 0);
    d.rect_outline(Rect::new(bx - 4.0, by - 3.0, 9.0, 6.0), WHITE)
        .tag("map_boat", 0);
    // How to pick.
    let foot = match next {
        Some(f) => {
            let side = w.way_side(&f);
            let whose = if picked(w, &f).is_some() {
                "YOUR PICK"
            } else {
                "THE HELM'S PICK"
            };
            format!(
                "NEXT FORK: {}, {whose}. UP OR DOWN PICKS.",
                f.way(side).brings().to_uppercase()
            )
        }
        None => "NO FORK TO PICK YET. THE RIVER RUNS ON.".to_string(),
    };
    d.text(vec2(p.x + 8.0, p.bottom() - 13.0), foot, STONE3)
        .tag("map_foot", 0);
}
