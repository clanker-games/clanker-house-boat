//! Stopping at the bank. The boat ties up beside berry bushes, a stand of trees
//! or a reed bed; some of the crew cross a plank to the bank, pick, chop or cut
//! a load each and carry it back aboard, going again while there is more; and
//! once everyone is back the boat casts off and drifts on. The river still only
//! carries it downstream: tied up, it holds where it is.
//!
//! The player ties up with {b} (or the button) when a patch is beside the hull,
//! and {b} again calls everyone back. Left alone, the helm steers along the bank
//! for what the stores are short of and ties up by itself, by day.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::boat::{Boat, CELL, Room};
use crate::crew::{Job, Member, Trip};
use crate::flotsam::Popup;
use crate::river::River;
use crate::shore::{Growth, Patch, TREES};
use crate::stores::{self, Good, Stores};
use crate::towns::{self, Town};
use crate::{Event, World, cooking, fares, growth};

/// How close the hull's side comes to the water's edge to tie up, px.
pub const REACH: f32 = 22.0;

/// Goods each of the crew carries back aboard a trip.
pub const LOAD: u32 = 4;

/// The most of the crew ashore while a piece waits to be built.
pub const WHILE_BUILDING: usize = 1;

/// The most of the crew ashore at once, when no piece waits to be built.
pub const MOST_ASHORE: usize = 3;

/// A stop at a town begun so few steps before dark goes on in the morning.
pub const LATE: u32 = 1200;

/// Steps tied up before they call it a day and come back, whatever is left.
pub const LONGEST: u32 = 60 * 90;

/// Steps in a row tied up with nobody free to go ashore before the boat casts
/// off, on a stop the helm made by itself. A stop asked for waits for a free
/// hand, up to `LONGEST`.
pub const NO_HANDS: u32 = 60 * 12;

/// Steps a trade takes once someone has walked into town.
pub const TRADE: u32 = 100;

/// How close the hull's side comes to a town's quay to tie up, px: out past
/// the jetties.
pub const QUAY_REACH: f32 = crate::towns::JETTY + REACH;

/// Steps after casting off before the helm ties up again by itself.
pub const AUTO_WAIT: u32 = 60 * 15;

/// The helm ties up by itself for a good below this share of its room; for
/// food, a quick stop at a bush, a little sooner.
pub const WANT: f32 = 0.7;
pub const WANT_FOOD: f32 = 0.9;

/// Px a step the crew walk on land: as on the deck.
fn land_speed(walk: f32) -> f32 {
    walk * CELL / 60.0
}

/// A stop at the bank, while the boat is tied up.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mooring {
    /// The patch's slot along the river, its growth, its bank and where it stands.
    pub slot: i32,
    pub growth: Growth,
    pub top: bool,
    pub pos: Vec2,
    /// Goods still on it, and all it had.
    pub left: u32,
    pub total: u32,
    /// The cell on the deck, floor 0, where the plank goes over.
    pub gangway: (i32, i32),
    /// Where the plank meets the bank.
    pub landing: Vec2,
    /// Steps tied up.
    pub age: u32,
    /// Everyone is called back: the boat casts off once all are aboard.
    pub leaving: bool,
    /// Whether the helm tied up by itself.
    pub auto: bool,
    /// Goods brought aboard this stop.
    pub got: u32,
    /// Steps in a row with nobody ashore or on the way.
    #[serde(default)]
    pub idle: u32,
    /// Tied up at a town's quay, its landmark number: the crew walk into town
    /// to sell and buy instead of working a patch.
    #[serde(default)]
    pub town: Option<u32>,
}

impl Mooring {
    /// Where the plank leaves the deck: the hull's edge by the gangway cell.
    pub fn deck_end(&self, boat: &Boat) -> Vec2 {
        let r = boat.cell_rect(self.gangway.0, self.gangway.1);
        if self.top {
            vec2(r.center().x, r.y)
        } else {
            vec2(r.center().x, r.bottom())
        }
    }

    /// One step further from the water, on land: -1 up the top bank, 1 down the bottom one.
    pub fn inland(&self) -> f32 {
        if self.top { -1.0 } else { 1.0 }
    }

    /// The trees of a stand, the first chopped first.
    pub fn tree(&self, k: u32) -> Vec2 {
        tree_at(self.pos, self.top, k)
    }

    /// Where one of the crew stands to work: beside the tree being chopped, round
    /// the bush, along the reeds.
    pub fn work_spot(&self, id: u32) -> Vec2 {
        let side = if id.is_multiple_of(2) { -1.0 } else { 1.0 };
        match self.growth {
            Growth::Timber => {
                let done = self.total - self.left;
                let k = (done * TREES / self.total.max(1)).min(TREES - 1);
                self.tree(k) + vec2(side * 10.0, self.inland() * -2.0)
            }
            Growth::Berries => self.pos + vec2(side * 8.0, self.inland() * (2.0 + (id % 3) as f32)),
            Growth::Reeds => self.pos + vec2(-6.0 + (id % 4) as f32 * 4.0, self.inland() * 4.0),
        }
    }
}

