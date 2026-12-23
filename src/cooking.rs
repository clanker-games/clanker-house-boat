//! Cooking: fish, berries and what the planters grow become a meal, twice a
//! day. Whoever is best at the stove cooks a potful, everyone comes for a bowl
//! and sits down with it, and each dish does those who eat it a little good
//! for half a day. Three dishes are known from the start; the rest are bought
//! in the towns or shown by a cook who rides along.
//!
//! What is cooked comes out of the food in the stores, a portion each, so a
//! meal feeds a little better than eating as they come and never costs more.
//! With no stove, no cook or an empty larder they eat plain, as ever.

use serde::{Deserialize, Serialize};

use crate::boat::{Boat, Room};
use crate::crew::{self, Job, Member, Spot};
use crate::growth::{Skill, pace};
use crate::river::{hash, hash3};
use crate::stores::Good;
use crate::{Event, World};

/// What the food aboard is: how much of it each kind makes up. The rest is
/// plain: flour, eggs, tins, whatever came in a barrel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Fish,
    Fruit,
    Greens,
    Plain,
}

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Fish, Kind::Fruit, Kind::Greens, Kind::Plain];

    pub fn name(self) -> &'static str {
        match self {
            Kind::Fish => "fish",
            Kind::Fruit => "berries",
            Kind::Greens => "greens",
            Kind::Plain => "dry goods",
        }
    }
}

/// The good a dish does whoever eats it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Perk {
    /// They walk faster.
    Brisk,
    /// They build and mend faster.
    Handy,
    /// The fish bite sooner for them.
    Keen,
    /// They tire more slowly.
    Rested,
    /// They stay full longer.
    Hearty,
    /// They learn and make friends faster.
    Merry,
    /// A little of all of it.
    Feast,
}

impl Perk {
    pub fn does(self) -> &'static str {
        match self {
            Perk::Brisk => "walk faster",
            Perk::Handy => "build and mend faster",
            Perk::Keen => "fish bite sooner",
            Perk::Rested => "tire more slowly",
            Perk::Hearty => "stay full longer",
            Perk::Merry => "learn and befriend faster",
            Perk::Feast => "a little of everything",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Perk::Brisk => "brisk",
            Perk::Handy => "handy",
            Perk::Keen => "keen",
            Perk::Rested => "rested",
            Perk::Hearty => "hearty",
            Perk::Merry => "merry",
            Perk::Feast => "feasted",
        }
    }
}

/// Something to cook.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Dish {
    /// Whatever there is, in one pot.
    Stew,
    FriedFish,
    Porridge,
    Soup,
    Chowder,
    Pie,
    FishCakes,
    Smoked,
    Salad,
    Pasties,
    JamRoll,
    RiverFeast,
}

impl Dish {
    pub const ALL: [Dish; 12] = [
        Dish::Stew,
        Dish::FriedFish,
        Dish::Porridge,
        Dish::Soup,
        Dish::Chowder,
        Dish::Pie,
        Dish::FishCakes,
        Dish::Smoked,
        Dish::Salad,
        Dish::Pasties,
        Dish::JamRoll,
        Dish::RiverFeast,
    ];

    /// The first ones, that any crew knows.
    pub const PLAIN: usize = 4;

