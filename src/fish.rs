//! Fishing with the rod: hold `{a}` to swing the cast meter and let go to cast,
//! press it when the float goes under to strike, then hold to reel and let go
//! to ease off while the fish runs. What bites depends on the water, and the
//! fish book keeps every kind caught.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::colors::*;
use crate::river::{Region, hash3, unit};
use crate::stores::Good;
use crate::weather::Season;
use crate::{Event, World};

/// Steps the cast meter takes to fill once; it then falls back, and so on.
pub const WIND_STEPS: u32 = 54;
/// Steps the float flies.
pub const FLY_STEPS: u32 = 28;
/// Steps a nibble pulls the float down.
pub const NIBBLE_STEPS: u32 = 18;
/// Steps the float stays under on a bite: the time to strike.
pub const BITE_STEPS: u32 = 40;
/// How close the float comes before the fish is landed, px.
pub const LAND_AT: f32 = 4.0;
/// How far out a fish can take the line before it is gone, px.
pub const MAX_LINE: f32 = 170.0;
/// Steps of a slack line before the fish shakes the hook.
pub const SLACK_STEPS: u32 = 150;
/// Below this tension the line counts as slack.
pub const SLACK: f32 = 0.12;
/// Steps the card of a landed fish stays up.
pub const CARD_STEPS: u32 = 240;
/// Reeling: px a step.
pub const REEL: f32 = 0.85;

/// A kind of fish, or a thing that is not a fish.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Minnow,
    Perch,
    Trout,
    Grayling,
    Pike,
    Bream,
    Carp,
    Catfish,
    Eel,
    Salmon,
    Sturgeon,
    GoldenCarp,
    Boot,
    Kettle,
}

impl Kind {
    pub const ALL: [Kind; 14] = [
        Kind::Minnow,
        Kind::Perch,
        Kind::Trout,
        Kind::Grayling,
        Kind::Pike,
        Kind::Bream,
        Kind::Carp,
        Kind::Catfish,
        Kind::Eel,
        Kind::Salmon,
        Kind::Sturgeon,
        Kind::GoldenCarp,
        Kind::Boot,
        Kind::Kettle,
    ];

    /// The fish of the book: every kind but the junk.
    pub const FISH: [Kind; 12] = [
        Kind::Minnow,
        Kind::Perch,
        Kind::Trout,
        Kind::Grayling,
        Kind::Pike,
        Kind::Bream,
        Kind::Carp,
        Kind::Catfish,
        Kind::Eel,
        Kind::Salmon,
        Kind::Sturgeon,
        Kind::GoldenCarp,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Kind::Minnow => "minnow",
            Kind::Perch => "perch",
            Kind::Trout => "trout",
            Kind::Grayling => "grayling",
            Kind::Pike => "pike",
            Kind::Bream => "bream",
            Kind::Carp => "carp",
            Kind::Catfish => "catfish",
            Kind::Eel => "eel",
            Kind::Salmon => "salmon",
            Kind::Sturgeon => "sturgeon",
            Kind::GoldenCarp => "golden carp",
            Kind::Boot => "old boot",
            Kind::Kettle => "tin kettle",
        }
    }

    pub fn is_fish(self) -> bool {
        !matches!(self, Kind::Boot | Kind::Kettle)
    }

    /// The lightest and heaviest it comes, pounds.
    pub fn weights(self) -> (f32, f32) {
        match self {
            Kind::Minnow => (0.1, 0.3),
            Kind::Perch => (0.3, 1.8),
            Kind::Trout => (0.5, 4.5),
            Kind::Grayling => (0.4, 2.5),
            Kind::Pike => (2.0, 16.0),
            Kind::Bream => (0.8, 5.0),
            Kind::Carp => (2.0, 22.0),
            Kind::Catfish => (3.0, 30.0),
            Kind::Eel => (0.8, 6.0),
            Kind::Salmon => (4.0, 20.0),
            Kind::Sturgeon => (20.0, 80.0),
            Kind::GoldenCarp => (2.0, 8.0),
            Kind::Boot | Kind::Kettle => (1.0, 2.0),
        }
    }

    /// How hard it fights, 0 to 1.
    pub fn strength(self) -> f32 {
        match self {
            Kind::Minnow => 0.1,
            Kind::Perch => 0.3,
            Kind::Trout => 0.55,
            Kind::Grayling => 0.45,
            Kind::Pike => 0.8,
            Kind::Bream => 0.4,
            Kind::Carp => 0.7,
            Kind::Catfish => 0.85,
            Kind::Eel => 0.6,
            Kind::Salmon => 0.9,
            Kind::Sturgeon => 1.0,
            Kind::GoldenCarp => 0.65,
            Kind::Boot | Kind::Kettle => 0.15,
        }
    }

    /// How often it bites here and now, by weight; 0 when it never does.
    pub fn weight_in(self, c: &Water) -> u32 {
        use Region::*;
        let r = c.region;
        let w = match self {
            Kind::Minnow => 6,
            Kind::Perch => match r {
                Farmland | Town | Marsh | Pines => 10,
                _ => 5,
            },
            Kind::Trout => match r {
                Highland => 10,
                Pines => 6,
                _ => 0,
            },
            Kind::Grayling => match r {
                Highland => 5,
                _ => 0,
            },
            Kind::Pike => match r {
                Pines | Marsh => 5,
                Farmland => 2,
                _ => 0,
            },
            Kind::Bream => match r {
                Farmland | Town => 7,
                Delta => 3,
                _ => 0,
            },
            Kind::Carp => match r {
                Farmland | Town | Marsh => 4,
                _ => 0,
            },
            Kind::Catfish => match (r, c.night) {
                (Town | Delta | Marsh, true) => 6,
                (Town | Delta, false) => 1,
                _ => 0,
            },
            Kind::Eel => match (r, c.night) {
                (Marsh | Delta, true) => 6,
                (Marsh | Delta, false) => 1,
                _ => 0,
            },
            Kind::Salmon => match (r, c.season) {
                (Highland | Pines, Season::Autumn) => 6,
                _ => 0,
            },
            Kind::Sturgeon => match r {
                Delta => 1,
                _ => 0,
            },
            Kind::GoldenCarp => 0,
            Kind::Boot => 2,
            Kind::Kettle => 1,
        };
        // In a fishing hole the big ones come up, and less junk.
        if c.hole {
            match self {
                Kind::Boot | Kind::Kettle | Kind::Minnow => w / 2,
                Kind::Pike | Kind::Carp | Kind::Catfish | Kind::Salmon | Kind::Sturgeon => w * 2,
                _ => w,
            }
        } else {
            w
        }
    }
}