/// Tree `k` of a stand at `pos`, a little back from the water's edge.
pub fn tree_at(pos: Vec2, top: bool, k: u32) -> Vec2 {
    let inland = if top { -1.0 } else { 1.0 };
    let dx = [-13.0, 2.0, 17.0][(k % TREES) as usize];
    let back = [9.0, 14.0, 8.0][(k % TREES) as usize];
    vec2(pos.x + dx, pos.y + inland * back)
}

/// Whether the crew want more of `g`: room in the stores for a load, and what
/// is not set aside for pieces marked out below `WANT` of the room
/// (`WANT_FOOD` of food). So a line of pieces waiting for wood sends the helm
/// to the trees.
pub fn wants(stores: &Stores, free: &Stores, caps: &Stores, g: Good) -> bool {
    let cap = caps.get(g);
    let want = if g == Good::Food { WANT_FOOD } else { WANT };
    stores.get(g) + LOAD <= cap && (free.get(g) as f32) < cap as f32 * want
}

/// Whether the helm would stop for a patch of `growth`: the stores want it, or
/// it is berries and the cook has none, of a morning with nothing to build.
pub fn wants_patch(w: &World, caps: &Stores, growth: Growth) -> bool {
    wants(&w.stores, &w.free_stores(), caps, growth.good())
        || (growth == Growth::Berries
            && (6.0..13.0).contains(&w.clock().1)
            && w.plans.is_empty()
            && w.boat.count(Room::Stove) > 0
            && w.kitchen.wants_fruit())
}

/// The patch the boat could tie up at now, if any.
pub fn spot(w: &World) -> Option<Patch> {
    if w.moor.is_some() || w.anchor.down || w.crew.is_empty() || w.build.open {
        return None;
    }
    let hull = w.boat.hull_rect();
    if !crate::landmarks::between(hull.x - 150.0, hull.right() + 250.0).is_empty()
        || w.steamer.is_some()
    {
        return None;
    }
    w.shore
        .in_reach(&w.boat, &w.river, w.season(), REACH)
        .filter(|p| gangway(&w.boat, p.top, p.pos.x).is_some())
}

/// The town whose quay the boat could tie up at now, if any: alongside it,
/// close in, with the crew aboard and build mode shut.
pub fn town_spot(w: &World) -> Option<Town> {
    if w.moor.is_some() || w.anchor.down || w.crew.is_empty() || w.build.open {
        return None;
    }
    let t = towns::here(w)?;
    let hull = w.boat.hull_rect();
    let x = hull.center().x;
    // Not past the quay's end before the plank is down.
    if x > t.x + towns::QUAY_AFTER - 60.0 || w.river.island_half(x) > 0.0 {
        return None;
    }
    // From the bank beside it, for a short plank. Half past the quay, on a bend
    // that bank may stay out of reach: then from where it comes nearest, as
    // the helm steers by, and the plank is a long one.
    let bank = match (x > t.x, t.top) {
        (true, _) => towns::bank(w, &t),
        (false, true) => w.river.top(x),
        (false, false) => w.river.bottom(x),
    };
    let gap = if t.top {
        hull.y - bank
    } else {
        bank - hull.bottom()
    };
    (gap <= QUAY_REACH && gangway(&w.boat, t.top, t.x).is_some()).then_some(t)
}

/// Whether {b} would tie up now, at a patch or at a town's quay.
pub fn can_tie(w: &World) -> bool {
    spot(w).is_some() || town_spot(w).is_some()
}

/// The cell where a plank goes over to the bank: open boards on the lowest
/// floor along the hull's side facing it, nearest the patch.
pub fn gangway(boat: &Boat, top: bool, x: f32) -> Option<(i32, i32)> {
    let hull = boat.hull_rect();
    boat.cells
        .iter()
        .filter(|c| c.floor == 0 && c.room.walkable())
        .min_by(|a, b| {
            let score = |c: &&crate::boat::BoatCell| {
                let r = boat.cell_rect(c.col, c.row);
                let edge = if top {
                    r.y - hull.y
                } else {
                    hull.bottom() - r.bottom()
                };
                edge * 4.0 + (r.center().x - x).abs()
            };
            score(a).total_cmp(&score(b))
        })
        .map(|c| (c.col, c.row))
}

/// Ties the boat up beside patch `p` and starts the stop.
pub fn tie_up(w: &mut World, p: Patch, auto: bool, events: &mut Vec<Event>) {
    let Some(g) = gangway(&w.boat, p.top, p.pos.x) else {
        return;
    };
    let r = w.boat.cell_rect(g.0, g.1);
    let x = r.center().x;
    let landing = if p.top {
        vec2(x, w.river.top(x) - 3.0)
    } else {
        vec2(x, w.river.bottom(x) + 3.0)
    };
    w.boat.vx = 0.0;
    w.boat.vy = 0.0;
    w.moor = Some(Mooring {
        slot: p.slot,
        growth: p.growth,
        top: p.top,
        pos: p.pos,
        left: p.growth.total(),
        total: p.growth.total(),
        gangway: g,
        landing,
        age: 0,
        leaving: false,
        auto,
        got: 0,
        idle: 0,
        town: None,
    });
    w.stops += 1;
    events.push(Event::Moored {
        tied: true,
        x: landing.x,
        y: landing.y,
    });
    w.say(match p.growth {
        Growth::Berries => "We tie up by a berry bush on the bank. Baskets out.",
        Growth::Timber => "We tie up under a stand of trees. Axes out.",
        Growth::Reeds => "We tie up by a reed bed. Sickles out.",
    });
}