    /// The ones to be learned.
    pub fn learned() -> &'static [Dish] {
        &Dish::ALL[Dish::PLAIN..]
    }

    pub fn name(self) -> &'static str {
        match self {
            Dish::Stew => "ship's stew",
            Dish::FriedFish => "fried fish",
            Dish::Porridge => "berry porridge",
            Dish::Soup => "garden soup",
            Dish::Chowder => "fish chowder",
            Dish::Pie => "berry pie",
            Dish::FishCakes => "fish cakes",
            Dish::Smoked => "smoked trout",
            Dish::Salad => "summer salad",
            Dish::Pasties => "garden pasties",
            Dish::JamRoll => "jam roll",
            Dish::RiverFeast => "river feast",
        }
    }

    /// Its parts, in the order of `Kind::ALL`.
    pub fn parts(self) -> [u32; 4] {
        match self {
            Dish::Stew => [0, 0, 0, 0],
            Dish::FriedFish => [2, 0, 0, 0],
            Dish::Porridge => [0, 1, 0, 1],
            Dish::Soup => [0, 0, 2, 0],
            Dish::Chowder => [1, 0, 1, 0],
            Dish::Pie => [0, 2, 0, 1],
            Dish::FishCakes => [1, 0, 0, 1],
            Dish::Smoked => [3, 0, 0, 0],
            Dish::Salad => [0, 1, 1, 0],
            Dish::Pasties => [0, 0, 1, 1],
            Dish::JamRoll => [0, 3, 0, 0],
            Dish::RiverFeast => [1, 1, 1, 0],
        }
    }

    /// What it does for those who eat it; a stew only fills them.
    pub fn perk(self) -> Option<Perk> {
        Some(match self {
            Dish::Stew => return None,
            Dish::FriedFish => Perk::Hearty,
            Dish::Porridge | Dish::Salad => Perk::Brisk,
            Dish::Soup => Perk::Rested,
            Dish::Chowder | Dish::Smoked => Perk::Keen,
            Dish::Pie | Dish::JamRoll => Perk::Merry,
            Dish::FishCakes | Dish::Pasties => Perk::Handy,
            Dish::RiverFeast => Perk::Feast,
        })
    }

    /// Hours of the clock the good of it lasts: longer for a dish that was
    /// learned.
    pub fn hours(self) -> u32 {
        if (self as usize) < Dish::PLAIN { 8 } else { 12 }
    }

    /// What its recipe costs in a town.
    pub fn price(self) -> u32 {
        match self {
            Dish::RiverFeast => 220,
            Dish::Smoked | Dish::JamRoll | Dish::Pasties => 120,
            _ => 80,
        }
    }
}

/// A potful, on the stove.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pot {
    /// Which potful of the voyage it is, so nobody comes twice.
    pub n: u32,
    pub dish: Dish,
    /// Bowls left in it.
    pub left: u32,
    /// The step it was done.
    pub at: u64,
    /// The stove it stands on.
    pub stove: Spot,
    /// How well it was cooked: the cook's level.
    pub skill: u8,
}

/// Steps after it is done that everyone comes for a bowl; after that, only
/// whoever is hungry.
pub const CALL: u64 = 2_400;
/// Steps a potful takes to cook, for a beginner.
pub const COOKS: u32 = 600;
/// Steps to fill a bowl, and to eat it.
pub const FILLS: u32 = 30;
pub const EATS: u32 = 270;
/// What a bowl does for hunger; a plain bite does 0.55 to 0.75.
pub const BOWL: f32 = 0.8;
/// Steps between one meal and the next.
const BETWEEN: u64 = 4_200;

/// What the boat keeps of its cooking.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Kitchen {
    /// How much of the food is of each kind, in the order of `Kind::ALL`.
    #[serde(default)]
    pub larder: [u32; 4],
    /// Recipes learned, past the ones any crew knows.
    #[serde(default)]
    pub known: Vec<Dish>,
    #[serde(default)]
    pub pot: Option<Pot>,
    /// Potfuls so far.
    #[serde(default)]
    pub pots: u32,
    /// How many of each dish, in the order of `Dish::ALL`.
    #[serde(default)]
    pub made: Vec<u32>,
    /// What the player asked for next.
    #[serde(default)]
    pub asked: Option<Dish>,
    /// What the last two meals were, so the next is something else.
    #[serde(default)]
    pub lately: Vec<Dish>,
    /// The line the page points at.
    #[serde(default)]
    pub pick: u8,
    /// One past the last town a recipe was bought in, and the last cook who
    /// showed one.
    #[serde(default)]
    pub taught: u32,
}