/// What the water is like where the float lies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Water {
    pub region: Region,
    pub season: Season,
    pub night: bool,
    /// A fishing hole: a fork's quiet way, or the heron colony.
    pub hole: bool,
}

impl Water {
    pub fn here(w: &World) -> Water {
        let x = w.boat.center().x;
        Water {
            region: w.river.region(x),
            season: w.season(),
            night: w.night(),
            hole: w.fishing_hole(),
        }
    }
}

/// One in this many catches is a golden carp.
pub const GOLDEN_ONE_IN: u32 = 70;

/// A catch, rolled from a number: the kind and its weight in pounds.
pub fn roll(h: u32, water: &Water, long_cast: bool) -> (Kind, f32) {
    if h.is_multiple_of(GOLDEN_ONE_IN) {
        let (lo, hi) = Kind::GoldenCarp.weights();
        return (Kind::GoldenCarp, lo + (hi - lo) * unit(hash3(h, 2, 0)));
    }
    let total: u32 = Kind::ALL.iter().map(|k| k.weight_in(water)).sum();
    let mut pick = hash3(h, 1, 0) % total.max(1);
    let mut kind = Kind::Minnow;
    for k in Kind::ALL {
        let n = k.weight_in(water);
        if pick < n {
            kind = k;
            break;
        }
        pick -= n;
    }
    let (lo, hi) = kind.weights();
    // Most are small; a long cast or a fishing hole brings up bigger ones.
    let mut u = unit(hash3(h, 3, 0));
    u *= u;
    if long_cast || water.hole {
        u = u.sqrt();
    }
    let lb = lo + (hi - lo) * u;
    (kind, (lb * 10.0).round() / 10.0)
}

/// The food a fish gives, by its weight.
pub fn food_of(kind: Kind, lb: f32) -> u32 {
    if !kind.is_fish() {
        return 0;
    }
    (1.0 + lb * 0.5).round().clamp(1.0, 12.0) as u32
}

/// One kind's page in the fish book.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Page {
    pub caught: u32,
    /// The heaviest, pounds.
    pub best: f32,
}

/// The fish book: what has been caught of each kind, by rod or by crew.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Book {
    /// In the order of `Kind::FISH`.
    pub pages: Vec<Page>,
}

/// What a catch meant for the book.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Entry {
    New,
    Record,
    Plain,
}

impl Book {
    pub fn page(&self, kind: Kind) -> Page {
        Kind::FISH
            .iter()
            .position(|&k| k == kind)
            .and_then(|i| self.pages.get(i).copied())
            .unwrap_or_default()
    }