/// Ties the boat up at town `t`'s quay: the crew walk into town with what
/// they can spare to sell, and buy what runs low.
pub fn tie_up_town(w: &mut World, t: Town, auto: bool, events: &mut Vec<Event>) {
    // The plank goes over at the end of the boat nearest the town's middle.
    let Some(g) = gangway(&w.boat, t.top, t.x) else {
        return;
    };
    let r = w.boat.cell_rect(g.0, g.1);
    let gx = r.center().x;
    let landing = if t.top {
        vec2(gx, w.river.top(gx) - 3.0)
    } else {
        vec2(gx, w.river.bottom(gx) + 3.0)
    };
    w.boat.vx = 0.0;
    w.boat.vy = 0.0;
    w.purse.docked = t.n + 1;
    w.moor = Some(Mooring {
        slot: i32::MIN,
        growth: Growth::Berries,
        top: t.top,
        pos: towns::market(&w.river, &t, None),
        left: 0,
        total: 0,
        gangway: g,
        landing,
        age: 0,
        leaving: false,
        auto,
        got: 0,
        idle: 0,
        town: Some(t.n),
    });
    events.push(Event::Moored {
        tied: true,
        x: landing.x,
        y: landing.y,
    });
    let asleep = auto && !stalls_open(w);
    w.say(if asleep {
        format!("{} is asleep. We tie up at the quay till morning.", t.name)
    } else {
        format!("We tie up at {} and go into town.", t.quay_name())
    });
}

/// Whether the helm would tie up by itself now: the boat left alone, by day,
/// and not straight after the last stop. Not so late that it would keep
/// them from supper and the tune.
fn auto_ok(w: &World) -> bool {
    let (_, hour) = w.clock();
    w.tuning.shore.auto
        && !w.build.open
        && w.idle >= w.tuning.camera.idle_helm
        && (6.0..17.5).contains(&hour)
        && w.moor_wait == 0
        && !w.fishing()
}

/// {b} or the button: ties up when a patch is beside the hull, and calls
/// everyone back while tied up. Says whether it took the press, so the anchor
/// does not.
pub fn press(w: &mut World, asked: bool, events: &mut Vec<Event>) -> bool {
    if !asked {
        return false;
    }
    if let Some(m) = &mut w.moor {
        if !m.leaving {
            m.leaving = true;
            w.say("Everyone back aboard! We cast off once all are on.");
        }
        return true;
    }
    if let Some(p) = spot(w) {
        tie_up(w, p, false, events);
        return true;
    }
    if let Some(t) = town_spot(w) {
        tie_up_town(w, t, false, events);
        return true;
    }
    false
}

/// A stop goes on: the helm ties up by itself, the crew are sent ashore and
/// brought back, and the boat casts off once all are aboard.
pub fn step(w: &mut World, events: &mut Vec<Event>) {
    w.moor_wait = w.moor_wait.saturating_sub(1);
    if w.moor.is_none() {
        // A town with trading to do: the boat ties up and the crew go in,
        // watched or not, once a town, by day while the stalls are open.
        // By night only for a passenger or a parcel that is for that town, for
        // somebody waiting there with a bunk free for them, or
        // where the town before was passed too: never two missed in a row,
        // nor the first of a voyage.
        if let Some(t) = town_spot(w)
            && w.purse.docked < t.n + 1
            && (stalls_open(w) && (towns::trade_left(w, &t) || fares::to_take(w, t.n))
                || fares::to_land(w, t.n)
                || (!stalls_open(w)
                    && (w.purse.docked == 0
                        || w.purse.docked + 1 < t.n
                        || fares::rider_waits(w, t.n))))
        {
            tie_up_town(w, t, true, events);
        } else if auto_ok(w)
            && let Some(p) = spot(w)
        {
            let caps = stores::caps(&w.boat);
            if wants_patch(w, &caps, p.growth) {
                tie_up(w, p, true, events);
            }
        }
        if w.moor.is_none() {
            // A save or a change of plan left someone ashore: they come aboard.
            for i in 0..w.crew.len() {
                if w.crew[i].job == Job::Ashore || w.crew[i].land.is_some() {
                    board(w, i, None);
                }
            }
            return;
        }
    }
    let caps = stores::caps(&w.boat);
    let night = w.night();
    let Some(m) = &mut w.moor else { return };
    m.age += 1;
    let good = m.growth.good();
    // Berries find room in a full larder: they take the place of plainer food.
    let full = w.stores.get(good) >= caps.get(good)
        && !(m.growth == Growth::Berries && w.kitchen.takes_fruit());
    let ashore = w.crew.iter().filter(|c| c.job == Job::Ashore).count();
    m.idle = if ashore == 0 { m.idle + 1 } else { 0 };
    if !m.leaving
        && m.town.is_none()
        && (m.left == 0
            || full
            || m.age >= LONGEST
            || (m.auto && night)
            || (m.auto && m.idle >= NO_HANDS))
    {
        m.leaving = true;
    }
    let m = *m;
    if let Some(n) = m.town {
        step_town_stop(w, n, events);
        return;
    }
    if !m.leaving {
        send_ashore(w, &m);
    }
    let walk = land_speed(w.tuning.crew.walk);
    for i in 0..w.crew.len() {
        if w.crew[i].job == Job::Ashore && w.crew[i].path.is_empty() {
            step_ashore(w, i, walk, events);
        }
    }
    if w.moor.is_some_and(|m| m.leaving) && w.crew.iter().all(|c| c.job != Job::Ashore) {
        cast_off(w, events);
    }
}