impl Kitchen {
    pub fn knows(&self, d: Dish) -> bool {
        (d as usize) < Dish::PLAIN || self.known.contains(&d)
    }

    pub fn made(&self, d: Dish) -> u32 {
        self.made.get(d as usize).copied().unwrap_or(0)
    }

    /// How much of the food aboard is of a kind.
    pub fn of(&self, k: Kind) -> u32 {
        self.larder[k as usize]
    }

    /// Puts `n` of a kind just added to the stores down as what it is.
    pub fn note(&mut self, k: Kind, n: u32) {
        self.larder[k as usize] += n;
    }

    /// Food eaten as it comes, sold or lost goes off whatever there is most of;
    /// food nobody noted is dry goods.
    fn settle(&mut self, food: u32) {
        let had: u32 = self.larder.iter().sum();
        if had < food {
            self.larder[Kind::Plain as usize] += food - had;
        }
        for _ in food..had {
            let most = (0..4).max_by_key(|&k| self.larder[k]).unwrap_or(0);
            self.larder[most] = self.larder[most].saturating_sub(1);
        }
    }

    /// Whether the larder is short of fresh fish for the pot, however full it
    /// is of the rest.
    pub fn wants_fish(&self, bowls: u32) -> bool {
        self.of(Kind::Fish) < bowls && self.of(Kind::Plain) + self.of(Kind::Greens) > bowls
    }

    /// Whether the larder is out of berries, with plenty else in it.
    pub fn wants_fruit(&self) -> bool {
        self.of(Kind::Fruit) < 3 && self.of(Kind::Plain) + self.of(Kind::Greens) >= 12
    }

    /// Whether a full larder can still take berries: they are few, and there is
    /// plainer food to make way.
    pub fn takes_fruit(&self) -> bool {
        self.of(Kind::Fruit) < 10 && self.of(Kind::Plain) + self.of(Kind::Greens) > 0
    }

    /// Berries brought aboard with no room left take the place of dry goods and
    /// greens. Returns how many did.
    pub fn swap_in_fruit(&mut self, n: u32) -> u32 {
        for done in 0..n {
            let most = [Kind::Greens as usize, Kind::Plain as usize]
                .into_iter()
                .max_by_key(|&k| self.larder[k])
                .filter(|&k| self.larder[k] > 0);
            let Some(most) = most else { return done };
            self.larder[most] -= 1;
            self.larder[Kind::Fruit as usize] += 1;
        }
        n
    }

    /// A fish caught with no room left takes the place of something there is
    /// more of, if the pot wants fish. Returns whether it did.
    pub fn swap_in_a_fish(&mut self, bowls: u32) -> bool {
        if !self.wants_fish(bowls) {
            return false;
        }
        let most = (1..4).max_by_key(|&k| self.larder[k]).unwrap_or(3);
        self.larder[most] = self.larder[most].saturating_sub(1);
        self.larder[Kind::Fish as usize] += 1;
        true
    }
}

/// How much of each kind `bowls` of a dish take.
pub fn needs(d: Dish, bowls: u32) -> [u32; 4] {
    let parts = d.parts();
    let all: u32 = parts.iter().sum();
    if all == 0 {
        return [0; 4];
    }
    parts.map(|p| (bowls * p).div_ceil(all))
}

/// Whether there is what `bowls` of a dish take.
pub fn can_cook(w: &World, d: Dish, bowls: u32) -> bool {
    w.stores.food >= bowls
        && Kind::ALL
            .iter()
            .zip(needs(d, bowls))
            .all(|(&k, n)| w.kitchen.of(k) >= n)
}

/// How many a potful feeds: everyone aboard, as far as the stoves go.
pub fn bowls(w: &World) -> u32 {
    let feeds = crate::pairs::fed(&w.boat);
    w.aboard().count().min(feeds) as u32
}

