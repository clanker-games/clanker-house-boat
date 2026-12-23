//! The crew: people who live on the boat and look after it by themselves. Each
//! has food, water and rest; when free they pick the most pressing job, walk to
//! it over the deck and the stairs, and do it.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::boat::{Boat, CELL, FLOORS, GRID_H, GRID_W, Room};
use crate::chores::{self, Chore, Pastime, Today};
use crate::cooking::{self, Dish, Perk, Pot};
use crate::growth::{self, Bond, Skill, Skills};
use crate::pairs::{self, Pair};
use crate::plans::{Plan, minus, total};
use crate::stores::{Good, Stores};

/// Names, picked in turn from the seed.
pub const NAMES: [&str; 24] = [
    "Ada", "Bram", "Cass", "Dov", "Edie", "Finn", "Gus", "Hana", "Ivo", "June", "Kit", "Lou",
    "Mae", "Ned", "Ola", "Pip", "Rue", "Sol", "Tam", "Uma", "Vik", "Wren", "Yuri", "Zed",
];

/// A planter is ready to pick at this fill.
pub const GROWN: u32 = 1800;

/// A place on the boat: floor, column, row.
pub type Spot = (u8, i32, i32);

/// What someone is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Job {
    /// Nothing: picks a job next step.
    Free,
    Wander,
    Drink,
    Eat,
    Sleep,
    Repair,
    Harvest,
    Fish,
    /// Evenings: gathered by a lantern or the stove, one of them playing the
    /// fiddle.
    Gather,
    /// Carrying goods from the crates to a piece marked out: to the crates
    /// with empty hands, then to the piece.
    Haul,
    /// Putting up a piece whose goods are all there.
    Build,
    /// Off the boat at a stop: over the plank, picking or chopping on the bank,
    /// and back with a load (see `moor.rs`).
    Ashore,
    /// Keeping the boat clean and in order (see `chores.rs`).
    Chore(Chore),
    /// Passing the time with nothing else to do.
    Pastime(Pastime),
    /// Carrying a parcel to the crate kept for it (see `fares.rs`).
    Stow,
    /// Stirring a potful at the stove for everyone (see `cooking.rs`).
    Cook,
    /// Fetching a bowl from the stove, then sitting down with it.
    Dine,
}

/// Where someone going ashore has got to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Trip {
    /// Aboard, walking to the gangway.
    #[default]
    Off,
    /// Crossing the plank to the bank.
    Plank,
    /// Walking to the bush, the tree or the reeds.
    Out,
    /// Picking, chopping or cutting.
    Work,
    /// Walking back to the plank with a load.
    Back,
    /// Crossing the plank back aboard.
    Up,
}

impl Job {
    /// Idle work, that gives way to anything that matters more.
    pub fn idle(self) -> bool {
        matches!(self, Job::Wander | Job::Chore(_) | Job::Pastime(_))
    }