/// Sends free hands ashore until there are enough on the bank and going.
fn send_ashore(w: &mut World, m: &Mooring) {
    // While pieces wait to be built, fewer go ashore for berries or reeds and
    // the rest stay aboard. Timber is what the building eats, so a stand of
    // trees still takes the full party.
    let building = w.plans.iter().any(|p| !p.done());
    let most = if building && m.growth.good() != Good::Wood {
        WHILE_BUILDING
    } else {
        MOST_ASHORE
    };
    let hands = most.min(w.crew.len());
    let going = w.crew.iter().filter(|c| c.job == Job::Ashore).count();
    // What the crew ashore will carry back between them already covers what is left.
    let coming = (going as u32) * LOAD;
    if going >= hands || coming >= m.left {
        return;
    }
    // On a stop the helm made by itself, nobody is taken from a tune, nor the
    // last one at the rods with three or more aboard. A stop asked for takes
    // anyone idle.
    let fishers = w.crew.iter().filter(|c| c.job == Job::Fish).count();
    let spare_rod = !m.auto || fishers > 1 || w.crew.len() < 3;
    let free = |c: &Member| {
        (c.job == Job::Free
            || c.job.idle()
            || (c.job == Job::Fish && spare_rod)
            || (c.job == Job::Gather && !m.auto))
            && c.land.is_none()
            && crate::plans::total(&c.carry) == 0
            && c.food > 0.3
            && c.water > 0.3
            && c.rest > 0.25
            && (c.job != Job::Free || c.path.is_empty())
    };
    let goal = (0u8, m.gangway.0, m.gangway.1);
    let Some(i) = growth::keenest(&w.crew, growth::Skill::Foraging, free) else {
        return;
    };
    let from = w.crew[i].cell();
    let Some(path) = crate::crew::walk_over(&w.boat, from, |s| s == goal) else {
        return;
    };
    let c = &mut w.crew[i];
    c.job = Job::Ashore;
    c.trip = Trip::Off;
    c.path = path;
    c.work = 0;
    c.site = 0;
    c.target = goal;
}

/// Whether the stalls are open and people are about in the towns: by day.
pub fn stalls_open(w: &World) -> bool {
    (6.0..20.0).contains(&w.clock().1)
}

/// A stop at a town's quay goes on: the crew walk in with goods to sell and
/// out with what they bought, and the boat casts off once nothing is left to
/// trade and all are aboard.
fn step_town_stop(w: &mut World, n: u32, events: &mut Vec<Event>) {
    let Some(t) = towns::of(w.river.seed, n) else {
        if let Some(m) = &mut w.moor {
            m.leaving = true;
        }
        return;
    };
    let ashore = w.crew.iter().filter(|c| c.job == Job::Ashore).count();
    let day = stalls_open(w);
    // A stop the player asked for trades at any hour, as it always has.
    let open = day || w.moor.is_some_and(|m| !m.auto);
    let bunk = fares::bunk_to_come(w, n);
    // Come in after dark or just before it, or with something to set down yet
    // or somebody to take on: the boat lies at the quay till morning, when the
    // town is up.
    let night_in = !day
        && (w.moor).is_some_and(|m| {
            let stays = m.age <= LATE || bunk || fares::to_land(w, n) || fares::rider_waits(w, n);
            m.auto && !m.leaving && stays
        });
    if night_in && ashore == 0 && !fares::on_the_move(w) {
        if let Some(m) = &mut w.moor {
            m.idle = 0;
            m.age = m.age.clamp(1, 2);
        }
        return;
    }
    let left = (open && towns::trade_left(w, &t))
        || fares::carrying_left(w, n, day)
        || (day && fares::to_take(w, n))
        || (day && bunk)
        || fares::on_the_move(w);
    // Nobody is up yet: it waits for them.
    let abed = w.crew.iter().all(|c| c.job == Job::Sleep);
    let moving = fares::on_the_move(w);
    if let Some(m) = &mut w.moor {
        if moving || abed || (day && bunk) {
            m.idle = 0;
        }
        if !m.leaving
            && (m.age >= LONGEST
                || (m.auto && !left && ashore == 0)
                || (m.auto && m.idle >= NO_HANDS))
        {
            m.leaving = true;
        }
    }
    let Some(m) = w.moor else { return };
    let walk = land_speed(w.tuning.crew.walk);
    fares::step_stop(w, &m, &t, day, walk, events);
    if !m.leaving && left {
        send_to_town(w, &m, &t, open);
    }
    for i in 0..w.crew.len() {
        if w.crew[i].job == Job::Ashore && w.crew[i].path.is_empty() {
            step_in_town(w, i, &t, walk, events);
        }
    }
    if w.moor.is_some_and(|m| m.leaving)
        && w.crew.iter().all(|c| c.job != Job::Ashore)
        && !fares::on_the_move(w)
    {
        fares::left_behind(w, &t);
        cast_off(w, events);
    }
}

