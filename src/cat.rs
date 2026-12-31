//! The boat's cat. It walks up the plank at a town one day and is a passenger
//! that never gets off. It goes where it likes, over crates and tables and up
//! the stairs, and what it likes depends on the hour: a bed by day, a lap at
//! the lantern of an evening, a sleeper's feet at night, the boards beside
//! whoever fishes, and any gull that sits down. It changes nothing but the
//! company, and a passenger likes having it by.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::boat::{Boat, CELL, Room};
use crate::crew::{self, Job, Spot};
use crate::river::{hash, hash3};
use crate::towns;
use crate::{Event, World};

/// The first town it may walk aboard at, by the landmark it comes after.
pub const TOWN: u32 = 4;
/// Steps after the boat has tied up that it makes up its mind.
const LOOKS: u32 = 150;
/// Cells a second at a walk, and on a stalk.
const PAD: f32 = 1.5;
const CREEP: f32 = 0.45;

pub const NAMES: [&str; 8] = [
    "Soot", "Cinder", "Smudge", "Inky", "Pepper", "Button", "Moth", "Midnight",
];

/// What it is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mood {
    /// Walking along the quay and up the plank.
    Coming,
    /// A stretch, before it goes anywhere.
    Stretch,
    /// Curled up somewhere soft or warm.
    Nap,
    /// Sitting to look about.
    Sit,
    /// Beside someone with a rod, with hopes.
    Fish,
    /// After the gull.
    Stalk,
    /// With whoever is gathered at the lantern or eating.
    Company,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cat {
    pub floor: u8,
    /// Where it is, in cells from the grid's corner.
    pub at: Vec2,
    pub path: Vec<Spot>,
    pub mood: Mood,
    /// Steps left of what it is about, once it is there.
    pub left: u32,
    pub right: bool,
    /// Where it is on land or on the plank, as it comes.
    #[serde(default)]
    pub land: Option<Vec2>,
    /// Steps left of the pleasure of a fish.
    #[serde(default)]
    pub treat: u32,
    /// Which day it was last told of, so it is not every hour.
    #[serde(default)]
    pub told: u32,
}

/// What it is called on this river.
pub fn name(seed: u32) -> &'static str {
    NAMES[hash(seed, 0xCA7) as usize % NAMES.len()]
}

impl Cat {
    pub fn cell(&self) -> Spot {
        (
            self.floor,
            self.at.x.floor() as i32,
            self.at.y.floor() as i32,
        )
    }

    /// Whether it is where it was going.
    pub fn there(&self) -> bool {
        self.path.is_empty() && self.land.is_none()
    }

    /// The middle of its body in the world.
    pub fn world(&self, boat: &Boat) -> Vec2 {
        boat.pos + self.at * CELL - vec2(0.0, crate::boat_draw::lift(self.floor))
    }
}

/// Whether a cat can be in this cell: anywhere but on a fire, in the water of
/// a barrel, or among the seedlings.
fn fits(boat: &Boat, s: Spot) -> bool {
    boat.cell(s.0, s.1, s.2).is_some_and(|c| {
        !matches!(
            c.room,
            Room::Stove | Room::Barrel | Room::Planter | Room::Lantern
        )
    })
}

/// The cells round `s` it could sit in, and `s` itself first if it fits.
fn by(boat: &Boat, s: Spot) -> Vec<Spot> {
    let mut out = vec![s];
    for dr in -1..=1 {
        for dc in -1..=1 {
            if (dc, dr) != (0, 0) {
                out.push((s.0, s.1 + dc, s.2 + dr));
            }
        }
    }
    out.retain(|&s| fits(boat, s));
    out
}