    pub fn verb(self) -> &'static str {
        match self {
            Job::Free => "looking around",
            Job::Wander => "taking in the view",
            Job::Drink => "having a drink",
            Job::Eat => "eating",
            Job::Sleep => "asleep",
            Job::Repair => "fixing a leak",
            Job::Harvest => "picking the planter",
            Job::Fish => "fishing",
            Job::Gather => "singing along",
            Job::Haul => "carrying supplies",
            Job::Build => "building",
            Job::Ashore => "ashore",
            Job::Stow => "stowing a parcel",
            Job::Cook => "cooking for all",
            Job::Dine => "having a meal",
            Job::Chore(c) => c.verb(),
            Job::Pastime(p) => chores::pastime_verb(p),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Member {
    pub id: u32,
    /// An index into `NAMES`, or from `fares::FROM_GUESTS` on into the
    /// passengers' names.
    pub name: u8,
    /// Picks the colors of their hair and shirt.
    pub look: u32,
    pub floor: u8,
    /// Where they stand, in cells from the grid's corner: (2.5, 4.5) is the
    /// middle of column 2, row 4.
    pub at: Vec2,
    /// The cells still to walk, the next first.
    pub path: Vec<Spot>,
    pub job: Job,
    /// The cell the job is about (the bed, the leak, the planter).
    pub target: Spot,
    /// Steps spent at the job once there.
    pub work: u32,
    pub food: f32,
    pub water: f32,
    pub rest: f32,
    /// The day they came aboard, from 1; 0 in a save from before it was kept.
    #[serde(default)]
    pub joined: u32,
    /// The goods in their arms, on the way to a piece marked out.
    #[serde(default)]
    pub carry: Stores,
    /// The plan they carry to or work on, by its id; 0 for none.
    #[serde(default)]
    pub site: u32,
    /// Where they stand in the world while off the boat at a stop; `None` aboard.
    #[serde(default)]
    pub land: Option<Vec2>,
    /// How far along a trip ashore they are.
    #[serde(default)]
    pub trip: Trip,
    /// How many boards cleaned in this go, or how many steps the pastime in
    /// hand lasts.
    #[serde(default)]
    pub spell: u32,
    /// What they last passed the time with, so the next is something else.
    #[serde(default)]
    pub last: Option<Pastime>,
    /// A passenger: they live aboard as the crew do, but never work.
    #[serde(default, skip_serializing_if = "is_false")]
    pub guest: bool,
    /// What they have practiced, and so how good they are at it.
    #[serde(default, skip_serializing_if = "Skills::none")]
    pub skills: Skills,
    /// The good their last meal does them, and the step it lasts to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fed: Option<(Perk, u64)>,
    /// The potful they last had a bowl from.
    #[serde(default)]
    pub pot: u32,
    /// What they take to by nature; `None` in a save from before it was kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub knack: Option<Skill>,
    /// Steps left of being glad that a wish came true.
    #[serde(default, skip_serializing_if = "none_left")]
    pub glad: u32,
}

fn none_left(n: &u32) -> bool {
    *n == 0
}

fn is_false(b: &bool) -> bool {
    !b
}

impl Member {
    pub fn name(&self) -> &'static str {
        if self.guest {
            return crate::fares::GUESTS[self.name as usize % crate::fares::GUESTS.len()];
        }
        // Someone who came for a ride and stayed keeps their own name.
        if self.name >= crate::fares::FROM_GUESTS {
            let k = (self.name - crate::fares::FROM_GUESTS) as usize;
            return crate::fares::GUESTS[k % crate::fares::GUESTS.len()];
        }
        NAMES[self.name as usize % NAMES.len()]
    }

    pub fn cell(&self) -> Spot {
        (
            self.floor,
            self.at.x.floor() as i32,
            self.at.y.floor() as i32,
        )
    }

    /// Their world position, on their floor as drawn, or on the bank.
    pub fn world(&self, boat: &Boat) -> Vec2 {
        if let Some(at) = self.land {
            return at;
        }
        boat.pos + self.at * CELL - vec2(0.0, crate::boat_draw::lift(self.floor))
    }

    /// How they feel, 0 to 1.
    pub fn mood(&self) -> f32 {
        (self.food.min(self.water) * 0.5 + self.rest * 0.25 + (self.food + self.water) * 0.125)
            .clamp(0.0, 1.0)
    }

    fn arrived(&self) -> bool {
        self.path.is_empty()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrewTuning {
    /// Days a full stomach lasts.
    pub food_days: f32,
    /// Days a full drink lasts.
    pub water_days: f32,
    /// Days awake before rest runs out.
    pub awake_days: f32,
    /// Days of sleep in a bed to rest fully.
    pub sleep_days: f32,
    /// Cells a second they walk.
    pub walk: f32,
    /// Steps to fix one point of leak; half with a workbench.
    pub repair_steps: u32,
    /// Steps between fish at a fishing spot that someone is working.
    pub fish_every: u32,
}

/// Whether someone can stand on a cell.
pub fn standable(boat: &Boat, s: Spot) -> bool {
    boat.cell(s.0, s.1, s.2).is_some_and(|c| c.room.walkable())
}

fn index(s: Spot) -> usize {
    (s.0 as usize * GRID_H as usize + s.2 as usize) * GRID_W as usize + s.1 as usize
}

fn on_grid(s: Spot) -> bool {
    (0..GRID_W).contains(&s.1) && (0..GRID_H).contains(&s.2) && s.0 < FLOORS
}

/// The cells one step from `s`: the four beside it, and up or down a stair.
fn steps_from(boat: &Boat, s: Spot) -> Vec<Spot> {
    let (f, c, r) = s;
    let mut out: Vec<Spot> = Boat::neighbours(c, r)
        .iter()
        .map(|&(nc, nr)| (f, nc, nr))
        .collect();
    if boat.cell(f, c, r).is_some_and(|x| x.room == Room::Stairs) && boat.has(f + 1, c, r) {
        out.push((f + 1, c, r));
    }
    if f > 0
        && boat
            .cell(f - 1, c, r)
            .is_some_and(|x| x.room == Room::Stairs)
    {
        out.push((f - 1, c, r));
    }
    out
}

/// The shortest walk from `from` to any cell for which `goal` is true, by
/// standable cells. The path leaves out `from` itself.
pub fn walk_to(boat: &Boat, from: Spot, goal: impl Fn(Spot) -> bool) -> Option<Vec<Spot>> {
    search(boat, from, goal, standable)
}

/// A walk to work on a piece: on open boards if there is one, else climbing
/// over crates and barrels, which is slow going but gets there.
pub fn walk_over(boat: &Boat, from: Spot, goal: impl Fn(Spot) -> bool) -> Option<Vec<Spot>> {
    walk_to(boat, from, &goal)
        .or_else(|| search(boat, from, &goal, |b, s| b.cell(s.0, s.1, s.2).is_some()))
}

/// A walk to work on a piece at `site`: right beside it where the boards
/// allow, else as near as two cells off, reaching over the rail or a crate,
/// and climbing over crates only when no open boards lead there.
pub fn walk_to_site(boat: &Boat, from: Spot, site: Spot) -> Option<Vec<Spot>> {
    let near = crate::plans::access_within(site, 1);
    let far = crate::plans::access(site);
    let climb = |b: &Boat, s: Spot| b.cell(s.0, s.1, s.2).is_some();
    walk_to(boat, from, &near)
        .or_else(|| walk_to(boat, from, &far))
        .or_else(|| search(boat, from, &near, climb))
        .or_else(|| search(boat, from, &far, climb))
}

/// The shortest way for something small and sure-footed: by any cell that
/// `fits`, over crates and tables, and by the stairs between floors.
pub fn clamber(
    boat: &Boat,
    from: Spot,
    goal: impl Fn(Spot) -> bool,
    fits: impl Fn(&Boat, Spot) -> bool,
) -> Option<Vec<Spot>> {
    search(boat, from, goal, fits)
}

fn search(
    boat: &Boat,
    from: Spot,
    goal: impl Fn(Spot) -> bool,
    stand: impl Fn(&Boat, Spot) -> bool,
) -> Option<Vec<Spot>> {
    let size = FLOORS as usize * GRID_W as usize * GRID_H as usize;
    let mut came: Vec<Option<Spot>> = vec![None; size];
    let mut seen = vec![false; size];
    if !on_grid(from) {
        return None;
    }
    seen[index(from)] = true;
    let mut queue = vec![from];
    let mut i = 0;
    while i < queue.len() {
        let s = queue[i];
        i += 1;
        if goal(s) {
            let mut path = vec![s];
            let mut at = s;
            while let Some(prev) = came[index(at)] {
                if prev == from {
                    break;
                }
                path.push(prev);
                at = prev;
            }
            if s == from {
                return Some(Vec::new());
            }
            path.reverse();
            return Some(path);
        }
        for n in steps_from(boat, s) {
            if on_grid(n) && !seen[index(n)] && stand(boat, n) {
                seen[index(n)] = true;
                came[index(n)] = Some(s);
                queue.push(n);
            }
        }
    }
    None
}

/// Where to stand to use cell `t`: on it if it can be stood on, else beside it.
fn use_from(boat: &Boat, t: Spot) -> impl Fn(Spot) -> bool + '_ {
    move |s: Spot| {
        if standable(boat, t) {
            s == t
        } else {
            s.0 == t.0 && Boat::neighbours(t.1, t.2).contains(&(s.1, s.2))
        }
    }
}

/// The world the crew acts on, borrowed for one step.
pub struct Ship<'a> {
    pub boat: &'a mut Boat,
    pub stores: &'a mut Stores,
    pub caps: Stores,
    pub night: bool,
    /// The hours before dark, when the crew gather for a tune.
    pub evening: bool,
    pub rng: &'a mut Rng,
    pub day_len: u32,
    pub tick: u64,
    /// The pieces marked out, and the ids of those the crew can work on now.
    pub plans: &'a mut Vec<Plan>,
    pub ready: &'a [u32],
    /// Goods carried a trip.
    pub carry: u32,
    /// The share of their pace kept while carrying goods.
    pub laden: f32,
    /// What the stores keep back from the building, for mending leaks.
    pub keep: Stores,
    /// How many are aboard.
    pub crew: usize,
    /// The quiet hours after noon, when one may sit at a rod for the fun of it.
    pub afternoon: bool,
    /// Whether a tale is being told.
    pub story: bool,
    /// The places round the midwinter tree, while it stands.
    pub tree: &'a [Spot],
    /// The day, the hour and the weather, for the chores and pastimes.
    pub today: Today,
    /// What helps everyone along just now.
    pub help: Help,
    /// How the crew get on with each other.
    pub bonds: &'a [Bond],
    /// What wants cooking now, if anything, and the potful on the stove.
    pub cook: Option<Dish>,
    /// Whether the pot wants fish, though the larder is full.
    pub fish_wanted: bool,
    pub pot: &'a mut Option<Pot>,
}

/// What helps everyone aboard along: how much of a day's usual each kind of
/// work gets done, in hundredths, and shares on how they rest and eat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Help {
    pub fish: u32,
    /// Building and mending.
    pub craft: u32,
    /// A share on the rest a bed gives.
    pub sleep: f32,
    /// A share on how long a rested one stays so.
    pub awake: f32,
    /// How many times slower they tire at the tune.
    pub tune: f32,
    /// What more a cooked meal fills.
    pub meal: f32,
}