/// Sends a free hand to the gangway to carry goods into town, up to three at once.
fn send_to_town(w: &mut World, m: &Mooring, t: &Town, open: bool) {
    let going = w.crew.iter().filter(|c| c.job == Job::Ashore).count();
    let day = stalls_open(w);
    let parcels = fares::carrying_left(w, t.n, day);
    let trade = open && towns::trade_left(w, t);
    // One going to buy is enough; selling and parcels take as many as there
    // are loads. One stays aboard to build a bunk that somebody here waits for.
    let stay = usize::from(fares::bunk_to_come(w, t.n));
    if going >= MOST_ASHORE.min(w.crew.len() - stay)
        || !(parcels || trade)
        || (!parcels && towns::to_sell(w, t).is_none() && going > 0)
    {
        return;
    }
    // Nobody is sent off in the middle of a tale.
    let told = w.tales.telling.is_some();
    let free = |c: &Member| {
        (c.job.idle() || matches!(c.job, Job::Free | Job::Fish) || (c.job == Job::Gather && !told))
            && c.land.is_none()
            && crate::plans::total(&c.carry) == 0
            && c.food > 0.35
            && c.water > 0.35
            && c.rest > 0.25
            && (c.job != Job::Free || c.path.is_empty())
    };
    let goal = (0u8, m.gangway.0, m.gangway.1);
    let Some(i) = growth::keenest(&w.crew, growth::Skill::Trading, free) else {
        return;
    };
    let from = w.crew[i].cell();
    // Parcels first: those for this town, then those waiting here.
    let errand = fares::send(w, i, t.n, goal, day);
    if errand.is_none() && !trade {
        return;
    }
    let Some(path) = errand.or_else(|| crate::crew::walk_over(&w.boat, from, |s| s == goal)) else {
        return;
    };
    let c = &mut w.crew[i];
    c.job = Job::Ashore;
    c.trip = Trip::Off;
    c.path = path;
    c.work = 0;
    c.site = 0;
    c.target = goal;
}