/// Each step of the world.
pub fn step(w: &mut World, events: &mut Vec<Event>) {
    if w.cat.is_none() {
        comes(w);
        return;
    }
    if w.cat.as_ref().is_some_and(|c| c.land.is_some()) {
        plank(w, events);
        return;
    }
    let Some(mut c) = w.cat.take() else { return };
    c.treat = c.treat.saturating_sub(1);
    if !w.boat.has(c.floor, c.cell().1, c.cell().2) {
        // The piece under it was cleared: it lands on its feet.
        let deck = w.boat.cells.iter().find(|b| fits(&w.boat, b.spot()));
        if let Some(b) = deck {
            c.floor = b.floor;
            c.at = vec2(b.col as f32 + 0.5, b.row as f32 + 0.5);
        }
        c.path.clear();
        c.left = 0;
    }
    if let Some(&next) = c.path.first() {
        if !w.boat.has(next.0, next.1, next.2) {
            c.path.clear();
        } else {
            let to = vec2(next.1 as f32 + 0.5, next.2 as f32 + 0.5);
            let d = to - c.at;
            if d.x.abs() > 0.05 {
                c.right = d.x > 0.0;
            }
            let pace = if c.mood == Mood::Stalk { CREEP } else { PAD } * DT;
            if d.length() <= pace {
                c.at = to;
                c.floor = next.0;
                c.path.remove(0);
            } else {
                c.at += d * (pace / d.length());
            }
        }
    } else if c.left > 0 && still(w, &c) {
        c.left -= 1;
    } else {
        choose(w, &mut c);
    }
    // A gull lands: it forgets what it was about.
    if c.mood != Mood::Stalk
        && c.treat == 0
        && w.tick.is_multiple_of(60)
        && let Some(s) = quarry(w)
        && !matches!(c.mood, Mood::Company)
        && w.rng.u32().is_multiple_of(4)
    {
        go(w, &mut c, Mood::Stalk, vec![s], 40);
    }
    w.cat = Some(c);
}

/// Whether what it is doing is still to be done.
fn still(w: &World, c: &Cat) -> bool {
    let near = |job: fn(&Job) -> bool| {
        w.aboard().any(|m| {
            m.floor == c.floor && m.path.is_empty() && job(&m.job) && m.at.distance(c.at) < 1.6
        })
    };
    match c.mood {
        Mood::Fish => near(|j| *j == Job::Fish) || c.treat > 0,
        Mood::Company => near(|j| matches!(j, Job::Gather | Job::Dine)),
        _ => true,
    }
}

/// Where the gull sits, if one does.
fn quarry(w: &World) -> Option<Spot> {
    w.gull
        .as_ref()
        .filter(|g| g.flight == crate::gull::Flight::Sitting)
        .map(|g| (g.floor, g.col, g.row))
}

/// Sets off for the nearest of `spots`, to be `mood` there for `left` steps.
/// Returns whether there is a way.
fn go(w: &World, c: &mut Cat, mood: Mood, spots: Vec<Spot>, left: u32) -> bool {
    let Some(path) = crew::clamber(&w.boat, c.cell(), |s| spots.contains(&s), fits) else {
        return false;
    };
    c.mood = mood;
    c.left = left;
    c.path = path;
    true
}