/// What would be cooked now: what the player asked for if it can be, else a
/// dish not had lately, else a stew.
pub fn pick(w: &World) -> Dish {
    let n = bowls(w);
    let k = &w.kitchen;
    if let Some(d) = k.asked
        && k.knows(d)
        && can_cook(w, d, n)
    {
        return d;
    }
    let can: Vec<Dish> = Dish::ALL[1..]
        .iter()
        .copied()
        .filter(|&d| k.knows(d) && can_cook(w, d, n))
        .collect();
    can.iter()
        .copied()
        .filter(|d| !k.lately.contains(d))
        .chain(can.iter().copied())
        // The one made least so far, and of those the later in the book.
        .enumerate()
        .min_by_key(|&(i, d)| {
            let fresh = !k.lately.contains(&d);
            (!fresh, k.made(d), usize::MAX - i)
        })
        .map_or(Dish::Stew, |(_, d)| d)
}

/// Whether it is time to cook, and what: of a morning and before the tune,
/// with food enough for everyone and no potful on the stove from just now.
pub fn wanted(w: &World) -> Option<Dish> {
    let hour = w.clock().1;
    let time = (6.0..9.0).contains(&hour) || (16.5..18.5).contains(&hour);
    let n = bowls(w);
    // A potful begun is seen through.
    let time = time
        || w.crew
            .iter()
            .any(|m| m.job == Job::Cook && m.path.is_empty());
    let fresh = w
        .kitchen
        .pot
        .is_some_and(|p| w.tick < p.at + BETWEEN || (p.left > 0 && w.tick < p.at + CALL));
    if !time || fresh || n == 0 || w.stores.food < n {
        return None;
    }
    Some(pick(w))
}

/// The good a dish still does `m`, in hundredths, for work the perk is about.
pub fn helped(m: &Member, tick: u64, p: Perk) -> u32 {
    match m.fed {
        Some((had, until)) if tick < until => {
            if had == p {
                20
            } else if had == Perk::Feast {
                10
            } else {
                0
            }
        }
        _ => 0,
    }
}

/// Where to sit down with a bowl: by a table, then a lantern or the stove,
/// then anywhere on the open deck.
pub fn seats(boat: &Boat) -> Vec<Spot> {
    let mut out: Vec<Spot> = Vec::new();
    for t in boat.cells.iter().filter(|c| c.room == Room::Table) {
        for (c, r) in Boat::neighbours(t.col, t.row) {
            let s = (t.floor, c, r);
            if boat
                .cell(s.0, s.1, s.2)
                .is_some_and(|c| matches!(c.room, Room::Deck | Room::Cabin))
                && !out.contains(&s)
            {
                out.push(s);
            }
        }
    }
    for s in crew::gathering_spots(boat) {
        if !out.contains(&s) {
            out.push(s);
        }
    }
    out
}

/// A potful is done: `who` stirred it.
pub fn served(w: &mut World, who: u32, dish: Dish, stove: Spot, events: &mut Vec<Event>) {
    let Some(m) = w.crew.iter().find(|m| m.id == who) else {
        return;
    };
    let (name, skill) = (m.name(), m.skills.level(Skill::Cooking));
    // The food may have gone while it cooked: a stew of what is left.
    let mut n = bowls(w);
    let dish = if can_cook(w, dish, n) {
        dish
    } else {
        Dish::Stew
    };
    n = n.min(w.stores.food);
    if n == 0 {
        return;
    }
    // Last time's leftovers go back in the larder.
    if let Some(old) = w.kitchen.pot.take() {
        put_by(w, old.left);
    }
    for (k, take) in Kind::ALL.into_iter().zip(needs(dish, n)) {
        let had = &mut w.kitchen.larder[k as usize];
        *had = had.saturating_sub(take);
    }
    w.stores.food = w.stores.food.saturating_sub(n);
    let food = w.stores.food;
    let k = &mut w.kitchen;
    k.settle(food);
    k.pots += 1;
    if k.made.len() < Dish::ALL.len() {
        k.made.resize(Dish::ALL.len(), 0);
    }
    k.made[dish as usize] += 1;
    k.lately.insert(0, dish);
    k.lately.truncate(2);
    if k.asked == Some(dish) {
        k.asked = None;
    }
    // A good cook makes it go further.
    let more = u32::from(skill / 2);
    k.pot = Some(Pot {
        n: k.pots,
        dish,
        left: n + more,
        at: w.tick,
        stove,
        skill,
    });
    events.push(Event::Cooked { who, dish });
    let meal = if w.clock().1 < 12.0 {
        "breakfast"
    } else {
        "supper"
    };
    w.say(match dish.perk() {
        // What it does is told the first few times; after that they know.
        Some(p) if w.kitchen.made(dish) <= 3 => format!(
            "{name} calls {meal}: {}. Those who eat {}.",
            dish.name(),
            good(p)
        ),
        _ => format!("{name} calls {meal}: {}.", dish.name()),
    });
    shown_by_a_cook(w, events);
}