impl Default for Help {
    fn default() -> Help {
        Help {
            fish: 100,
            craft: 100,
            sleep: 1.0,
            awake: 1.0,
            tune: 3.0,
            meal: 0.0,
        }
    }
}

/// The steps of work done in step `tick` at `pace` hundredths of the usual:
/// one, with one more or one less now and then.
pub fn steps_at(tick: u64, pace: u32) -> u32 {
    let p = u64::from(pace);
    ((tick + 1) * p / 100 - tick * p / 100) as u32
}

/// What a member did this step that the log would tell.
pub enum Deed {
    Fished,
    /// Caught one with the larder full, and let it go back.
    LetGo,
    Repaired,
    /// Picked a planter, and stowed this much.
    Harvested(u32),
    WentToBed,
    WokeUp,
    /// Off to eat or drink with little left in them: which of the two is low.
    Hungry {
        food: bool,
        water: bool,
    },
    /// The first of the evening to sit down by the lantern.
    StruckUp,
    /// Set goods down at a piece marked out.
    Delivered,
    /// A blow of the hammer on a piece going up.
    Hammered,
    /// A stroke of the mop or the broom.
    Rubbed(Chore),
    /// Finished a chore; for boards, one of them.
    Did(Chore),
    /// Began a pastime.
    SatDown(Pastime),
    /// Set a parcel on its crate.
    Stowed,
    /// Has a potful ready, on this stove.
    Cooked(Dish, Spot),
}