/// One step of someone going into town, trading there or coming back.
fn step_in_town(w: &mut World, i: usize, t: &Town, speed: f32, events: &mut Vec<Event>) {
    let Some(moor) = w.moor else {
        board(w, i, None);
        return;
    };
    let deck = moor.deck_end(&w.boat);
    let Some(mut at) = w.crew[i].land else {
        // At the gangway, aboard: a load to sell taken up from the crates, or
        // nothing to carry and going in to buy; back to the deck if called off.
        let id = w.crew[i].id;
        if moor.leaving {
            let c = &mut w.crew[i];
            c.job = Job::Free;
            c.trip = Trip::Off;
            fares::aboard(w, i);
            return;
        }
        if fares::lift(w, i) {
            // From its crate with a parcel, and on to the plank.
            let goal = (0u8, moor.gangway.0, moor.gangway.1);
            let path = crate::crew::walk_over(&w.boat, w.crew[i].cell(), |s| s == goal);
            w.crew[i].path = path.unwrap_or_default();
            w.crew[i].target = goal;
            if !w.crew[i].path.is_empty() {
                return;
            }
        }
        if fares::busy(w, id) {
            // Their hands are full, or will be.
        } else if let Some((g, n)) = towns::to_sell(w, t) {
            let n = n.min(SELL_LOAD).min(w.stores.get(g));
            *w.stores.get_mut(g) -= n;
            *w.crew[i].carry.get_mut(g) += n;
        } else if towns::to_buy(w, t).is_none() {
            let c = &mut w.crew[i];
            c.job = Job::Free;
            c.trip = Trip::Off;
            return;
        }
        let c = &mut w.crew[i];
        c.land = Some(deck);
        c.trip = Trip::Plank;
        return;
    };
    let errand = fares::goal(w, w.crew[i].id, t);
    let c = &mut w.crew[i];
    // Called back, or worn out: back to the boat, with whatever is unsold.
    let worn = c.food < 0.15 || c.water < 0.15 || c.rest < 0.1;
    if (moor.leaving || worn) && matches!(c.trip, Trip::Plank | Trip::Out) {
        c.trip = Trip::Back;
    }
    // The stall of what they carry, or the chandler's door.
    let carried = Good::ALL.into_iter().find(|&g| c.carry.get(g) > 0);
    let selling = matches!(c.trip, Trip::Off | Trip::Plank | Trip::Out | Trip::Work);
    let goal = errand.unwrap_or_else(|| towns::market(&w.river, t, carried.filter(|_| selling)));
    match c.trip {
        Trip::Off | Trip::Plank => {
            if walk(&mut at, moor.landing, speed) {
                c.trip = Trip::Out;
            }
        }
        Trip::Out => {
            if walk_ashore(&w.river, &mut at, goal, speed) {
                c.trip = Trip::Work;
                c.work = 0;
            }
        }
        Trip::Work => {
            c.work += 1;
            if c.work >= TRADE / 2 && errand.is_some() {
                c.work = 0;
                w.crew[i].land = Some(at);
                fares::hand_over(w, i, t, at, events);
                // Hands free and another parcel waiting: they fetch that one.
                let free = !fares::busy(w, w.crew[i].id);
                let gangway = (0u8, moor.gangway.0, moor.gangway.1);
                let more = free
                    && !moor.leaving
                    && stalls_open(w)
                    && !fares::to_land(w, t.n)
                    && fares::send(w, i, t.n, gangway, true).is_some();
                w.crew[i].trip = if more { Trip::Out } else { Trip::Back };
                return;
            }
            if c.work >= TRADE {
                c.work = 0;
                c.trip = Trip::Back;
                w.crew[i].land = Some(at);
                let got = towns::sell_load(w, i, t, at, events);
                if let Some(m) = &mut w.moor {
                    m.got += got;
                }
                towns::buy_load(w, i, t, events);
                return;
            }
        }
        Trip::Back => {
            if walk_ashore(&w.river, &mut at, moor.landing, speed) {
                c.trip = Trip::Up;
            }
        }
        Trip::Up => {
            if walk(&mut at, deck, speed) {
                c.land = Some(at);
                board(w, i, Some(moor.landing));
                crate::friends::post(w, i, t, events);
                return;
            }
        }
    }
    w.crew[i].land = Some(at);
}

/// Goods one of the crew carries into town a trip.
pub const SELL_LOAD: u32 = 5;

/// Moves `at` toward `to` by `speed`, and says whether it got there.
pub fn walk(at: &mut Vec2, to: Vec2, speed: f32) -> bool {
    let d = to - *at;
    let len = d.length();
    if len <= speed {
        *at = to;
        true
    } else {
        *at += d * (speed / len);
        false
    }
}

/// How far from the water's edge folk walk along a bank, px.
const DRY: f32 = 5.0;

/// Moves `at` toward `to` over land, as `walk` does, and keeps to the bank
/// where the river bends in between, but for the last few steps.
pub fn walk_ashore(river: &River, at: &mut Vec2, to: Vec2, speed: f32) -> bool {
    if walk(at, to, speed) {
        return true;
    }
    if at.distance(to) < DRY + 3.0 || river.dry_distance(at.x, at.y) >= DRY {
        return false;
    }
    // What they make for stands in the water: this is as near as they get.
    if (at.x - to.x).abs() <= speed.max(1.0) && river.dry_distance(to.x, to.y) < DRY {
        return true;
    }
    let mid = river.center(at.x);
    let side = if at.y < mid { -1.0 } else { 1.0 };
    let (island, half) = (river.island_half(at.x), river.half_width(at.x));
    // An island's bank or the river's own, whichever they are nearer.
    let dry = if (at.y - mid).abs() * 2.0 < island + half && island > DRY {
        mid + side * (island - DRY)
    } else {
        mid + side * (half + DRY)
    };
    at.y += (dry - at.y).clamp(-2.5 * speed, 2.5 * speed);
    false
}