    /// Writes a catch in; junk is not a page.
    pub fn add(&mut self, kind: Kind, lb: f32) -> Entry {
        let Some(i) = Kind::FISH.iter().position(|&k| k == kind) else {
            return Entry::Plain;
        };
        if self.pages.len() < Kind::FISH.len() {
            self.pages.resize(Kind::FISH.len(), Page::default());
        }
        let p = &mut self.pages[i];
        p.caught += 1;
        let entry = if p.caught == 1 {
            Entry::New
        } else if lb > p.best {
            Entry::Record
        } else {
            Entry::Plain
        };
        p.best = p.best.max(lb);
        entry
    }

    /// How many kinds have been caught.
    pub fn kinds(&self) -> usize {
        self.pages.iter().filter(|p| p.caught > 0).count()
    }

    pub fn total(&self) -> u32 {
        self.pages.iter().map(|p| p.caught).sum()
    }
}

/// The fight with a fish on the line.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fight {
    pub kind: Kind,
    pub lb: f32,
    /// How far out the float is, px.
    pub line: f32,
    /// 0 slack, 1 snaps.
    pub tension: f32,
    /// Steps left of the run under way; 0 while it rests.
    pub run: u32,
    /// Steps left of the rest under way.
    pub rest: u32,
    /// How many more runs it has in it.
    pub runs_left: u32,
    /// Steps the line has been slack.
    pub slack: u32,
    /// Which way it pulls along the river, -1 or 1.
    pub swing: f32,
    /// Where the float is along the river from the middle of the boat, px.
    #[serde(default)]
    pub along: f32,
}

impl Fight {
    /// How hard it pulls on a run, scaled by its size.
    pub fn power(&self) -> f32 {
        let (lo, hi) = self.kind.weights();
        let size = ((self.lb - lo) / (hi - lo).max(0.1)).clamp(0.0, 1.0);
        (self.kind.strength() * (0.7 + 0.5 * size)).clamp(0.05, 1.2)
    }
}

/// Where the rod is at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(tag = "phase", rename_all = "snake_case")]
pub enum Phase {
    #[default]
    Idle,
    /// `{a}` held: the meter swings.
    Winding {
        held: u32,
    },
    /// The float in the air.
    Flying {
        t: u32,
        power: f32,
    },
    /// The float on the water. `wait` steps to the next nibble or bite.
    Waiting {
        wait: u32,
        nibbles: u32,
        /// Steps left of a nibble's dip.
        dip: u32,
        long: bool,
    },
    /// Under: strike now.
    Bite {
        left: u32,
        long: bool,
    },
    Fighting(Fight),
}

/// The player's rod.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Rod {
    pub phase: Phase,
    /// Where the float lies, from the middle of the boat, px; along its line.
    pub off: Vec2,
    /// The last landed catch, for its card, and steps left of the card.
    pub card: Option<(Kind, f32, u32, bool)>,
    /// Casts made, for the lesson and tests.
    pub casts: u32,
    /// Fish landed by rod.
    pub landed: u32,
}

/// The meter's fill for `held` steps of winding: up, then down, and again.
pub fn meter(held: u32) -> f32 {
    let k = held % (WIND_STEPS * 2);
    if k <= WIND_STEPS {
        k as f32 / WIND_STEPS as f32
    } else {
        (WIND_STEPS * 2 - k) as f32 / WIND_STEPS as f32
    }
}

/// How far a cast of this power lands from the hull's edge, px.
pub fn cast_reach(power: f32) -> f32 {
    28.0 + power.clamp(0.0, 1.0) * 120.0
}

impl Rod {
    pub fn is_out(&self) -> bool {
        !matches!(self.phase, Phase::Idle | Phase::Winding { .. })
    }
}

/// The side to cast to: -1 up, 1 down, whichever has more open water.
fn cast_side(w: &World) -> f32 {
    let hull = w.boat.hull_rect();
    let x = hull.center().x + 40.0;
    let (top, bottom) = w.river.channel_edges(x, hull.center().y);
    if hull.y - top >= bottom - hull.bottom() {
        -1.0
    } else {
        1.0
    }
}

/// Where a cast of `reach` px lands, from the middle of the boat: out to the
/// side, short of the bank however hard it was thrown.
fn cast_offset(w: &World, side: f32, reach: f32) -> Vec2 {
    let hull = w.boat.hull_rect();
    let x = hull.center().x + 18.0 + reach * 0.3;
    let (top, bottom) = w.river.channel_edges(x, hull.center().y);
    let room = if side < 0.0 {
        hull.y - top
    } else {
        bottom - hull.bottom()
    } - EDGE;
    let out = reach.min(room.max(4.0));
    vec2(x - hull.center().x, side * (hull.h * 0.5 + out))
}