/// Steps one member.
pub fn step(m: &mut Member, others: &[Member], ship: &mut Ship, t: &CrewTuning) -> Option<Deed> {
    let day = ship.day_len.max(1) as f32;
    // A good fisher waits less long, and so does one beside a friend.
    let quick = growth::pace(m, Skill::Fishing)
        + growth::company(m, others, ship.bonds)
        + cooking::helped(m, ship.tick, Perk::Keen)
        + if m.job == Job::Fish && pairs::partner(ship.boat, Pair::Livewell, m.target).is_some() {
            15
        } else {
            0
        };
    let fish_every = (t.fish_every * 100 / quick).max(1);
    // Asleep, hunger and thirst come on at a third of the rate.
    let slow = if m.job == Job::Sleep && m.arrived() {
        3.0
    } else {
        1.0
    };
    let hearty = 1.0 + cooking::helped(m, ship.tick, Perk::Hearty) as f32 / 100.0;
    m.food = (m.food - 1.0 / (slow * hearty * t.food_days * day)).max(0.0);
    m.water = (m.water - 1.0 / (slow * t.water_days * day)).max(0.0);
    if m.job == Job::Sleep && m.arrived() {
        let (f, c, r) = m.cell();
        let in_bed = ship.boat.cell(f, c, r).map(|c| c.room);
        // It wants making in the morning.
        if matches!(in_bed, Some(Room::Bed | Room::Bunk))
            && let Some(bed) = ship.boat.cell_mut(f, c, r)
        {
            bed.dirt = 1;
        }
        let gain = match in_bed {
            // Away from the noise they sleep better.
            Some(Room::Bed | Room::Bunk)
                if pairs::partner(ship.boat, Pair::QuietBed, (f, c, r)).is_some() =>
            {
                1.25
            }
            Some(Room::Bed | Room::Bunk) => 1.0,
            Some(Room::Cabin) => 0.8,
            _ => 0.5,
        };
        m.rest = (m.rest + gain * ship.help.sleep / (t.sleep_days * day)).min(1.0);
    } else if m.job == Job::Pastime(Pastime::Nap) && m.arrived() {
        m.rest = (m.rest + 0.25 / (t.sleep_days * day)).min(1.0);
    } else if m.job == Job::Pastime(Pastime::Bath) && m.arrived() {
        // Warm from the stove, it does far more.
        let hot = pairs::partner(ship.boat, Pair::HotBath, m.target).is_some();
        let gain = if hot { 1.2 } else { 0.5 };
        m.rest = (m.rest + gain / (t.sleep_days * day)).min(1.0);
    } else {
        // A tune by the lantern is nearly as good as a sit down.
        let ease = if m.job == Job::Gather && m.arrived() {
            ship.help.tune
        } else {
            1.0
        } * ship.help.awake
            * (1.0 + cooking::helped(m, ship.tick, Perk::Rested) as f32 / 100.0);
        m.rest = (m.rest - 1.0 / (ease * t.awake_days * day)).max(0.0);
    }

    // A job whose cell has gone (cleared, built over) is dropped.
    if matches!(m.job, Job::Haul | Job::Build) {
        if !ship.plans.iter().any(|p| p.id == m.site) {
            m.job = Job::Free;
            m.path.clear();
        }
    } else if m.job != Job::Free && m.job != Job::Wander && !job_still_there(ship.boat, m) {
        m.job = Job::Free;
        m.path.clear();
    }
    // Free hands: whatever they still carry goes back in the stores.
    if m.job == Job::Free {
        put_back(m, ship);
    }
    // At nightfall, idle work stops so they can turn in.
    if ship.night
        && (m.job.idle() || matches!(m.job, Job::Fish | Job::Gather))
        && !(ship.story && m.job == Job::Gather)
        && m.rest < 0.99
    {
        m.job = Job::Free;
        m.path.clear();
    }
    // Hungry or thirsty with something aboard to eat or drink: idle work waits.
    // A tale is heard out first, here and when a meal is called.
    let rapt = ship.story && m.job == Job::Gather;
    if (m.job.idle() || matches!(m.job, Job::Fish | Job::Gather))
        && !rapt
        && (m.food < 0.15 && ship.stores.food > 0 || m.water < 0.15 && ship.stores.water > 0)
    {
        m.job = Job::Free;
        m.path.clear();
    }
    // The one for the stove leaves idle work, or the rods after a catch, to cook. Now
    // and then, not each step: there may be no way to it.
    let looks = (ship.tick + u64::from(m.id) * 7).is_multiple_of(30);
    if looks
        && ship.cook.is_some()
        && !m.guest
        && (m.job.idle() || (m.job == Job::Fish && m.work >= fish_every))
        && growth::is_the_one(m, others, Skill::Cooking)
        && !others.iter().any(|o| o.job == Job::Cook)
        && cooking::to_stove(ship.boat, m.cell(), None).is_some()
    {
        m.job = Job::Free;
        m.path.clear();
    }
    // Called to a meal: idle work and the rods wait, and a tune.
    if looks
        && !rapt
        && (m.job.idle() || matches!(m.job, Job::Fish | Job::Gather))
        && m.rest >= 0.1
        && ship
            .pot
            .is_some_and(|p| ship.tick < p.at + cooking::CALL && cooking::comes(m, &p, ship.tick))
    {
        m.job = Job::Free;
        m.path.clear();
    }
    // Of an evening, idle work stops for a tune where there is a lantern.
    if ship.evening
        && (m.job.idle() || m.job == Job::Fish)
        && !others.is_empty()
        && !gathering_spots(ship.boat).is_empty()
    {
        m.job = Job::Free;
        m.path.clear();
    }
    // A piece marked out that nobody is on calls them off the rail after a
    // little while, and off the rods once a fish is in, while there is food.
    let called = match m.job {
        Job::Wander | Job::Pastime(_) => m.work >= 120,
        // With three or more aboard, the last one at the rods stays there.
        Job::Fish => {
            m.work >= fish_every
                && ship.stores.food * 3 >= ship.caps.food
                && (mates(others) < 2 || others.iter().any(|o| o.job == Job::Fish))
        }
        _ => false,
    };
    if called
        && !m.guest
        && m.path.is_empty()
        && m.rest >= 0.2
        && ship.ready.iter().any(|&id| {
            others.iter().all(|o| o.site != id)
                && ship.plans.iter().any(|p| p.id == id && !p.done())
        })
    {
        m.job = Job::Free;
    }
    if m.job != Job::Free {
        chores::join_cards(m, others, ship);
    }
    let mut deed = None;
    if m.job == Job::Free {
        deed = choose(m, others, ship, t);
    }
    // Ashore, or at the gangway to go: the stop moves them (`moor::step`).
    if m.job == Job::Ashore && (m.land.is_some() || m.path.is_empty()) {
        return deed;
    }
    // Walk.
    if let Some(&next) = m.path.first() {
        let tired = if m.food <= 0.0 || m.water <= 0.0 {
            0.5
        } else {
            1.0
        };
        let laden = if total(&m.carry) > 0 { ship.laden } else { 1.0 };
        let brisk = 1.0 + cooking::helped(m, ship.tick, Perk::Brisk) as f32 / 100.0;
        let speed = t.walk * tired * laden * brisk / 60.0;
        if next.0 != m.floor {
            // Up or down a stair: a short climb on the spot.
            m.work += 1;
            if m.work >= 30 {
                m.floor = next.0;
                m.work = 0;
                m.path.remove(0);
            }
        } else {
            let goal = vec2(next.1 as f32 + 0.5, next.2 as f32 + 0.5);
            let d = goal - m.at;
            let len = d.length();
            if len <= speed {
                m.at = goal;
                m.path.remove(0);
                chores::soil(ship.boat, next, 1);
            } else {
                m.at += d * (speed / len);
            }
        }
        return deed;
    }
    // At the job.
    m.work += 1;
    let (f, c, r) = m.target;
    match m.job {
        Job::Free => {}
        Job::Wander => {
            if m.work > 240 {
                m.job = Job::Free;
            }
        }
        Job::Gather => {
            // Nobody gets up in the middle of a tale.
            if (m.work > 900 || !ship.evening) && !ship.story {
                m.job = Job::Free;
            }
        }
        Job::Drink => {
            if m.work > 60 {
                if ship.stores.water > 0 {
                    ship.stores.water -= 1;
                    m.water = (m.water + 0.6).min(1.0);
                }
                m.job = Job::Free;
            }
        }
        Job::Eat => {
            // A stove cooks for a few: with more aboard than the stoves feed,
            // a meal fills them less.
            let stoves = pairs::fed(ship.boat);
            let cooked = (stoves as f32 / ship.crew.max(1) as f32).min(1.0);
            if m.work > 90 {
                if ship.stores.food > 0 {
                    ship.stores.food -= 1;
                    m.food = (m.food + 0.55 + (0.2 + ship.help.meal) * cooked).min(1.0);
                }
                m.job = Job::Free;
            }
        }
        Job::Cook => {
            let near = pairs::partner(ship.boat, Pair::Larder, m.target).is_some();
            if m.work >= cooking::takes(m, near) {
                m.job = Job::Free;
                if let Some(d) = ship.cook {
                    deed = Some(Deed::Cooked(d, m.target));
                }
            } else if ship.cook.is_none() {
                m.job = Job::Free;
            }
        }
        Job::Dine if m.spell == 0 => {
            // A bowl filled at the stove, and off to sit down with it.
            if m.work >= cooking::FILLS {
                m.job = Job::Free;
                if let Some(pot) = ship.pot.as_mut().filter(|p| p.left > 0) {
                    let hour = (ship.day_len / 24).max(1);
                    cooking::bowl(m, pot, ship.tick, hour, ship.help.meal);
                    if let Some(path) = to_a_seat(m, others, ship.boat) {
                        m.job = Job::Dine;
                        m.target = path.last().copied().unwrap_or(m.cell());
                        m.path = path;
                        m.work = 0;
                        m.spell = 1;
                    }
                }
            }
        }
        Job::Dine => {
            if m.work >= cooking::EATS {
                m.job = Job::Free;
                m.spell = 0;
            }
        }
        Job::Sleep => {
            if m.rest >= 1.0 && !ship.night {
                m.job = Job::Free;
                deed = Some(Deed::WokeUp);
            } else if m.food < 0.1 && ship.stores.food > 0 || m.water < 0.1 && ship.stores.water > 0
            {
                m.job = Job::Free;
            }
        }
        Job::Repair => {
            let bench = ship.boat.count(Room::Workbench) > 0;
            let need = if bench {
                t.repair_steps / 2
            } else {
                t.repair_steps
            } * 100
                / (ship.help.craft + growth::pace(m, Skill::Carpentry) - 100
                    + cooking::helped(m, ship.tick, Perk::Handy))
                .max(1);
            if m.work >= need {
                m.work = 0;
                if ship.stores.wood > 0
                    && let Some(cell) = ship.boat.cell_mut(f, c, r)
                    && cell.leak > 0
                {
                    cell.leak -= 1;
                    ship.stores.wood -= 1;
                    deed = Some(Deed::Repaired);
                }
                if ship.boat.cell(f, c, r).is_none_or(|x| x.leak == 0) || ship.stores.wood == 0 {
                    m.job = Job::Free;
                }
            }
        }
        Job::Harvest => {
            if m.work > 60 {
                if let Some(cell) = ship.boat.cell_mut(f, c, r)
                    && cell.fill >= GROWN
                {
                    cell.fill = 0;
                    // Someone good with plants gets more off one.
                    let more = u32::from(m.skills.level(Skill::Gardening) / 2);
                    let got = ship.stores.add(Good::Food, 3 + more, &ship.caps);
                    deed = Some(Deed::Harvested(got));
                }
                m.job = Job::Free;
            }
        }
        Job::Haul => deed = haul(m, others, ship),
        Job::Ashore => {}
        Job::Stow => {
            if m.work >= 40 {
                m.job = Job::Free;
                deed = Some(Deed::Stowed);
            }
        }
        Job::Chore(c) => deed = chores::work(m, others, ship, c),
        Job::Pastime(p) => deed = chores::pass_time(m, p),
        Job::Build => {
            if let Some(p) = ship.plans.iter_mut().find(|p| p.id == m.site) {
                let pace = ship.help.craft + growth::pace(m, Skill::Carpentry) - 100
                    + growth::company(m, others, ship.bonds)
                    + cooking::helped(m, ship.tick, Perk::Handy);
                p.work += steps_at(ship.tick, pace);
                if (m.work + m.id * 7).is_multiple_of(60) {
                    deed = Some(Deed::Hammered);
                }
                // Done, or a break now and then to see to needs.
                if p.work >= p.need || m.work > 900 {
                    m.job = Job::Free;
                    m.site = 0;
                }
            } else {
                m.job = Job::Free;
                m.site = 0;
            }
        }
        Job::Fish => {
            let full = ship.stores.food >= ship.caps.food && !ship.fish_wanted;
            if m.work > 0 && m.work.is_multiple_of(fish_every) {
                chores::soil(ship.boat, m.cell(), chores::SCALES);
                deed = Some(if ship.stores.add(Good::Food, 1, &ship.caps) > 0 {
                    Deed::Fished
                } else {
                    Deed::LetGo
                });
            }
            // A break now and then, to see to needs; with the larder full,
            // after a fish or two; and the rod goes to a better hand that is free.
            let over =
                m.work.is_multiple_of(fish_every) && growth::better_free(m, others, Skill::Fishing);
            if m.work > fish_every * 4 || (full && m.work > fish_every) || over {
                m.job = Job::Free;
            }
        }
    }
    deed
}

