//! A gull that drops onto the boat now and then: it glides in from upstream,
//! sits on the rail of the top floor a while, and flies off downstream when
//! its time is up or someone walks too close. It changes nothing.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::World;
use crate::boat::Boat;
use crate::colors::*;
use crate::draw::fl;
use crate::river::{hash, unit};

/// Steps in each window that may bring a gull, and the chance one comes.
pub const WINDOW: u64 = 900;
pub const CHANCE: f32 = 0.3;
/// How far off it starts gliding in, px, and how fast it comes and goes.
const FAR: f32 = 260.0;
const GLIDE: f32 = 1.4;
/// Steps it sits, at the least and at the most.
const SIT_MIN: u32 = 600;
const SIT_SPAN: u32 = 900;
/// How near someone walks before it takes off, px.
pub const SHY: f32 = 14.0;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Flight {
    Coming,
    Sitting,
    Going,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Gull {
    /// The cell it sits on, on the top floor.
    pub floor: u8,
    pub col: i32,
    pub row: i32,
    /// Where it is from its perch, px.
    pub off: Vec2,
    pub flight: Flight,
    /// Steps it has left to sit.
    pub sit: u32,
}

/// The cells of the top floor on the boat's edge, where a rail is.
fn rails(boat: &Boat) -> Vec<(i32, i32)> {
    let f = boat.top_floor();
    boat.cells
        .iter()
        .filter(|c| c.floor == f)
        .filter(|c| {
            [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|(dc, dr)| !boat.has(f, c.col + dc, c.row + dr))
        })
        .map(|c| (c.col, c.row))
        .collect()
}

/// A rail cell with nobody near it, picked by `h`.
fn free_rail(w: &World, h: u32) -> Option<(i32, i32)> {
    let f = w.boat.top_floor();
    let spots: Vec<_> = rails(&w.boat)
        .into_iter()
        .filter(|&(col, row)| {
            let p = w.boat.cell_rect(col, row).center() - vec2(0.0, crate::boat_draw::lift(f));
            !w.aboard()
                .any(|m| m.floor == f && m.world(&w.boat).distance(p) < SHY * 1.5)
        })
        .collect();
    (!spots.is_empty()).then(|| spots[h as usize % spots.len()])
}

/// Where its perch is in the world.
pub fn perch(boat: &Boat, g: &Gull) -> Vec2 {
    boat.cell_rect(g.col, g.row).center() - vec2(0.0, crate::boat_draw::lift(g.floor))
}

/// Whether the weather lets gulls about.
fn fair(w: &World) -> bool {
    use crate::weather::Weather;
    !w.night() && !matches!(w.weather(), Weather::Storm | Weather::Fog)
}

/// One step: maybe a gull comes, and the one there is glides, sits or goes.
pub fn step(w: &mut World, events: &mut Vec<crate::Event>) {
    if w.gull.is_none() {
        if !w.tick.is_multiple_of(WINDOW) || !fair(w) {
            return;
        }
        let h = hash(w.river.seed ^ 0x6011, (w.tick / WINDOW) as u32);
        if unit(h) >= CHANCE {
            return;
        }
        let Some((col, row)) = free_rail(w, hash(h, 1)) else {
            return;
        };
        w.gull = Some(Gull {
            floor: w.boat.top_floor(),
            col,
            row,
            off: vec2(-FAR, -FAR * 0.4),
            flight: Flight::Coming,
            sit: SIT_MIN + hash(h, 2) % SIT_SPAN,
        });
        return;
    }
    let fine = fair(w);
    let crowd_at_perch = w.gull.as_ref().is_some_and(|g| {
        g.flight == Flight::Coming
            && w.crew.iter().any(|m| {
                m.floor == g.floor && m.world(&w.boat).distance(perch(&w.boat, g)) < SHY * 1.5
            })
    });
    let top = w.boat.top_floor();
    let spare = if crowd_at_perch {
        free_rail(w, hash(w.river.seed ^ 0x6012, w.tick as u32))
    } else {
        None
    };
    let Some(g) = &mut w.gull else { return };
    // The boat changed under it: it goes.
    if !w.boat.has(g.floor, g.col, g.row) && g.flight != Flight::Going {
        g.flight = Flight::Going;
    }
    let at = perch(&w.boat, g) + g.off;
    let crowded = w
        .crew
        .iter()
        .any(|m| m.floor == g.floor && m.world(&w.boat).distance(at) < SHY);
    let mut landed = false;
    match g.flight {
        Flight::Coming => {
            let len = g.off.length();
            // Someone is standing on its perch as it comes in: it picks
            // another free rail, or gives up.
            if crowd_at_perch {
                match spare {
                    Some((col, row)) => {
                        let old = perch(&w.boat, g) + g.off;
                        g.floor = top;
                        g.col = col;
                        g.row = row;
                        g.off = old - perch(&w.boat, g);
                    }
                    None => g.flight = Flight::Going,
                }
                return;
            }
            if len <= GLIDE {
                g.off = Vec2::ZERO;
                g.flight = Flight::Sitting;
                let at = perch(&w.boat, g);
                events.push(crate::Event::Gull { x: at.x, y: at.y });
                landed = true;
            } else {
                g.off -= g.off / len * GLIDE;
            }
        }
        Flight::Sitting => {
            g.sit = g.sit.saturating_sub(1);
            if g.sit == 0 || crowded || !fine {
                g.flight = Flight::Going;
            }
        }
        Flight::Going => {
            g.off += vec2(GLIDE * 1.4, -GLIDE * 0.5);
            if g.off.length() > FAR * 1.5 {
                w.gull = None;
            }
        }
    }
    // The dog takes a dim view of it, now and then.
    if landed
        && w.pet.is_some()
        && crate::river::hash(w.river.seed, w.tick as u32).is_multiple_of(BARK_EVERY)
    {
        let k = crate::river::hash3(w.river.seed, w.tick as u32, 0xBA2C) as usize % BARKS.len();
        w.say(BARKS[k]);
    }
}

/// What comes of it.
pub const BARKS: [&str; 5] = [
    "Biscuit barks at the gull on the rail. The gull doesn't care.",
    "Biscuit barks at a gull. The gull says something back.",
    "Biscuit and a gull stare at each other until one of them yawns.",
    "Biscuit sees a gull off the rail, and is very proud of it.",
    "A gull lands on the rail. Biscuit thinks about it, and lies down again.",
];

/// One gull in this many gets barked at.
pub const BARK_EVERY: u32 = 3;

/// The gull, over the boat.
pub fn draw(w: &World, d: &mut DrawList) {
    let Some(g) = &w.gull else { return };
    if g.floor > w.shown_floor() {
        return;
    }
    let p = fl(perch(&w.boat, g) + g.off);
    if g.flight == Flight::Sitting {
        d.rect(Rect::new(p.x - 3.0, p.y + 2.0, 7.0, 2.0), INK)
            .blend(Blend::Darker)
            .tag("gull_shadow", 0);
        // Body, grey back, head toward the bow, a yellow bill.
        d.rect(Rect::new(p.x - 3.0, p.y - 2.0, 6.0, 3.0), WHITE)
            .tag("gull", 0);
        d.rect(Rect::new(p.x - 3.0, p.y - 2.0, 4.0, 1.0), SNOW2)
            .tag("gull", 0);
        d.rect(Rect::new(p.x + 2.0, p.y - 4.0, 2.0, 2.0), WHITE)
            .tag("gull", 0);
        d.rect(Rect::new(p.x + 4.0, p.y - 3.0, 1.0, 1.0), FIRE1)
            .tag("gull", 0);
        d.rect(Rect::new(p.x - 4.0, p.y - 1.0, 1.0, 1.0), INK)
            .tag("gull", 0);
    } else {
        let flap = (w.tick / 10).is_multiple_of(2);
        let (back, spread) = if flap { (2.0, 5.0) } else { (4.0, 3.0) };
        d.line(p, p + vec2(-back, -spread), WHITE).tag("gull", 0);
        d.line(p, p + vec2(-back, spread), WHITE).tag("gull", 0);
        d.rect(Rect::new(p.x - 2.0, p.y, 3.0, 1.0), SNOW2)
            .tag("gull", 0);
        d.rect(Rect::new(p.x - 2.0, p.y + 24.0, 4.0, 1.0), INK)
            .blend(Blend::Darker)
            .tag("gull_shadow", 0);
    }
}