/// What a perk does, after "those who eat".
fn good(p: Perk) -> &'static str {
    match p {
        Perk::Brisk => "walk faster",
        Perk::Handy => "build and mend faster",
        Perk::Keen => "have more luck with the fish",
        Perk::Rested => "tire more slowly",
        Perk::Hearty => "stay full longer",
        Perk::Merry => "learn faster and make friends",
        Perk::Feast => "do everything a little better",
    }
}

/// Bowls nobody wanted go back in the stores.
fn put_by(w: &mut World, n: u32) {
    let caps = crate::stores::caps(&w.boat);
    w.stores.add(Good::Food, n, &caps);
}

/// Learns a dish, if it was not known. Returns whether it is new.
pub fn learn(w: &mut World, d: Dish) -> bool {
    if w.kitchen.knows(d) {
        return false;
    }
    w.kitchen.known.push(d);
    true
}

/// A dish nobody aboard knew, worked out at the stove: not the feast, which
/// has to be learned. Returns it, unless they all are known.
pub fn invent(w: &mut World, level: u32) -> Option<Dish> {
    let new: Vec<Dish> = Dish::learned()
        .iter()
        .copied()
        .filter(|&d| d != Dish::RiverFeast && !w.kitchen.knows(d))
        .collect();
    let h = hash3(w.river.seed ^ 0xC00D, level, w.kitchen.pots);
    let d = *new.get(h as usize % new.len().max(1))?;
    learn(w, d);
    Some(d)
}

/// A cook riding along shows the crew one dish over a meal, once a trip.
fn shown_by_a_cook(w: &mut World, events: &mut Vec<Event>) {
    let Some((name, offer)) = w
        .fares
        .riders
        .iter()
        .find(|r| {
            r.trade == crate::fares::Trade::Cook
                && r.stage == crate::fares::Stage::Aboard
                && r.offer > w.kitchen.taught
        })
        .map(|r| (r.m.name(), r.offer))
    else {
        return;
    };
    w.kitchen.taught = offer;
    let new: Vec<Dish> = Dish::learned()
        .iter()
        .copied()
        .filter(|&d| !w.kitchen.knows(d))
        .collect();
    if new.is_empty() {
        return;
    }
    let d = new[hash(w.river.seed ^ 0xC00C, offer) as usize % new.len()];
    learn(w, d);
    events.push(Event::Recipe { dish: d });
    w.say(format!(
        "{name} shows the crew how to make {}: {}.",
        d.name(),
        d.perk().map_or("a good filler", good_short)
    ));
}

fn good_short(p: Perk) -> &'static str {
    match p {
        Perk::Brisk => "it puts a spring in the step",
        Perk::Handy => "it steadies the hands",
        Perk::Keen => "the fishers swear by it",
        Perk::Rested => "nobody tires on it",
        Perk::Hearty => "it keeps them going",
        Perk::Merry => "it lifts the heart",
        Perk::Feast => "it does a little of everything",
    }
}