fn job_still_there(boat: &Boat, m: &Member) -> bool {
    let (f, c, r) = m.target;
    let Some(cell) = boat.cell(f, c, r) else {
        return false;
    };
    match m.job {
        Job::Sleep => true,
        Job::Repair => cell.leak > 0,
        Job::Harvest => cell.room == Room::Planter,
        Job::Fish => cell.room == Room::Fishing,
        Job::Cook => cell.room == Room::Stove,
        Job::Chore(_) | Job::Pastime(_) => chores::still_there(cell, m.job),
        _ => true,
    }
}

/// Where the crew sit of an evening: open cells next to a lantern or a stove,
/// those under the open sky first.
pub fn gathering_spots(boat: &Boat) -> Vec<Spot> {
    let mut out: Vec<Spot> = Vec::new();
    for warm in boat
        .cells
        .iter()
        .filter(|c| matches!(c.room, Room::Lantern | Room::Stove))
    {
        for (dc, dr) in [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (-1, 1),
            (1, -1),
            (-1, -1),
        ] {
            let (c, r) = (warm.col + dc, warm.row + dr);
            if let Some(cell) = boat.cell(warm.floor, c, r)
                && cell.room.walkable()
                && !matches!(cell.room, Room::Stairs | Room::Lantern)
                && !out.contains(&(warm.floor, c, r))
            {
                out.push((warm.floor, c, r));
            }
        }
    }
    // Under the open sky first, where they can be seen.
    out.sort_by_key(|&(f, c, r)| boat.cell(f + 1, c, r).is_some());
    out
}