/// How close to a bank the float may lie, px.
pub const EDGE: f32 = 6.0;

/// Pulls the float off the bank, toward the boat. Returns false when there
/// is no water to keep it on.
fn keep_on_water(w: &mut World) -> bool {
    let c = w.boat.center();
    let hull = w.boat.hull_rect();
    let at = c + w.rod.off;
    let (top, bottom) = w.river.channel_edges(at.x, c.y);
    if w.rod.off.y < 0.0 {
        let lo = top + EDGE - c.y;
        let hi = -(hull.h * 0.5) - 2.0;
        if lo > hi {
            return false;
        }
        w.rod.off.y = w.rod.off.y.max(lo);
    } else {
        let hi = bottom - EDGE - c.y;
        let lo = hull.h * 0.5 + 2.0;
        if hi < lo {
            return false;
        }
        w.rod.off.y = w.rod.off.y.min(hi);
    }
    w.river.in_water(c + w.rod.off)
}

/// Where the line leaves the boat: the middle of the side cast to.
pub fn rod_tip(w: &World) -> Vec2 {
    let hull = w.boat.hull_rect();
    let up = w.rod.off.y < 0.0;
    vec2(
        hull.center().x + 6.0,
        if up {
            hull.y - 1.0
        } else {
            hull.bottom() + 1.0
        },
    )
}

/// Where the float is in the world.
pub fn float_at(w: &World) -> Vec2 {
    w.boat.center() + w.rod.off
}

fn steps_to_next(w: &mut World, hole: bool) -> u32 {
    let base = w.rng.range_f32(100.0, 300.0);
    let mut k = 1.0;
    if hole {
        k *= 0.55;
    }
    if w.season() == Season::Winter {
        k *= 1.6;
    }
    k *= crate::towns::Fitting::wait_share(w.purse.grade(crate::towns::Fitting::Tackle));
    (base * k) as u32
}

fn reel_in(w: &mut World, why: Option<&str>) {
    w.rod.phase = Phase::Idle;
    if let Some(why) = why {
        w.say(why);
    }
}