/// The recipe the town after landmark `n` has for sale: each lap or so they
/// come round in another order, so every one can be found.
pub fn at_town(seed: u32, n: u32) -> Dish {
    let all = Dish::learned();
    let k = (n / 2) as usize;
    let lap = (k / all.len()) as u32;
    let mut order: Vec<Dish> = all.to_vec();
    order.sort_by_key(|&d| hash3(seed ^ 0xD15, lap, d as u32));
    order[k % all.len()]
}

/// Each step: the larder keeps pace with the food, and old leftovers are put by.
pub fn step(w: &mut World) {
    leftovers(w);
    w.kitchen.settle(w.stores.food);
}

/// A pot whose stove has gone, or that has stood too long, is put by.
fn leftovers(w: &mut World) {
    if let Some(p) = w.kitchen.pot
        && (w.boat.cell(p.stove.0, p.stove.1, p.stove.2)).is_none_or(|c| c.room != Room::Stove)
    {
        put_by(w, p.left);
        w.kitchen.pot = None;
    }
    if let Some(p) = w.kitchen.pot
        && p.left > 0
        && w.tick >= p.at + 2 * BETWEEN
    {
        put_by(w, p.left);
        if let Some(p) = &mut w.kitchen.pot {
            p.left = 0;
        }
    }
}

/// Whether `m` goes for a bowl now: when it is called, or later if hungry,
/// and only once a potful, unless there is plenty and they are hungry again.
pub fn comes(m: &Member, pot: &Pot, tick: u64) -> bool {
    if pot.left == 0 {
        return false;
    }
    if m.pot == pot.n {
        return m.food < 0.3 && tick >= pot.at + CALL;
    }
    m.food < 0.35 || (tick < pot.at + CALL && m.food < 0.85)
}

/// Steps the cook stirs before it is done: fewer for a good one, and with a
/// pantry at hand.
pub fn takes(m: &Member, pantry: bool) -> u32 {
    COOKS * 100 / (pace(m, Skill::Cooking) + if pantry { 40 } else { 0 })
}

/// A bowl for `m`: it fills them, and does them the good the dish does.
pub fn bowl(m: &mut Member, pot: &mut Pot, tick: u64, hour: u32, more: f32) {
    pot.left -= 1;
    m.pot = pot.n;
    m.food = (m.food + BOWL + more + 0.02 * f32::from(pot.skill)).min(1.0);
    if let Some(p) = pot.dish.perk() {
        // An hour longer for each two levels of the cook's.
        let hours = pot.dish.hours() + u32::from(pot.skill / 2);
        m.fed = Some((p, tick + u64::from(hours * hour)));
    }
}

/// Whether two of them are eating side by side.
pub fn at_table(a: &Member, b: &Member) -> bool {
    let sat = |m: &Member| m.job == Job::Dine && m.path.is_empty() && m.spell > 0;
    sat(a)
        && sat(b)
        && a.floor == b.floor
        && (a.target.1 - b.target.1).abs() <= 2
        && (a.target.2 - b.target.2).abs() <= 2
}

/// The stove a cook works at, and the walk there.
pub fn to_stove(boat: &Boat, from: Spot, at: Option<Spot>) -> Option<(Spot, Vec<Spot>)> {
    let beside = |s: Spot| {
        Boat::neighbours(s.1, s.2)
            .into_iter()
            .map(move |(c, r)| (s.0, c, r))
            .find(|t| {
                boat.cell(t.0, t.1, t.2)
                    .is_some_and(|c| c.room == Room::Stove)
                    && at.is_none_or(|a| a == *t)
            })
    };
    // Where they can be seen at it, if there is such a place.
    let path = crew::walk_to(boat, from, |s| {
        beside(s).is_some() && crate::chores::open_sky(boat, s)
    })
    .or_else(|| crew::walk_to(boat, from, |s| beside(s).is_some()))?;
    let end = path.last().copied().unwrap_or(from);
    Some((beside(end)?, path))
}