/// The walk to where `m` sits down with their bowl: the nearest free place at
/// a table, by the lantern or the stove, or else on the open deck.
fn to_a_seat(m: &Member, others: &[Member], boat: &Boat) -> Option<Vec<Spot>> {
    let from = m.cell();
    let taken = |s: Spot| {
        others
            .iter()
            .any(|o| o.target == s && matches!(o.job, Job::Dine | Job::Pastime(_) | Job::Fish))
    };
    let seats = cooking::seats(boat);
    let tables = seats
        .iter()
        .copied()
        .filter(|&(f, c, r)| {
            Boat::neighbours(c, r)
                .iter()
                .any(|&(c, r)| boat.cell(f, c, r).is_some_and(|x| x.room == Room::Table))
        })
        .collect::<Vec<_>>();
    // Under the open sky first, where they can be seen.
    let open = |s: Spot| chores::open_sky(boat, s) && !taken(s);
    let deck = |s: Spot| {
        boat.cell(s.0, s.1, s.2)
            .is_some_and(|c| c.room == Room::Deck)
    };
    walk_to(boat, from, |s| tables.contains(&s) && open(s))
        .or_else(|| walk_to(boat, from, |s| tables.contains(&s) && !taken(s)))
        .or_else(|| walk_to(boat, from, |s| seats.contains(&s) && open(s)))
        .or_else(|| walk_to(boat, from, |s| deck(s) && open(s)))
        .or_else(|| walk_to(boat, from, |s| deck(s) && !taken(s)))
}

/// How many of the others are crew, not passengers.
pub fn mates(others: &[Member]) -> usize {
    others.iter().filter(|o| !o.guest).count()
}

/// The cells others have claimed.
fn claimed(others: &[Member], job: Job, s: Spot) -> bool {
    others.iter().any(|o| o.job == job && o.target == s)
}

/// Picks the most pressing job and the walk to it.
fn choose(m: &mut Member, others: &[Member], ship: &mut Ship, t: &CrewTuning) -> Option<Deed> {
    let from = m.cell();
    // Seven times in ten, work someone better has the time for is left to them.
    let roll = ship.rng.u32() % 10;
    let boat = &*ship.boat;
    // Left standing on something that cannot be walked on, a crate or a
    // planter: first climb down onto the nearest open boards.
    if !standable(boat, from)
        && let Some(path) = search(
            boat,
            from,
            |s| s != from && standable(boat, s),
            |b, s| b.cell(s.0, s.1, s.2).is_some(),
        )
    {
        m.job = Job::Wander;
        m.target = path.last().copied().unwrap_or(from);
        m.path = path;
        m.work = 0;
        return None;
    }
    let mut tries: Vec<(Job, Spot)> = Vec::new();
    // Hauling and building go by a route worked out here: (job, plan, path).
    let mut works: Vec<(Job, u32, Spot, Vec<Spot>)> = Vec::new();
    let near = |room: Room| -> Vec<Spot> {
        boat.cells
            .iter()
            .filter(|c| c.room == room)
            .map(|c| (c.floor, c.col, c.row))
            .collect()
    };
    // Before turning in for the night, they top up.
    let bedtime = ship.night && m.rest < 0.99;
    let need = if bedtime { 0.6 } else { 0.35 };
    if m.water < need && ship.stores.water > 0 {
        for s in near(Room::Barrel) {
            tries.push((Job::Drink, s));
        }
        tries.push((Job::Drink, from));
    }
    // A bowl from the pot before anything out of the crates.
    if let Some(p) = ship.pot.as_ref()
        && (cooking::comes(m, p, ship.tick) || (bedtime && m.food < need && p.left > 0))
        && let Some((stove, path)) = cooking::to_stove(boat, from, Some(p.stove))
        && !(m.water < 0.15 && ship.stores.water > 0)
    {
        m.job = Job::Dine;
        m.target = stove;
        m.path = path;
        m.work = 0;
        m.spell = 0;
        m.site = 0;
        return None;
    }
    if m.food < need && ship.stores.food > 0 {
        for s in near(Room::Stove) {
            tries.push((Job::Eat, s));
        }
        tries.push((Job::Eat, from));
    }
    if m.rest < 0.2 || (ship.night && m.rest < 0.99) {
        // A passenger has their own bunk, and the crew the beds.
        for s in near(if m.guest { Room::Bunk } else { Room::Bed }) {
            if !claimed(others, Job::Sleep, s) {
                tries.push((Job::Sleep, s));
            }
        }
        for s in near(Room::Cabin).into_iter().chain(near(Room::Deck)) {
            if !claimed(others, Job::Sleep, s) {
                tries.push((Job::Sleep, s));
            }
        }
    }
    if ship.stores.wood > 0 && !m.guest {
        for c in &boat.cells {
            let s = (c.floor, c.col, c.row);
            if c.leak > 0 && !claimed(others, Job::Repair, s) {
                tries.push((Job::Repair, s));
            }
        }
    }
    // Of an evening the rods are put away for a tune, where there is a
    // lantern, and only one keeps at the building.
    let tune = ship.evening && !others.is_empty() && !gathering_spots(boat).is_empty();
    let one_building = others
        .iter()
        .any(|o| matches!(o.job, Job::Haul | Job::Build));
    // Pieces marked out: put up one whose goods are all there, or carry what
    // another still lacks, the one marked out first first.
    if !m.guest && m.rest >= 0.2 && !(ship.night && m.rest < 0.99) && !(tune && one_building) {
        for p in ship.plans.iter().filter(|p| ship.ready.contains(&p.id)) {
            if p.all_there() {
                let builders = others
                    .iter()
                    .filter(|o| o.job == Job::Build && o.site == p.id)
                    .count();
                if builders < 2
                    && let Some(path) = walk_to_site(boat, from, p.spot())
                {
                    let at = path.last().copied().unwrap_or(from);
                    works.push((Job::Build, p.id, at, path));
                }
                continue;
            }
            if total(&wanted(p, others, ship.carry)) == 0
                || total(&take_for(
                    p,
                    others,
                    &minus(ship.stores, &ship.keep),
                    ship.carry,
                )) == 0
            {
                continue;
            }
            if let Some((stand, path)) = to_crates(boat, from)
                && walk_over(boat, stand, crate::plans::access(p.spot())).is_some()
            {
                works.push((Job::Haul, p.id, stand, path));
            }
        }
    }
    // A ripe planter keeps till the stores have room for what it gives.
    let room_for_food = ship.stores.food < ship.caps.food;
    for c in &boat.cells {
        let s = (c.floor, c.col, c.row);
        if room_for_food
            && !m.guest
            && c.room == Room::Planter
            && c.fill >= GROWN
            && !claimed(others, Job::Harvest, s)
        {
            tries.push((Job::Harvest, s));
        }
    }
    // With the larder full one of them may still sit at a rod of an
    // afternoon for the quiet of it, and let what bites go back.
    let leisure =
        (ship.afternoon || ship.fish_wanted) && !others.iter().any(|o| o.job == Job::Fish);
    if (ship.stores.food < ship.caps.food || leisure) && !tune && !m.guest {
        for s in near(Room::Fishing) {
            if !claimed(others, Job::Fish, s) {
                tries.push((Job::Fish, s));
            }
        }
    }
    // Needs and leaks come first, then the building, then the planters and rods.
    let urgent = tries
        .iter()
        .take_while(|(j, _)| matches!(j, Job::Drink | Job::Eat | Job::Sleep | Job::Repair))
        .count();
    let mut rest = tries.split_off(urgent);
    if let Some(deed) = take_first(m, boat, from, tries) {
        return deed;
    }
    // Then a meal for everyone, at its hours, by whoever is best at it.
    let leave = |s: Skill| roll < 7 && growth::better_free(m, others, s);
    if ship.cook.is_some()
        && !m.guest
        && m.rest >= 0.2
        && !others.iter().any(|o| o.job == Job::Cook)
        && (growth::is_the_one(m, others, Skill::Cooking)
            || !growth::better_free(m, others, Skill::Cooking))
        && let Some((stove, path)) = cooking::to_stove(boat, from, None)
    {
        m.job = Job::Cook;
        m.target = stove;
        m.path = path;
        m.work = 0;
        m.site = 0;
        return None;
    }
    // What someone better at it has the time for is mostly left to them.
    // With three or more aboard, nobody at the rods and the food under two
    // thirds of its room, one goes fishing before the building: the boat is
    // never all hammering.
    let leave_rod = leave(Skill::Fishing);
    let leave_work = leave(Skill::Carpentry);
    let leave_planters = leave(Skill::Gardening);
    let keep_rod = mates(others) >= 2
        && !leave_rod
        && ship.stores.food * 3 < ship.caps.food * 2
        && !others.iter().any(|o| o.job == Job::Fish)
        && m.rest >= 0.2
        && !ship.night;
    if keep_rod {
        let (fish, other): (Vec<_>, Vec<_>) = rest.into_iter().partition(|(j, _)| *j == Job::Fish);
        if let Some(deed) = take_first(m, boat, from, fish) {
            return deed;
        }
        rest = other;
    }
    if !leave_work && let Some((job, site, target, path)) = works.into_iter().next() {
        m.job = job;
        m.site = site;
        m.target = target;
        m.path = path;
        m.work = 0;
        return None;
    }
    let (rods, planters): (Vec<_>, Vec<_>) = rest.into_iter().partition(|(j, _)| *j == Job::Fish);
    if !leave_planters && let Some(deed) = take_first(m, boat, from, planters) {
        return deed;
    }
    // Chores come before the rods, but one keeps at them while there is room for
    // food, or of an afternoon; alone aboard, only till it is three quarters full.
    let first_rod = !leave_rod
        && (!others.iter().any(|o| o.job == Job::Fish)
            || growth::is_the_one(m, others, Skill::Fishing))
        && (leisure || mates(others) > 0 || ship.stores.food * 4 < ship.caps.food * 3);
    if first_rod && let Some(deed) = take_first(m, boat, from, rods.clone()) {
        return deed;
    }
    if !tune && !ship.night && chores::join_cards(m, others, ship) {
        return None;
    }
    if !tune && !ship.night && !m.guest && chores::take_chore(m, others, ship) {
        return None;
    }
    let boat = &*ship.boat;
    if let Some(deed) = take_first(m, boat, from, rods) {
        return deed;
    }
    // Of an evening, with others aboard, they sit by a lantern or the stove.
    if ship.evening && !others.is_empty() {
        let mut spots = ship.tree.to_vec();
        spots.extend(gathering_spots(boat));
        let first = !others.iter().any(|o| o.job == Job::Gather);
        let free = spots
            .iter()
            .copied()
            .find(|&s| !claimed(others, Job::Gather, s))
            .or_else(|| spots.get(m.id as usize % spots.len().max(1)).copied());
        if let Some(pick) = free
            && let Some(path) = walk_to(boat, from, |s| s == pick)
        {
            m.job = Job::Gather;
            m.target = pick;
            m.path = path;
            m.work = 0;
            return first.then_some(Deed::StruckUp);
        }
    }
    // Nothing to do: something to pass the time.
    if !ship.night && chores::take_pastime(m, others, ship) {
        return None;
    }
    let boat = &*ship.boat;
    // Or walk somewhere and look at the river.
    let open: Vec<Spot> = boat
        .cells
        .iter()
        .filter(|c| c.room.walkable())
        .map(|c| (c.floor, c.col, c.row))
        .collect();
    if !open.is_empty() {
        let pick = open[ship.rng.index(open.len())];
        if let Some(path) = walk_to(boat, from, |s| s == pick) {
            m.job = Job::Wander;
            m.target = pick;
            m.path = path;
            m.work = 0;
        }
    }
    let _ = t;
    None
}