/// One step of the rod. `held` is `{a}` (or the rod button) held now and
/// `pressed` newly pressed.
pub fn step(w: &mut World, held: bool, pressed: bool, events: &mut Vec<Event>) {
    if let Some((_, _, left, _)) = &mut w.rod.card {
        *left = left.saturating_sub(1);
        if *left == 0 {
            w.rod.card = None;
        }
    }
    // Build mode and watching put the rod away.
    if w.build.open || w.watching() {
        if w.rod.phase != Phase::Idle {
            reel_in(w, None);
        }
        return;
    }
    // As the banks close in, the float drifts in with them; one with no water
    // left between the hull and the bank comes back in.
    if w.rod.is_out() && !matches!(w.rod.phase, Phase::Flying { .. }) && !keep_on_water(w) {
        reel_in(w, Some("The bank closed in on the float. Reeled in."));
        return;
    }
    match w.rod.phase {
        Phase::Idle => {
            if pressed {
                w.rod.phase = Phase::Winding { held: 0 };
            }
        }
        Phase::Winding { held: n } => {
            if held {
                w.rod.phase = Phase::Winding { held: n + 1 };
            } else {
                let power = meter(n);
                let side = cast_side(w);
                let reach = cast_reach(power);
                w.rod.off = cast_offset(w, side, reach);
                w.rod.phase = Phase::Flying { t: 0, power };
                w.rod.casts += 1;
                events.push(Event::Cast);
            }
        }
        Phase::Flying { t, power } => {
            if t + 1 >= FLY_STEPS {
                let hole = w.fishing_hole();
                let wait = steps_to_next(w, hole);
                let nibbles = w.rng.u32() % 3;
                w.rod.phase = Phase::Waiting {
                    wait,
                    nibbles,
                    dip: 0,
                    long: power >= 0.85,
                };
                events.push(Event::Plop {
                    x: float_at(w).x,
                    y: float_at(w).y,
                });
                if !keep_on_water(w) {
                    reel_in(w, Some("No room to cast here. Try again past the narrows."));
                }
            } else {
                w.rod.phase = Phase::Flying { t: t + 1, power };
            }
        }
        Phase::Waiting {
            wait,
            nibbles,
            dip,
            long,
        } => {
            if pressed {
                if dip > 0 {
                    reel_in(
                        w,
                        Some("Too soon! That was only a nibble. The fish is gone."),
                    );
                } else {
                    reel_in(w, None);
                }
                return;
            }
            if wait > 0 {
                w.rod.phase = Phase::Waiting {
                    wait: wait - 1,
                    nibbles,
                    dip: dip.saturating_sub(1),
                    long,
                };
            } else if nibbles > 0 {
                let hole = w.fishing_hole();
                let next = steps_to_next(w, hole) / 3 + 30;
                w.rod.phase = Phase::Waiting {
                    wait: next,
                    nibbles: nibbles - 1,
                    dip: NIBBLE_STEPS,
                    long,
                };
            } else {
                w.rod.phase = Phase::Bite {
                    left: BITE_STEPS,
                    long,
                };
                let at = float_at(w);
                events.push(Event::Bite { x: at.x, y: at.y });
            }
        }
        Phase::Bite { left, long } => {
            if pressed {
                let water = Water::here(w);
                let h = w.rng.u32();
                let (kind, lb) = roll(h, &water, long);
                let hull = w.boat.hull_rect();
                let line = (w.rod.off.y.abs() - hull.h * 0.5 - 2.0).max(LAND_AT + 1.0);
                let along = w.rod.off.x;
                let mut f = Fight {
                    along,
                    kind,
                    lb,
                    line,
                    tension: 0.3,
                    run: 0,
                    rest: 30,
                    runs_left: 1 + (kind.strength() * 4.0) as u32 + (lb / 10.0) as u32,
                    slack: 0,
                    swing: if w.rng.chance(0.5) { -1.0 } else { 1.0 },
                };
                if !kind.is_fish() {
                    f.runs_left = 0;
                }
                w.rod.phase = Phase::Fighting(f);
                w.say(if lb >= 10.0 && kind.is_fish() {
                    "Hooked! Something heavy..."
                } else {
                    "Hooked! Reel it in."
                });
            } else if left == 0 {
                reel_in(w, Some("Too slow. The fish took the bait and left."));
            } else {
                w.rod.phase = Phase::Bite {
                    left: left - 1,
                    long,
                };
            }
        }
        Phase::Fighting(mut f) => {
            let power = f.power();
            if f.run > 0 {
                f.run -= 1;
                if f.run == 0 {
                    f.rest = 50 + w.rng.u32() % 90;
                }
            } else if f.rest > 0 {
                f.rest -= 1;
                if f.rest == 0 && f.runs_left > 0 {
                    f.runs_left -= 1;
                    f.run = (40.0 + w.rng.range_f32(0.0, 70.0) * power) as u32;
                    f.swing = -f.swing;
                    let at = float_at(w);
                    events.push(Event::Run { x: at.x, y: at.y });
                }
            }
            let running = f.run > 0;
            // Where the tension wants to go, and the line.
            let aim = match (held, running) {
                (true, true) => 0.6 + 0.75 * power,
                (true, false) => 0.42 + 0.15 * power,
                (false, true) => 0.2 + 0.25 * power,
                (false, false) => 0.04,
            };
            let rate = if aim > f.tension { 0.03 } else { 0.05 };
            f.tension += (aim - f.tension).clamp(-rate, rate);
            if held {
                // Small fish come in quicker than big ones.
                let reel = REEL * (1.4 - f.kind.strength() * 0.6);
                f.line -= if running { reel * 0.15 } else { reel };
                f.along += (18.0 - f.along) * 0.02;
            }
            if running {
                f.line += 0.9 * power;
                f.along += f.swing * 0.5 * power;
            }
            let reach = 24.0 + f.line;
            f.along = f.along.clamp(18.0 - reach, 18.0 + reach);
            f.slack = if f.tension < SLACK { f.slack + 1 } else { 0 };
            // The float stays on the side it was cast to, out by the line.
            let half = w.boat.hull_rect().h * 0.5;
            let side = if w.rod.off.y < 0.0 { -1.0 } else { 1.0 };
            w.rod.off = vec2(f.along, side * (half + 2.0 + f.line.max(0.0)));
            if f.tension >= 1.0 {
                events.push(Event::Snapped);
                reel_in(w, Some("Snap! The line broke. Ease off while it runs."));
                return;
            }
            if f.slack >= SLACK_STEPS && f.kind.is_fish() {
                reel_in(w, Some("The line went slack and the fish shook the hook."));
                return;
            }
            if f.line >= MAX_LINE {
                reel_in(w, Some("It ran too far and threw the hook."));
                return;
            }
            if f.line <= LAND_AT {
                land(w, f.kind, f.lb, events);
                return;
            }
            w.rod.phase = Phase::Fighting(f);
        }
    }
}