/// One step of someone on the way ashore, on the bank or on the way back.
fn step_ashore(w: &mut World, i: usize, speed: f32, events: &mut Vec<Event>) {
    let Some(moor) = w.moor else {
        board(w, i, None);
        return;
    };
    let deck = moor.deck_end(&w.boat);
    let quick = growth::pace(&w.crew[i], growth::Skill::Foraging);
    let c = &mut w.crew[i];
    let tired = if c.food <= 0.0 || c.water <= 0.0 {
        0.5
    } else {
        1.0
    };
    let speed = speed * tired;
    let Some(mut at) = c.land else {
        // At the gangway, aboard: over the plank, or back to the deck if called off.
        if moor.leaving {
            c.job = Job::Free;
            c.trip = Trip::Off;
        } else {
            c.land = Some(deck);
            c.trip = Trip::Plank;
        }
        return;
    };
    // Anyone ashore turns back when they are called, or worn out.
    let worn = c.food < 0.15 || c.water < 0.15 || c.rest < 0.1;
    if (moor.leaving || worn) && matches!(c.trip, Trip::Out | Trip::Work | Trip::Plank) {
        c.trip = Trip::Back;
    }
    match c.trip {
        Trip::Off | Trip::Plank => {
            if walk(&mut at, moor.landing, speed) {
                c.trip = Trip::Out;
            }
        }
        Trip::Out => {
            if walk_ashore(&w.river, &mut at, moor.work_spot(c.id), speed) {
                c.trip = Trip::Work;
                c.work = 0;
            }
        }
        Trip::Work => {
            c.work += 1;
            let g = moor.growth.good();
            if c.work >= moor.growth.work() * 100 / quick {
                c.work = 0;
                if let Some(m) = &mut w.moor
                    && m.left > 0
                {
                    m.left -= 1;
                    *c.carry.get_mut(g) += 1;
                    events.push(Event::Picked {
                        growth: moor.growth,
                        x: at.x,
                        y: at.y,
                    });
                }
                let left = w.moor.map_or(0, |m| m.left);
                if c.carry.get(g) >= LOAD || left == 0 {
                    c.trip = Trip::Back;
                } else {
                    // The next tree may stand elsewhere: walk over to it.
                    let spot = w.moor.map_or(at, |m| m.work_spot(c.id));
                    if spot.distance(at) > 1.0 {
                        c.trip = Trip::Out;
                    }
                }
            }
        }
        Trip::Back => {
            if walk_ashore(&w.river, &mut at, moor.landing, speed) {
                c.trip = Trip::Up;
            }
        }
        Trip::Up => {
            if walk(&mut at, deck, speed) {
                c.land = Some(at);
                board(w, i, Some(moor.landing));
                return;
            }
        }
    }
    w.crew[i].land = Some(at);
}

/// Brings someone aboard at the gangway, and what they carry into the stores.
fn board(w: &mut World, i: usize, pop_at: Option<Vec2>) {
    let caps = stores::caps(&w.boat);
    let c = &mut w.crew[i];
    let mut brought = 0;
    for g in Good::ALL {
        let n = c.carry.get(g);
        if n == 0 {
            continue;
        }
        let mut got = w.stores.add(g, n, &caps);
        if g == Good::Food && w.moor.is_some_and(|m| m.town.is_none()) {
            w.kitchen.note(cooking::Kind::Fruit, got);
            got += w.kitchen.swap_in_fruit(n - got);
        }
        brought += got;
        if let Some(at) = pop_at {
            w.flotsam.popups.push(Popup {
                pos: at,
                good: g,
                amount: got,
                age: 0,
            });
        }
    }
    c.carry = Stores::default();
    c.land = None;
    c.trip = Trip::Off;
    c.job = Job::Free;
    c.path.clear();
    c.work = 0;
    // Back on the deck by the gangway, or the nearest open boards to where they were.
    if let Some(m) = w.moor {
        c.floor = 0;
        c.at = vec2(m.gangway.0 as f32 + 0.5, m.gangway.1 as f32 + 0.5);
    }
    crate::crew::settle(c, &w.boat);
    crate::chores::soil(&mut w.boat, c.cell(), crate::chores::MUD);
    if let Some(m) = &mut w.moor {
        m.got += brought;
    }
    fares::aboard(w, i);
}

/// Everyone aboard: the plank comes in, the rope off, and the river takes the boat.
fn cast_off(w: &mut World, events: &mut Vec<Event>) {
    let Some(m) = w.moor.take() else { return };
    events.push(Event::Moored {
        tied: false,
        x: m.landing.x,
        y: m.landing.y,
    });
    if let Some(n) = m.town {
        let name = towns::of(w.river.seed, n).map_or("the", |t| t.name);
        w.say(if m.got > 0 {
            format!("All aboard from {name} with {} coins. We cast off.", m.got)
        } else {
            format!("All aboard from {name}. We cast off.")
        });
        return;
    }
    w.shore.pick(m.slot);
    w.moor_wait = AUTO_WAIT;
    let what = match m.growth {
        Growth::Berries => "berries",
        g => g.good().name(),
    };
    w.say(if m.got > 0 {
        format!("All aboard with {} {what}. We cast off.", m.got)
    } else {
        "All aboard. We cast off.".to_string()
    });
}