/// Takes the first of the jobs that can be walked to. `Some` with the deed
/// to tell once one is taken.
fn take_first(
    m: &mut Member,
    boat: &Boat,
    from: Spot,
    tries: Vec<(Job, Spot)>,
) -> Option<Option<Deed>> {
    for (job, target) in tries {
        let path = if target == from && matches!(job, Job::Drink | Job::Eat) {
            Some(Vec::new())
        } else {
            walk_to(boat, from, use_from(boat, target))
        };
        if let Some(path) = path {
            m.job = job;
            m.target = target;
            m.path = path;
            m.work = 0;
            m.site = 0;
            if job == Job::Sleep {
                return Some(Some(Deed::WentToBed));
            }
            if (job == Job::Eat || job == Job::Drink) && m.food.min(m.water) < 0.15 {
                return Some(Some(Deed::Hungry {
                    food: m.food < 0.15,
                    water: m.water < 0.15,
                }));
            }
            return Some(None);
        }
    }
    None
}

/// The walk to the crates, the stockpile, and the cell it ends on; with no
/// crate aboard the goods come from where they stand.
fn to_crates(boat: &Boat, from: Spot) -> Option<(Spot, Vec<Spot>)> {
    let crates: Vec<Spot> = boat
        .cells
        .iter()
        .filter(|c| c.room.stows())
        .map(|c| (c.floor, c.col, c.row))
        .collect();
    if crates.is_empty() {
        return Some((from, Vec::new()));
    }
    let path = walk_over(boat, from, |s| {
        crates
            .iter()
            .any(|&t| t.0 == s.0 && Boat::neighbours(t.1, t.2).contains(&(s.1, s.2)))
    })?;
    Some((path.last().copied().unwrap_or(from), path))
}