/// Picks what to do next, by the hour and who is about.
fn choose(w: &mut World, c: &mut Cat) {
    // It never goes from a nap to anything without a stretch.
    if c.mood == Mood::Nap {
        c.mood = Mood::Stretch;
        c.left = 70;
        return;
    }
    let roll = w.rng.u32() % 100;
    let long = 900 + w.rng.range_i32(0, 1500) as u32;
    let which = w.rng.u32() as usize;
    let w = &*w;
    let at = |job: fn(&Job) -> bool| -> Vec<Spot> {
        w.aboard()
            .filter(|m| m.path.is_empty() && m.land.is_none() && job(&m.job))
            .map(|m| m.cell())
            .collect()
    };
    let beside = |of: Vec<Spot>| -> Vec<Spot> {
        of.iter()
            .flat_map(|&s| by(&w.boat, s).into_iter().filter(move |&t| t != s))
            .collect()
    };
    let pieces = |f: fn(Room) -> bool| -> Vec<Spot> {
        w.boat
            .cells
            .iter()
            .filter(|b| f(b.room))
            .map(|b| b.spot())
            .collect()
    };
    if w.night() {
        // On somebody's feet, for the warmth of it.
        let beds = at(|j| *j == Job::Sleep);
        if roll < 75 && !beds.is_empty() {
            let one = beds[which % beds.len()];
            if go(w, c, Mood::Nap, vec![one], 2 * long) {
                return;
            }
        }
        if roll < 90
            && let Some(p) = &w.pet
        {
            // Or against the dog, if nobody is looking.
            let dog = (0, p.at.x.floor() as i32, p.at.y.floor() as i32);
            if p.asleep(true) && go(w, c, Mood::Nap, by(&w.boat, dog), long) {
                return;
            }
        }
    }
    let met = at(|j| matches!(j, Job::Gather | Job::Dine));
    if !met.is_empty() && roll < 80 && go(w, c, Mood::Company, beside(met), long) {
        return;
    }
    let rods = at(|j| *j == Job::Fish);
    if !w.night() && !rods.is_empty() && roll < 45 && go(w, c, Mood::Fish, beside(rods), long) {
        return;
    }
    if roll < 75 {
        let cold = w.season() == crate::weather::Season::Winter || w.weather().wet();
        let soft = if cold {
            // By the stove, or on a bed under a roof if there is one.
            beside(pieces(|r| r == Room::Stove))
        } else {
            pieces(|r| {
                matches!(
                    r,
                    Room::Bed | Room::Bunk | Room::Crate | Room::Table | Room::Woodpile
                )
            })
        };
        if !soft.is_empty() {
            let one = soft[which % soft.len()];
            if go(w, c, Mood::Nap, vec![one], 2 * long) {
                return;
            }
        }
    }
    // Anywhere with a view.
    let any: Vec<Spot> = (w.boat.cells.iter())
        .map(|b| b.spot())
        .filter(|&s| fits(&w.boat, s))
        .collect();
    if any.is_empty() || !go(w, c, Mood::Sit, vec![any[which % any.len()]], long / 3) {
        c.mood = Mood::Sit;
        c.left = 300;
    }
}

/// At a quay by day, with no cat aboard yet, one that has been watching the
/// boat walks over.
fn comes(w: &mut World) {
    let Some(m) = w.moor else { return };
    let Some(t) = m.town.and_then(|n| towns::of(w.river.seed, n)) else {
        return;
    };
    let (_, hour) = w.clock();
    if t.n < TOWN || m.leaving || m.age != LOOKS || !(6.0..20.0).contains(&hour) {
        return;
    }
    let from = towns::on_ground(&w.river, &t, -26.0, 14.0);
    w.cat = Some(Cat {
        floor: 0,
        at: vec2(m.gangway.0 as f32 + 0.5, m.gangway.1 as f32 + 0.5),
        path: Vec::new(),
        mood: Mood::Coming,
        left: 0,
        right: m.landing.x > from.x,
        land: Some(from),
        treat: 0,
        told: 0,
    });
}

/// Along the quay, to the plank, and up it.
fn plank(w: &mut World, events: &mut Vec<Event>) {
    let moor = w.moor;
    let deck = moor.map(|m| (m.deck_end(&w.boat), m.landing));
    let Some(c) = &mut w.cat else { return };
    let Some(mut at) = c.land else { return };
    let mut on = false;
    match deck {
        // The plank went in before it got there: it jumps.
        None => on = true,
        Some((deck, landing)) => {
            let up = c.left == 1;
            let to = if up { deck } else { landing };
            c.right = if (to.x - at.x).abs() > 0.5 {
                to.x > at.x
            } else {
                c.right
            };
            if crate::moor::walk(&mut at, to, PAD * CELL * DT) {
                on = up;
                c.left = 1;
            }
            c.land = Some(at);
        }
    }
    if on {
        c.land = None;
        c.left = 200;
        c.mood = Mood::Sit;
        let at = c.world(&w.boat);
        events.push(Event::Cat { x: at.x, y: at.y });
        let name = name(w.river.seed);
        w.say(format!(
            "A cat has walked up the plank and sat down as if it had paid. The crew call it {name}."
        ));
    }
}