fn land(w: &mut World, kind: Kind, lb: f32, events: &mut Vec<Event>) {
    w.rod.phase = Phase::Idle;
    let caps = crate::stores::caps(&w.boat);
    let entry = w.book.add(kind, lb);
    if kind.is_fish() {
        w.rod.landed += 1;
        let food = food_of(kind, lb);
        let got = w.stores.add(Good::Food, food, &caps);
        w.kitchen.note(crate::cooking::Kind::Fish, got);
        if got > 0 {
            let at = w.boat.center();
            w.flotsam.popups.push(crate::flotsam::Popup {
                pos: at + vec2(0.0, -10.0),
                good: Good::Food,
                amount: got,
                age: 0,
            });
        }
    } else if kind == Kind::Kettle {
        w.stores.add(Good::Scrap, 2, &caps);
    }
    let new = entry == Entry::New;
    w.rod.card = Some((kind, lb, CARD_STEPS, entry != Entry::Plain));
    let line = match (kind.is_fish(), entry) {
        (false, _) => format!("Reeled in an {}. Not for supper.", kind.name()),
        (true, Entry::New) => format!(
            "Landed a {:.1} lb {}! A new page in the fish book.",
            lb,
            kind.name()
        ),
        (true, Entry::Record) => format!("Landed a {:.1} lb {}, the biggest yet!", lb, kind.name()),
        (true, Entry::Plain) => format!("Landed a {:.1} lb {}.", lb, kind.name()),
    };
    w.say(line);
    crate::angling::weigh(w, kind, lb, "");
    events.push(Event::Caught {
        kind,
        lb,
        new,
        by_rod: true,
    });
}

/// A catch by a crew member at a fishing spot: the kind from the tick and who,
/// so the river's chance is not drawn on. Returns the catch, with a line for
/// the log when it is worth one.
pub fn crew_catch(w: &mut World, who: u32, name: &str) -> (Kind, f32, Option<String>) {
    let water = Water::here(w);
    let h = hash3(w.river.seed ^ 0xF15, w.tick as u32, who);
    let (mut kind, lb) = roll(h, &water, false);
    if !kind.is_fish() {
        kind = Kind::Perch;
    }
    let line = match w.book.add(kind, lb) {
        Entry::New => Some(format!(
            "{name} caught a {:.1} lb {}, a new one for the book.",
            lb,
            kind.name()
        )),
        Entry::Record => Some(format!(
            "{name} caught a {:.1} lb {}, the biggest yet!",
            lb,
            kind.name()
        )),
        Entry::Plain => None,
    };
    (kind, lb, line)
}

/// The float, the line and a splash, in the world.
pub fn draw(w: &World, d: &mut DrawList) {
    let tip = rod_tip(w);
    let mut at = float_at(w);
    let tag = "rod";
    match w.rod.phase {
        Phase::Idle | Phase::Winding { .. } => {
            if let Phase::Winding { .. } = w.rod.phase {
                // The rod held up, ready.
                d.line(tip, tip + vec2(8.0, -10.0), WOOD0).tag(tag, 0);
            }
            return;
        }
        Phase::Flying { t, .. } => {
            let k = t as f32 / FLY_STEPS as f32;
            at = tip + (at - tip) * k - vec2(0.0, 28.0 * (k * (1.0 - k)) * 4.0);
        }
        _ => {}
    }
    let at = vec2(at.x.floor(), at.y.floor());
    // The line, sagging a little when slack.
    let slack = match w.rod.phase {
        Phase::Fighting(f) => (1.0 - f.tension).max(0.0) * 6.0,
        _ => 5.0,
    };
    let mid = (tip + at) * 0.5 + vec2(0.0, slack);
    d.stroke(&[tip, mid, at], 1.0, Color::rgba(235, 235, 220, 170))
        .tag(tag, 1);
    let bob = (w.tick / 20).is_multiple_of(2);
    let under = match w.rod.phase {
        Phase::Waiting { dip, .. } => dip > 0,
        Phase::Bite { .. } => true,
        _ => false,
    };
    match w.rod.phase {
        Phase::Fighting(f) => {
            // Thrashing water where the fish is.
            let r = if f.run > 0 { 5.0 } else { 3.0 };
            d.circle(at, r, FOAM).tag(tag, 2);
            d.circle(at, r - 1.5, WATER4).tag(tag, 2);
            if f.run > 0 && (w.tick / 6).is_multiple_of(2) {
                d.rect(Rect::new(at.x - 6.0, at.y - 4.0, 2.0, 2.0), FOAM)
                    .tag(tag, 3);
                d.rect(Rect::new(at.x + 5.0, at.y - 3.0, 2.0, 2.0), FOAM)
                    .tag(tag, 3);
            }
        }
        _ if under => {
            // Pulled under: rings and the tip of the float.
            d.circle(at, 4.0, WATER4).tag(tag, 2);
            d.circle(at, 3.0, WATER2).tag(tag, 2);
            d.rect(Rect::new(at.x - 0.5, at.y - 1.0, 2.0, 1.0), ROOF3)
                .tag(tag, 2);
            if let Phase::Bite { .. } = w.rod.phase {
                d.text(at + vec2(-3.0, -16.0), "!", FIRE2).tag(tag, 4);
            }
        }
        _ => {
            let y = if bob { 0.0 } else { 1.0 };
            d.rect(Rect::new(at.x - 1.0, at.y - 2.0 + y, 3.0, 2.0), ROOF3)
                .tag(tag, 2);
            d.rect(Rect::new(at.x - 1.0, at.y + y, 3.0, 2.0), WHITE)
                .tag(tag, 2);
        }
    }
}