/// The plank, the mooring ropes and the stake on the bank, under the boat.
pub fn draw_low(w: &World, d: &mut DrawList) {
    use crate::colors::*;
    let Some(m) = &w.moor else { return };
    let deck = m.deck_end(&w.boat);
    let hull = w.boat.hull_rect();
    // The plank: two boards' width from the deck to the bank.
    let (y0, y1) = if m.top {
        (m.landing.y, deck.y)
    } else {
        (deck.y, m.landing.y)
    };
    d.rect(Rect::new(deck.x - 3.0, y0, 6.0, (y1 - y0).max(1.0)), WOOD2)
        .tag("plank", 0);
    d.rect(Rect::new(deck.x - 3.0, y0, 1.0, (y1 - y0).max(1.0)), WOOD0)
        .tag("plank", 0);
    d.rect(Rect::new(deck.x + 2.0, y0, 1.0, (y1 - y0).max(1.0)), WOOD0)
        .tag("plank", 0);
    // Two ropes from the hull's corners to stakes on the bank.
    let edge = if m.top { hull.y } else { hull.bottom() };
    for (k, x) in [hull.x + 4.0, hull.right() - 4.0].into_iter().enumerate() {
        let bank = if m.top {
            w.river.top(x) - 4.0
        } else {
            w.river.bottom(x) + 4.0
        };
        let stake = vec2(x + if k == 0 { -6.0 } else { 6.0 }, bank);
        d.line(vec2(x, edge), stake, CLOTH1)
            .tag("mooring_rope", k as u32);
        d.rect(Rect::new(stake.x - 1.0, stake.y - 1.0, 3.0, 3.0), WOOD0)
            .tag("stake", k as u32);
    }
}

/// How far along the stop is, a bar over the patch, drawn over the trees.
pub fn draw_high(w: &World, d: &mut DrawList) {
    use crate::colors::*;
    let Some(m) = &w.moor else { return };
    if m.town.is_some() {
        return;
    }
    let done = (m.total - m.left) as f32 / m.total.max(1) as f32;
    let at = m.pos + vec2(-9.0, m.inland() * 18.0 - 2.0);
    let bar = Rect::new(at.x, at.y, 18.0, 3.0);
    d.rect(
        Rect::new(bar.x - 1.0, bar.y - 1.0, bar.w + 2.0, bar.h + 2.0),
        INK,
    )
    .tag("stop_bar", 0);
    d.rect(bar, crate::draw::PANEL).tag("stop_bar", 0);
    d.rect(
        Rect::new(bar.x, bar.y, (bar.w * done).round(), bar.h),
        crate::draw::good_color(m.growth.good()),
    )
    .tag("stop_bar", 1);
}

/// What the crew ashore look like at work: an axe that swings, hands at a bush,
/// a sickle in the reeds.
pub fn draw_tool(w: &World, d: &mut DrawList, c: &Member, p: Vec2) {
    use crate::colors::*;
    let Some(m) = &w.moor else { return };
    if c.trip != Trip::Work {
        return;
    }
    if m.town.is_some() {
        // A coin turned over in the hand while the bargain is struck.
        let beat = (w.tick / 15 + u64::from(c.id)).is_multiple_of(2);
        let y = if beat { -4.0 } else { -2.0 };
        d.rect(Rect::new(p.x + 4.0, p.y + y, 2.0, 2.0), FIRE2)
            .tag("trading", c.id);
        return;
    }
    let id = c.id;
    let beat = (w.tick / 12 + u64::from(id)).is_multiple_of(2);
    match m.growth {
        Growth::Timber => {
            let tip = if beat {
                vec2(6.0, -7.0)
            } else {
                vec2(8.0, -1.0)
            };
            d.line(p + vec2(2.0, 0.0), p + tip, WOOD3).tag("axe", id);
            d.rect(
                Rect::new(p.x + tip.x - 1.0, p.y + tip.y - 1.0, 3.0, 2.0),
                STONE3,
            )
            .tag("axe", id);
            if beat {
                // Chips flying off the trunk.
                d.rect(Rect::new(p.x + 9.0, p.y - 5.0, 1.0, 1.0), WOOD4)
                    .tag("chips", id);
            }
        }
        Growth::Berries => {
            let y = if beat { -3.0 } else { -1.0 };
            d.rect(Rect::new(p.x + 4.0, p.y + y, 2.0, 2.0), ROOF2)
                .tag("picking", id);
        }
        Growth::Reeds => {
            let tip = if beat {
                vec2(7.0, -3.0)
            } else {
                vec2(6.0, 2.0)
            };
            d.line(p + vec2(2.0, 0.0), p + tip, STONE3)
                .tag("sickle", id);
        }
    }
}

/// What a crew member is doing, in words: "in town" for those gone to trade.
pub fn verb(w: &World, m: &Member) -> &'static str {
    if m.job == Job::Ashore && w.moor.is_some_and(|s| s.town.is_some()) {
        return match w.fares.riders.iter().find(|r| r.m.id == m.id) {
            Some(r) if r.stage == crate::fares::Stage::Going => "going ashore",
            Some(_) => "coming aboard",
            None if w.fares.in_arms(m.id).is_some() => "carrying a parcel",
            None => "in town",
        };
    }
    if let Some((who, _)) = w.friends.reader
        && m.job == Job::Gather
    {
        return if who == m.id {
            "reading a letter"
        } else {
            "hearing a letter"
        };
    }
    if let Some(v) = crate::tales::verb(w, m) {
        return v;
    }
    if crate::chores::opponent(m, w.aboard()).is_some() {
        return "playing cards";
    }
    m.job.verb()
}