/// `who` has landed a fish: with the cat at their elbow, it gets the smallest.
pub fn caught(w: &mut World, who: u32) {
    let Some(m) = w.member(who) else { return };
    let (floor, at, person) = (m.floor, m.at, m.name());
    let day = w.clock().0;
    let name = name(w.river.seed);
    // A fish slapped down on the boards brings it from across the deck.
    if let Some(mut c) = w.cat.take() {
        if c.mood == Mood::Sit && c.land.is_none() && c.floor == floor {
            let rod = (floor, at.x as i32, at.y as i32);
            let near = by(&w.boat, rod);
            go(
                w,
                &mut c,
                Mood::Fish,
                near.into_iter().filter(|&t| t != rod).collect(),
                1800,
            );
        }
        w.cat = Some(c);
    }
    let Some(c) = &mut w.cat else { return };
    if c.mood != Mood::Fish || !c.there() || c.floor != floor || c.at.distance(at) > 1.6 {
        return;
    }
    c.treat = 150;
    if c.told < day {
        c.told = day + 1;
        w.say(match hash3(w.river.seed, w.tick as u32, 0xCA8) % 4 {
            0 => format!("{name} gets the head, and leaves with the tail as well."),
            1 => format!("{person} looks away for a moment, and there is one fish less."),
            2 => format!("{name} sits by {person} until the smallest one is handed over."),
            _ => format!("{person} throws {name} the smallest one."),
        });
    }
}

/// Whether the cat keeps someone at `s` company.
pub fn beside(w: &World, s: Spot) -> bool {
    w.cat.as_ref().is_some_and(|c| {
        let (f, x, y) = c.cell();
        c.there() && f == s.0 && (x - s.1).abs() <= 1 && (y - s.2).abs() <= 1
    })
}

/// The frames of its sprite.
pub const SITS: u32 = 0;
const WALKS: u32 = 1;
const CURLS: u32 = 3;
const CREEPS: u32 = 4;
const STRETCHES: u32 = 5;

/// The cat on floor `f`, over whoever's feet it lies on, or ashore as it comes.
pub fn draw(w: &World, d: &mut DrawList, f: u8, off: Vec2) {
    use crate::colors::{INK, ROOF2, WHITE};
    let Some(c) = &w.cat else { return };
    if c.floor != f {
        return;
    }
    let p = match c.land {
        Some(at) => at,
        None => w.boat.pos + c.at * CELL - vec2(0.0, crate::boat_draw::lift(f)) + off,
    };
    let mut p = crate::draw::fl(p);
    let there = c.there();
    let stride = (w.tick / 7 % 2) as u32;
    let frame = match c.mood {
        Mood::Stalk => CREEPS,
        _ if !there => WALKS + stride,
        Mood::Stretch => STRETCHES,
        Mood::Nap => CURLS,
        _ => SITS,
    };
    if there {
        let on = w.boat.cell(f, c.cell().1, c.cell().2).map(|b| b.room);
        match on {
            // On top of the thing, or at the foot of the bed.
            Some(Room::Crate | Room::Table | Room::Woodpile) => p.y -= 3.0,
            Some(Room::Bed | Room::Bunk) => p += vec2(3.0, 1.0),
            _ => p.y += 1.0,
        }
    }
    if frame != CURLS {
        d.rect(Rect::new(p.x - 5.0, p.y + 4.0, 11.0, 2.0), INK)
            .blend(Blend::Darker)
            .tag("cat_shadow", 0);
    }
    d.sprite("cat", p)
        .frame(frame)
        .flip_x(!c.right)
        .tag("cat", 0);
    if frame == CURLS && w.tick % 180 < 50 {
        d.text(p + vec2(3.0, -13.0), "z", WHITE).tag("zzz", 98);
    }
    if c.treat > 0 {
        let up = (150 - c.treat) as f32 / 150.0 * 6.0;
        crate::growth_draw::heart(
            d,
            crate::draw::fl(p + vec2(-2.0, -14.0 - up)),
            ROOF2,
            "cat_heart",
            0,
        );
    }
}