/// The cast meter, the tension bar and the card of the last catch, on the screen.
pub fn hud(w: &World, d: &mut DrawList) {
    d.camera(Vec2::ZERO);
    let panel = Rect::new(
        crate::VIEW_W * 0.5 - 100.0,
        crate::VIEW_H - 62.0,
        200.0,
        24.0,
    );
    match w.rod.phase {
        Phase::Winding { held } => {
            let k = meter(held);
            d.rect(panel, crate::draw::PANEL).tag("rod_hud", 0);
            d.text(vec2(panel.x + 4.0, panel.y + 3.0), "CAST: LET GO", WHITE)
                .tag("rod_hud", 0);
            let bar = Rect::new(panel.x + 4.0, panel.y + 14.0, panel.w - 8.0, 6.0);
            d.rect(bar, INK).tag("rod_hud", 1);
            d.rect(Rect::new(bar.x, bar.y, bar.w * k, bar.h), FIELD3)
                .tag("rod_meter", 0);
            // The long-cast mark at the end.
            let long = Rect::new(bar.x + bar.w * 0.85, bar.y, bar.w * 0.15, bar.h);
            d.rect_outline(long, FIRE2).tag("rod_hud", 2);
        }
        Phase::Waiting { dip, .. } => {
            let words = if dip > 0 {
                "A NIBBLE... WAIT"
            } else {
                "WAIT FOR A BITE"
            };
            d.rect(
                Rect::new(panel.x, panel.y + 12.0, panel.w, 12.0),
                crate::draw::PANEL,
            )
            .tag("rod_hud", 0);
            d.text(vec2(panel.x + 4.0, panel.y + 14.0), words, STONE3)
                .tag("rod_hud", 0);
        }
        Phase::Bite { .. } => {
            d.rect(
                Rect::new(panel.x, panel.y + 12.0, panel.w, 12.0),
                crate::draw::PANEL,
            )
            .tag("rod_hud", 0);
            d.text(
                vec2(panel.x + 4.0, panel.y + 14.0),
                "BITE! PRESS {a}",
                FIRE2,
            )
            .tag("rod_hud", 0);
        }
        Phase::Fighting(f) => {
            d.rect(panel, crate::draw::PANEL).tag("rod_hud", 0);
            let words = if f.run > 0 {
                ("IT RUNS! EASE OFF", FIRE2)
            } else {
                ("HOLD {a} TO REEL", WHITE)
            };
            d.text(vec2(panel.x + 4.0, panel.y + 3.0), words.0, words.1)
                .tag("rod_hud", 0);
            let bar = Rect::new(panel.x + 4.0, panel.y + 14.0, panel.w - 8.0, 6.0);
            d.rect(bar, INK).tag("rod_hud", 1);
            // Zones: slack, good, danger.
            d.rect(Rect::new(bar.x, bar.y, bar.w * SLACK, bar.h), WATER1)
                .tag("rod_hud", 1);
            d.rect(
                Rect::new(bar.x + bar.w * 0.8, bar.y, bar.w * 0.2, bar.h),
                ROOF1,
            )
            .tag("rod_hud", 1);
            let k = f.tension.clamp(0.0, 1.0);
            let color = if k >= 0.8 {
                FIRE2
            } else if k < SLACK {
                WATER4
            } else {
                LEAF4
            };
            d.rect(
                Rect::new(bar.x + bar.w * k - 1.0, bar.y - 1.0, 3.0, bar.h + 2.0),
                color,
            )
            .tag("rod_tension", 0);
            // How far out, as a small line on the right.
            let out = format!("{:>3}", (f.line / 8.0).round() as u32);
            d.text(
                vec2(panel.right() - 4.0 - 8.0 * 5.0, panel.y + 3.0),
                out + "FT",
                STONE3,
            )
            .tag("rod_hud", 3);
        }
        _ => {}
    }
    if let Some((kind, lb, left, special)) = w.rod.card {
        let r = Rect::new(crate::VIEW_W * 0.5 - 90.0, 60.0, 180.0, 40.0);
        let fade = (left as f32 / 30.0).min(1.0);
        d.rect(r, crate::draw::PANEL).tag("fish_card", 0);
        d.rect_outline(r, if special { FIRE2 } else { WOOD3 })
            .tag("fish_card", 0);
        let name = kind.name().to_uppercase();
        d.text(
            vec2(r.x + 40.0, r.y + 6.0),
            name,
            WHITE.with_alpha((255.0 * fade) as u8),
        )
        .tag("fish_card", 1);
        if kind.is_fish() {
            d.text(vec2(r.x + 40.0, r.y + 18.0), format!("{lb:.1} LB"), FIELD3)
                .tag("fish_card", 2);
        }
        if special {
            let tag = if w.book.page(kind).caught == 1 {
                "NEW!"
            } else {
                "BIGGEST!"
            };
            d.text(vec2(r.x + 40.0, r.y + 28.0), tag, FIRE2)
                .tag("fish_card", 3);
        }
        fish_icon(d, vec2(r.x + 20.0, r.y + 20.0), kind, (w.tick / 8) as u32);
    }
}

