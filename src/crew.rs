//! The crew: people who live on the boat and look after it by themselves. Each
//! has food, water and rest; when free they pick the most pressing job, walk to
//! it over the deck and the stairs, and do it.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::boat::{Boat, CELL, FLOORS, GRID_H, GRID_W, Room};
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
}

impl Job {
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
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Member {
    pub id: u32,
    /// An index into `NAMES`.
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
}

impl Member {
    pub fn name(&self) -> &'static str {
        NAMES[self.name as usize % NAMES.len()]
    }

    pub fn cell(&self) -> Spot {
        (
            self.floor,
            self.at.x.floor() as i32,
            self.at.y.floor() as i32,
        )
    }

    /// Their world position, on their floor as drawn.
    pub fn world(&self, boat: &Boat) -> Vec2 {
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
            if on_grid(n) && !seen[index(n)] && standable(boat, n) {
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
}

/// What a member did this step that the log would tell.
pub enum Deed {
    Fished,
    Repaired,
    Harvested,
    WentToBed,
    WokeUp,
    /// Off to eat or drink with little left in them: which of the two is low.
    Hungry {
        food: bool,
        water: bool,
    },
    /// The first of the evening to sit down by the lantern.
    StruckUp,
}

/// Steps one member.
pub fn step(m: &mut Member, others: &[Member], ship: &mut Ship, t: &CrewTuning) -> Option<Deed> {
    let day = ship.day_len.max(1) as f32;
    // Asleep, hunger and thirst come on at a third of the rate.
    let slow = if m.job == Job::Sleep && m.arrived() {
        3.0
    } else {
        1.0
    };
    m.food = (m.food - 1.0 / (slow * t.food_days * day)).max(0.0);
    m.water = (m.water - 1.0 / (slow * t.water_days * day)).max(0.0);
    if m.job == Job::Sleep && m.arrived() {
        let in_bed = ship
            .boat
            .cell(m.floor, m.at.x.floor() as i32, m.at.y.floor() as i32)
            .map(|c| c.room);
        let gain = match in_bed {
            Some(Room::Bed) => 1.0,
            Some(Room::Cabin) => 0.8,
            _ => 0.5,
        };
        m.rest = (m.rest + gain / (t.sleep_days * day)).min(1.0);
    } else {
        // A tune by the lantern is nearly as good as a sit down.
        let ease = if m.job == Job::Gather && m.arrived() {
            3.0
        } else {
            1.0
        };
        m.rest = (m.rest - 1.0 / (ease * t.awake_days * day)).max(0.0);
    }

    // A job whose cell has gone (cleared, built over) is dropped.
    if m.job != Job::Free && m.job != Job::Wander && !job_still_there(ship.boat, m) {
        m.job = Job::Free;
        m.path.clear();
    }
    // At nightfall, idle work stops so they can turn in.
    if ship.night && matches!(m.job, Job::Wander | Job::Fish | Job::Gather) && m.rest < 0.99 {
        m.job = Job::Free;
        m.path.clear();
    }
    // Of an evening, idle work stops for a tune where there is a lantern.
    if ship.evening
        && matches!(m.job, Job::Wander | Job::Fish)
        && !others.is_empty()
        && !gathering_spots(ship.boat).is_empty()
    {
        m.job = Job::Free;
        m.path.clear();
    }
    let mut deed = None;
    if m.job == Job::Free {
        deed = choose(m, others, ship, t);
    }
    // Walk.
    if let Some(&next) = m.path.first() {
        let tired = if m.food <= 0.0 || m.water <= 0.0 {
            0.5
        } else {
            1.0
        };
        let speed = t.walk * tired / 60.0;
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
            if m.work > 900 || !ship.evening {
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
            let stove = ship.boat.count(Room::Stove) > 0;
            if m.work > 90 {
                if ship.stores.food > 0 {
                    ship.stores.food -= 1;
                    m.food = (m.food + if stove { 0.75 } else { 0.55 }).min(1.0);
                }
                m.job = Job::Free;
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
            };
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
                    ship.stores.add(Good::Food, 3, &ship.caps);
                    deed = Some(Deed::Harvested);
                }
                m.job = Job::Free;
            }
        }
        Job::Fish => {
            if m.work.is_multiple_of(t.fish_every.max(1))
                && ship.stores.add(Good::Food, 1, &ship.caps) > 0
            {
                deed = Some(Deed::Fished);
            }
            // A break now and then, to see to needs.
            if m.work > t.fish_every * 4 || ship.stores.food >= ship.caps.food {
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

/// The cells others have claimed.
fn claimed(others: &[Member], job: Job, s: Spot) -> bool {
    others.iter().any(|o| o.job == job && o.target == s)
}

/// Picks the most pressing job and the walk to it.
fn choose(m: &mut Member, others: &[Member], ship: &mut Ship, t: &CrewTuning) -> Option<Deed> {
    let from = m.cell();
    let boat = &*ship.boat;
    let mut tries: Vec<(Job, Spot)> = Vec::new();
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
    if m.food < need && ship.stores.food > 0 {
        for s in near(Room::Stove) {
            tries.push((Job::Eat, s));
        }
        tries.push((Job::Eat, from));
    }
    if m.rest < 0.2 || (ship.night && m.rest < 0.99) {
        for s in near(Room::Bed) {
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
    if ship.stores.wood > 0 {
        for c in &boat.cells {
            let s = (c.floor, c.col, c.row);
            if c.leak > 0 && !claimed(others, Job::Repair, s) {
                tries.push((Job::Repair, s));
            }
        }
    }
    // A ripe planter keeps till the stores have room for what it gives.
    let room_for_food = ship.stores.food < ship.caps.food;
    for c in &boat.cells {
        let s = (c.floor, c.col, c.row);
        if room_for_food
            && c.room == Room::Planter
            && c.fill >= GROWN
            && !claimed(others, Job::Harvest, s)
        {
            tries.push((Job::Harvest, s));
        }
    }
    // Of an evening the rods are put away for a tune, where there is a lantern.
    let tune = ship.evening && !others.is_empty() && !gathering_spots(boat).is_empty();
    if ship.stores.food < ship.caps.food && !tune {
        for s in near(Room::Fishing) {
            if !claimed(others, Job::Fish, s) {
                tries.push((Job::Fish, s));
            }
        }
    }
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
            if job == Job::Sleep {
                return Some(Deed::WentToBed);
            }
            if (job == Job::Eat || job == Job::Drink) && m.food.min(m.water) < 0.15 {
                return Some(Deed::Hungry {
                    food: m.food < 0.15,
                    water: m.water < 0.15,
                });
            }
            return None;
        }
    }
    // Of an evening, with others aboard, they sit by a lantern or the stove.
    if ship.evening && !others.is_empty() {
        let spots = gathering_spots(boat);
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
    // Nothing to do: walk somewhere and look at the river.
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
    }
}

/// Keeps everyone on a cell that is still there after a build or a clear.
pub fn settle(m: &mut Member, boat: &Boat) {
    if boat.has(m.floor, m.at.x.floor() as i32, m.at.y.floor() as i32) {
        return;
    }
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