/// What a plan still lacks that nobody is carrying or on the way to fetch.
fn wanted(p: &Plan, others: &[Member], carry: u32) -> Stores {
    let mut left = p.owed();
    for o in others
        .iter()
        .filter(|o| o.job == Job::Haul && o.site == p.id)
    {
        // On the way to the crates: count a full load as spoken for.
        let mut load = if total(&o.carry) > 0 {
            o.carry
        } else {
            take_from(&left, &left, carry)
        };
        for g in Good::ALL {
            let n = load.get(g).min(left.get(g));
            *left.get_mut(g) -= n;
            *load.get_mut(g) -= n;
        }
    }
    left
}

/// Up to `carry` goods of what is `wanted`, of what `stores` hold, kind by kind.
fn take_from(wanted: &Stores, stores: &Stores, carry: u32) -> Stores {
    let mut out = Stores::default();
    let mut room = carry.max(1);
    for g in Good::ALL {
        let n = wanted.get(g).min(stores.get(g)).min(room);
        *out.get_mut(g) = n;
        room -= n;
    }
    out
}

/// The load one more trip would bring to `p` from these stores.
fn take_for(p: &Plan, others: &[Member], stores: &Stores, carry: u32) -> Stores {
    take_from(&wanted(p, others, carry), stores, carry)
}

/// Gives back what a member carries to the stores, within the caps.
fn put_back(m: &mut Member, ship: &mut Ship) {
    if total(&m.carry) > 0 {
        for g in Good::ALL {
            ship.stores.add(g, m.carry.get(g), &ship.caps);
        }
        m.carry = Stores::default();
    }
    if !matches!(m.job, Job::Haul | Job::Build) {
        m.site = 0;
    }
}

/// A hauler at the end of a walk: at the crates they pick up a load and set
/// off for the piece; at the piece they set it down, and start work on it if
/// that was the last of its goods.
fn haul(m: &mut Member, others: &[Member], ship: &mut Ship) -> Option<Deed> {
    let Some(i) = ship.plans.iter().position(|p| p.id == m.site) else {
        m.job = Job::Free;
        return None;
    };
    let site = ship.plans[i].spot();
    if total(&m.carry) == 0 {
        if m.work < 30 {
            return None;
        }
        let load = take_for(
            &ship.plans[i],
            others,
            &minus(ship.stores, &ship.keep),
            ship.carry,
        );
        let path = walk_to_site(ship.boat, m.cell(), site);
        let Some(path) = path.filter(|_| total(&load) > 0) else {
            m.job = Job::Free;
            m.site = 0;
            return None;
        };
        ship.stores.take(&load);
        m.carry = load;
        m.target = path.last().copied().unwrap_or(m.cell());
        m.path = path;
        m.work = 0;
        return None;
    }
    if m.work < 20 {
        return None;
    }
    let p = &mut ship.plans[i];
    let owed = p.owed();
    for g in Good::ALL {
        let n = m.carry.get(g).min(owed.get(g));
        *p.brought.get_mut(g) += n;
        *m.carry.get_mut(g) -= n;
    }
    let all_there = p.all_there();
    let id = p.id;
    // Whatever was more than it needed goes back in the stores.
    put_back(m, ship);
    m.work = 0;
    let builders = others
        .iter()
        .filter(|o| o.job == Job::Build && o.site == id)
        .count();
    if all_there && builders < 2 {
        m.job = Job::Build;
    } else {
        m.job = Job::Free;
        m.site = 0;
    }
    Some(Deed::Delivered)
}

/// A new member standing on the boat's first open cell.
pub fn new_member(id: u32, name: u8, look: u32, boat: &Boat) -> Member {
    let spot = boat
        .cells
        .iter()
        .filter(|c| c.floor == 0 && c.room.walkable())
        .map(|c| (c.col, c.row))
        .next()
        .unwrap_or((boat.cells[0].col, boat.cells[0].row));
    Member {
        id,
        name,
        look,
        floor: 0,
        at: vec2(spot.0 as f32 + 0.5, spot.1 as f32 + 0.5),
        path: Vec::new(),
        job: Job::Free,
        target: (0, spot.0, spot.1),
        work: 0,
        food: 0.9,
        water: 0.9,
        rest: 0.9,
        joined: 0,
        carry: Stores::default(),
        site: 0,
        land: None,
        trip: Trip::Off,
        spell: 0,
        last: None,
        guest: false,
        skills: Skills::default(),
        fed: None,
        pot: 0,
        knack: None,
        glad: 0,
    }
}

/// Keeps everyone on a cell that is still there after a build or a clear.
pub fn settle(m: &mut Member, boat: &Boat) {
    if m.land.is_some() {
        return;
    }
    let (f, col, row) = m.cell();
    if boat.cell(f, col, row).is_none() {
        off_the_boat(m, boat);
    }
}

/// Moves someone off a cell a piece just went up on, a step aside onto open
/// boards of the same floor.
pub fn step_aside(m: &mut Member, boat: &Boat) {
    if m.land.is_some() {
        return;
    }
    let (f, col, row) = m.cell();
    let Some(cell) = boat.cell(f, col, row) else {
        return off_the_boat(m, boat);
    };
    if cell.room.walkable() {
        return;
    }
    // A piece went up where they stood: a step aside onto open boards, on
    // the same floor, if there are any.
    let near = boat
        .cells
        .iter()
        .filter(|c| c.floor == f && c.room.walkable())
        .min_by_key(|c| (c.col - col).abs() + (c.row - row).abs());
    if let Some(c) = near {
        m.at = vec2(c.col as f32 + 0.5, c.row as f32 + 0.5);
        m.path.clear();
        if m.job != Job::Sleep {
            m.job = Job::Free;
        }
        return;
    }
    off_the_boat(m, boat);
}

/// Puts someone whose cell has gone on the deck's first open cell.
fn off_the_boat(m: &mut Member, boat: &Boat) {
    if let Some(c) = boat
        .cells
        .iter()
        .find(|c| c.floor == 0 && c.room.walkable())
    {
        m.floor = 0;
        m.at = vec2(c.col as f32 + 0.5, c.row as f32 + 0.5);
        m.path.clear();
        m.job = Job::Free;
    }
}