/// A small fish, or the junk, for cards and the book.
pub fn fish_icon(d: &mut DrawList, at: Vec2, kind: Kind, wiggle: u32) {
    let tag = "fish_icon";
    match kind {
        Kind::Boot => {
            d.rect(Rect::new(at.x - 4.0, at.y - 6.0, 5.0, 9.0), WOOD1)
                .tag(tag, 0);
            d.rect(Rect::new(at.x - 4.0, at.y + 1.0, 10.0, 4.0), WOOD1)
                .tag(tag, 0);
            d.rect(Rect::new(at.x - 4.0, at.y + 4.0, 10.0, 1.0), INK)
                .tag(tag, 0);
            return;
        }
        Kind::Kettle => {
            d.circle(at, 5.0, STONE2).tag(tag, 0);
            d.rect(Rect::new(at.x + 4.0, at.y - 2.0, 5.0, 2.0), STONE2)
                .tag(tag, 0);
            d.rect(Rect::new(at.x - 3.0, at.y - 7.0, 6.0, 2.0), STONE1)
                .tag(tag, 0);
            return;
        }
        _ => {}
    }
    let (body, belly, len) = match kind {
        Kind::Minnow => (STONE2, STONE3, 6.0),
        Kind::Perch => (LEAF2, FIELD3, 9.0),
        Kind::Trout => (WOOD2, ROOF3, 10.0),
        Kind::Grayling => (STONE1, STONE3, 9.0),
        Kind::Pike => (LEAF1, FIELD2, 13.0),
        Kind::Bream => (SAND1, SAND3, 9.0),
        Kind::Carp => (WOOD3, SAND2, 11.0),
        Kind::Catfish => (STONE0, STONE2, 12.0),
        Kind::Eel => (MARSH0, MARSH2, 13.0),
        Kind::Salmon => (ROOF1, ROOF3, 12.0),
        Kind::Sturgeon => (STONE1, SNOW1, 15.0),
        Kind::GoldenCarp => (FIRE1, FIRE2, 11.0),
        Kind::Boot | Kind::Kettle => (INK, INK, 0.0),
    };
    let tall = if kind == Kind::Eel { 2.0 } else { len * 0.35 };
    let flick = if wiggle.is_multiple_of(2) { 1.0 } else { -1.0 };
    d.rect(
        Rect::new(at.x - len * 0.5, at.y - tall * 0.5, len, tall),
        body,
    )
    .tag(tag, 0);
    d.rect(
        Rect::new(at.x - len * 0.4, at.y, len * 0.8, (tall * 0.4).max(1.0)),
        belly,
    )
    .tag(tag, 0);
    // The tail.
    d.polygon(
        &[
            vec2(at.x + len * 0.5 - 1.0, at.y),
            vec2(at.x + len * 0.5 + 4.0, at.y - 3.0 + flick),
            vec2(at.x + len * 0.5 + 4.0, at.y + 3.0 + flick),
        ],
        body,
    )
    .tag(tag, 0);
    d.rect(Rect::new(at.x - len * 0.5 + 2.0, at.y - 1.0, 1.0, 1.0), INK)
        .tag(tag, 1);
}
