//! Towns along the river: one in the stretch after every other landmark (the
//! landing, the market, the bridge, the lighthouse and the ferry), so they
//! come between the forks. Each town pays three times the going rate for two
//! goods, one of them brought by a way round the island just before it, so
//! the way picked pays at the quay. The crew sell as the boat drifts past the
//! quay, and buy a little food or water when it runs low. Coins buy looks for
//! the boat at each town's chandler: a bell, a weathervane, a swan at the
//! prow, lanterns, a new coat of paint.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::forks;
use crate::landmarks;
use crate::river::hash;
use crate::stores::{self, Good};
use crate::{Event, World};

/// The towns' names, taken in turn from a place the seed picks, so no name
/// comes round again for sixteen towns.
pub const NAMES: [&str; 16] = [
    "Willowmere",
    "Copperford",
    "Reedhithe",
    "Ambleton",
    "Foxwharf",
    "Larkhaven",
    "Greystaith",
    "Mossbury",
    "Pennywell",
    "Tallow Cross",
    "Hollin Quay",
    "Brackenby",
    "Stillwater",
    "Kettle Bend",
    "Oxley",
    "Marram",
];

/// How far before and after a town's place its quay reaches, px: while the
/// boat's middle is over it, the crew sell and the chandler is open.
pub const QUAY_BEFORE: f32 = 200.0;
pub const QUAY_AFTER: f32 = 440.0;
/// Steps between the crew's sales at the quay.
pub const SELL_EVERY: u32 = 200;
/// The most the crew sell at once.
pub const SELL_MOST: u32 = 10;
/// How many times the going rate a town pays for the goods it wants.
pub const WANTED: u32 = 3;
/// The coins the crew keep back when buying looks of their own accord.
pub const KEEP_BACK: u32 = 20;

/// The going rate for one of a good, in coins.
pub fn price(g: Good) -> u32 {
    match g {
        Good::Wood | Good::Food | Good::Water => 1,
        Good::Scrap => 2,
        Good::Cloth => 3,
    }
}

/// A look for the boat, bought from a town's chandler.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Look {
    /// A brass bell on a post at the bow; it rings at every town.
    Bell,
    /// A weathervane on the top floor, turning with the wind.
    Vane,
    /// Paper lanterns along the near rail, lit after dark.
    Lanterns,
    /// A carved swan at the prow.
    Swan,
    BluePaint,
    RedPaint,
    GreenPaint,
    GoldPaint,
}

impl Look {
    pub const ALL: [Look; 8] = [
        Look::Bell,
        Look::Vane,
        Look::Lanterns,
        Look::Swan,
        Look::BluePaint,
        Look::RedPaint,
        Look::GreenPaint,
        Look::GoldPaint,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Look::Bell => "brass bell",
            Look::Vane => "weathervane",
            Look::Lanterns => "paper lanterns",
            Look::Swan => "swan figurehead",
            Look::BluePaint => "blue paint",
            Look::RedPaint => "red paint",
            Look::GreenPaint => "green paint",
            Look::GoldPaint => "gold leaf",
        }
    }

    pub fn price(self) -> u32 {
        match self {
            Look::Bell => 60,
            Look::Vane => 80,
            Look::Lanterns => 120,
            Look::Swan => 160,
            Look::BluePaint | Look::RedPaint | Look::GreenPaint => 100,
            Look::GoldPaint => 240,
        }
    }

    pub fn is_paint(self) -> bool {
        matches!(
            self,
            Look::BluePaint | Look::RedPaint | Look::GreenPaint | Look::GoldPaint
        )
    }

    /// What the log says once it is on the boat.
    fn line(self) -> &'static str {
        match self {
            Look::Bell => "A brass bell goes up on a post at the bow.",
            Look::Vane => "A weathervane goes up on the roof, a fish turning in the wind.",
            Look::Lanterns => "Paper lanterns go up along the rail, ready for dark.",
            Look::Swan => "A carved swan goes on at the prow. She looks very proud.",
            Look::BluePaint => "The crew paint the hull's trim a deep river blue.",
            Look::RedPaint => "The crew paint the hull's trim a bright barge red.",
            Look::GreenPaint => "The crew paint the hull's trim a willow green.",
            Look::GoldPaint => "The crew pick out the hull's trim in gold leaf.",
        }
    }
}

/// One town: the landmark it comes after, its place, which bank, its name,
/// the goods it pays more for and the looks its chandler has.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Town {
    pub n: u32,
    pub x: f32,
    pub top: bool,
    pub name: &'static str,
    pub wants: [Good; 2],
    pub stock: [Look; 3],
}

impl Town {
    pub fn wants(&self, g: Good) -> bool {
        self.wants.contains(&g)
    }

    /// What the town pays for one of a good.
    pub fn pays(&self, g: Good) -> u32 {
        price(g) * if self.wants(g) { WANTED } else { 1 }
    }

    /// What the town asks for one of a good it sells: twice the going rate.
    /// It sells none of what it wants.
    pub fn sells(&self, g: Good) -> Option<u32> {
        (!self.wants(g)).then_some(price(g) * 2)
    }

    /// The span of river its quay works over.
    pub fn quay(&self) -> (f32, f32) {
        (self.x - QUAY_BEFORE, self.x + QUAY_AFTER)
    }

    /// The goods it wants, as words: "cloth and scrap".
    pub fn wants_words(&self) -> String {
        format!("{} and {}", self.wants[0].name(), self.wants[1].name())
    }
}

/// Whether there is a town in the stretch after landmark `n`.
pub fn after(n: u32) -> bool {
    n.is_multiple_of(2)
}

/// The town after landmark `n` of a river with this seed, if there is one.
pub fn of(seed: u32, n: u32) -> Option<Town> {
    if !after(n) {
        return None;
    }
    let (_, a) = landmarks::at(n);
    let (_, b) = landmarks::at(n + 1);
    let x = a + (b - a) * 0.55;
    let h = hash(seed ^ 0x70A7, n);
    let first = (hash(seed, 0x7A3E) % NAMES.len() as u32) as usize;
    let name = NAMES[(first + (n / 2) as usize * 7) % NAMES.len()];
    // One good it wants comes down a way round the island just before it.
    let w0 = match n.checked_sub(1).and_then(|m| forks::of(seed, m)) {
        Some(f) => f
            .way(if hash(h, 1).is_multiple_of(2) { -1 } else { 1 })
            .good(),
        None => Good::ALL[(hash(h, 2) % 5) as usize],
    };
    let i0 = Good::ALL.iter().position(|&g| g == w0).unwrap_or(0);
    let w1 = Good::ALL[(i0 + 1 + (hash(h, 3) % 4) as usize) % 5];
    let s0 = (hash(h, 4) % 8) as usize;
    let s1 = (s0 + 1 + (hash(h, 5) % 7) as usize) % 8;
    let mut s2 = (s1 + 1 + (hash(h, 6) % 6) as usize) % 8;
    if s2 == s0 {
        s2 = (s2 + 1) % 8;
    }
    Some(Town {
        n,
        x,
        top: hash(h, 7).is_multiple_of(2),
        name,
        wants: [w0, w1],
        stock: [Look::ALL[s0], Look::ALL[s1], Look::ALL[s2]],
    })
}

/// The towns whose places fall in `x0..x1`, in order.
pub fn between(seed: u32, x0: f32, x1: f32) -> Vec<Town> {
    landmarks::between(0.0, x1)
        .into_iter()
        .filter_map(|(n, _, _)| of(seed, n))
        .filter(|t| t.x >= x0 && t.x < x1)
        .collect()
}

/// The town whose quay holds x, if one does.
pub fn at(seed: u32, x: f32) -> Option<Town> {
    between(seed, x - QUAY_AFTER - 1.0, x + QUAY_BEFORE + 1.0)
        .into_iter()
        .find(|t| {
            let (a, b) = t.quay();
            x >= a && x <= b
        })
}

/// The next town whose quay the boat has not yet passed.
pub fn ahead(seed: u32, x: f32) -> Town {
    let mut n = 0;
    loop {
        if let Some(t) = of(seed, n)
            && t.quay().1 >= x
        {
            return t;
        }
        n += 2;
    }
}

/// The towns whose ground may fall in `x0..x1`.
pub fn grounds(seed: u32, x0: f32, x1: f32) -> Vec<Town> {
    between(seed, x0 - GROUND, x1 + GROUND)
}

/// How far along the bank a town's own ground reaches each way from its place.
pub const GROUND: f32 = 130.0;

/// Whether a point on land is in the ground of one of `towns`, kept clear of
/// the countryside's trees and houses.
pub fn clears(towns: &[Town], river: &crate::river::River, x: f32, y: f32) -> bool {
    towns.iter().any(|t| {
        let bank = if t.top {
            river.top(t.x)
        } else {
            river.bottom(t.x)
        };
        let away = if t.top { bank - y } else { y - bank };
        (x - t.x).abs() < GROUND && (-4.0..110.0).contains(&away)
    })
}

/// A "+12" in coins that rises from the boat.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CoinPop {
    pub pos: Vec2,
    pub amount: u32,
    pub age: u32,
}

/// What the boat keeps of the towns: its coins, the looks bought and how far
/// along the towns it has got.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Purse {
    pub coins: u32,
    /// Coins taken at the quays, all trip.
    #[serde(default)]
    pub earned: u32,
    /// The looks bought, in the order bought; the last paint is the one on.
    #[serde(default)]
    pub looks: Vec<Look>,
    /// One past the landmark number of the last town reached.
    #[serde(default)]
    pub seen: u32,
    /// One past the landmark number of the last town the crew bought a look at.
    #[serde(default)]
    pub bought_at: u32,
    /// The step the boat last came alongside a town.
    #[serde(default)]
    pub arrived: u64,
    /// Steps until the crew's next sale.
    #[serde(default)]
    pub sell_wait: u32,
    /// Which of the chandler's three looks the shop page points at.
    #[serde(default)]
    pub pick: u8,
    #[serde(default)]
    pub pops: Vec<CoinPop>,
}

impl Purse {
    pub fn has(&self, l: Look) -> bool {
        self.looks.contains(&l)
    }

    /// The paint on the hull's trim: the last one bought.
    pub fn paint(&self) -> Option<Look> {
        self.looks.iter().rev().copied().find(|l| l.is_paint())
    }
}

/// Where the helm brings the boat in by a town's quay as it comes up to it
/// and drifts past: close in on the town's side, clear of its jetties.
pub fn alongside(w: &World) -> Option<f32> {
    let x = w.boat.center().x;
    let t = between(w.river.seed, x - QUAY_AFTER + 60.0, x + QUAY_BEFORE + 500.0)
        .into_iter()
        .next()?;
    if w.river.island_half(x) > 0.0 {
        return None;
    }
    // The bank where it comes nearest along the boat and a little ahead, so
    // a bend does not bring a jetty under the hull.
    let hull = w.boat.hull_rect();
    let half = hull.h * 0.5;
    let mut x = hull.x - 16.0;
    let mut near = if t.top { f32::MIN } else { f32::MAX };
    while x < hull.right() + 80.0 {
        near = if t.top {
            near.max(w.river.top(x))
        } else {
            near.min(w.river.bottom(x))
        };
        x += 16.0;
    }
    Some(if t.top {
        near + JETTY + half + 10.0
    } else {
        near - JETTY - half - 10.0
    })
}

/// How far a town's jetties reach out into the water.
pub const JETTY: f32 = 26.0;

/// Why a look could not be bought.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoSale {
    NoTown,
    NotStocked,
    Owned,
    Short,
}

/// The town the boat is at the quay of, if any.
pub fn here(w: &World) -> Option<Town> {
    at(w.river.seed, w.boat.center().x)
}

/// Buys a look at the quay, or puts a paint already bought back on.
pub fn buy(w: &mut World, look: Look, events: &mut Vec<Event>) -> Result<(), NoSale> {
    let t = here(w).ok_or(NoSale::NoTown)?;
    if !t.stock.contains(&look) {
        return Err(NoSale::NotStocked);
    }
    if w.purse.has(look) {
        if look.is_paint() && w.purse.paint() != Some(look) {
            w.purse.looks.retain(|&l| l != look);
            w.purse.looks.push(look);
            w.say(look.line());
            events.push(Event::Bought);
            return Ok(());
        }
        return Err(NoSale::Owned);
    }
    if w.purse.coins < look.price() {
        return Err(NoSale::Short);
    }
    w.purse.coins -= look.price();
    w.purse.looks.push(look);
    w.say(format!(
        "Bought {} at {} for {} coins. {}",
        article(look),
        t.name,
        look.price(),
        look.line()
    ));
    events.push(Event::Bought);
    Ok(())
}

fn article(l: Look) -> String {
    if l.is_paint() {
        l.name().to_string()
    } else {
        format!("a {}", l.name())
    }
}

/// The good the crew would sell now at a town, and how many: the one that
/// brings the most coins, of what they can spare.
pub fn to_sell(w: &World, t: &Town) -> Option<(Good, u32)> {
    let caps = stores::caps(&w.boat);
    Good::ALL
        .into_iter()
        .filter_map(|g| {
            let have = w.stores.get(g);
            let cap = caps.get(g).max(1);
            let vital = matches!(g, Good::Food | Good::Water);
            let keep = if t.wants(g) {
                // What it wants they sell down to half, or 60% of food and water,
                // so the building and the crew are not left short.
                cap * if vital { 60 } else { 50 } / 100
            } else {
                // The rest only when the stores are nearly full, down to three quarters.
                if have * 10 < cap * 9 {
                    return None;
                }
                cap * 3 / 4
            };
            let n = have.saturating_sub(keep).min(SELL_MOST);
            (n >= 2).then_some((g, n))
        })
        .max_by_key(|&(g, n)| (n * t.pays(g), t.wants(g)))
}

/// The good the crew would buy at a town because it runs low, if they can
/// pay: food or water under a fifth of its cap.
fn to_buy(w: &World, t: &Town) -> Option<(Good, u32, u32)> {
    let caps = stores::caps(&w.boat);
    [Good::Water, Good::Food]
        .into_iter()
        .filter(|&g| w.stores.get(g) * 5 < caps.get(g))
        .find_map(|g| {
            let each = t.sells(g)?;
            let n = (w.purse.coins / each).min(6);
            (n >= 2).then_some((g, n, n * each))
        })
}

/// The look the crew would buy of their own accord while the boat is being
/// watched: the cheapest new one they can pay for and keep some coins back.
/// No second paint.
fn crew_pick(w: &World, t: &Town) -> Option<Look> {
    let painted = w.purse.paint().is_some();
    t.stock
        .into_iter()
        .filter(|&l| !w.purse.has(l) && !(painted && l.is_paint()))
        .filter(|l| l.price() + KEEP_BACK <= w.purse.coins)
        .min_by_key(|l| l.price())
}

/// The towns' part of a step: arriving, selling, buying what runs low, and
/// the coins rising from the boat.
pub fn step(w: &mut World, events: &mut Vec<Event>) {
    for p in &mut w.purse.pops {
        p.age += 1;
        p.pos.y -= 0.3;
    }
    w.purse.pops.retain(|p| p.age < 90);
    let Some(t) = here(w) else {
        w.purse.sell_wait = 0;
        return;
    };
    if w.purse.seen < t.n + 1 {
        w.purse.seen = t.n + 1;
        w.purse.arrived = w.tick;
        w.purse.pick = 0;
        w.say(format!(
            "{} quay. They pay three times the going rate here for {}.",
            t.name,
            t.wants_words()
        ));
        events.push(Event::Town {
            n: t.n,
            bell: w.purse.has(Look::Bell),
        });
        // The first sale comes once the boat is alongside.
        w.purse.sell_wait = SELL_EVERY / 2;
    }
    if w.purse.sell_wait > 0 {
        w.purse.sell_wait -= 1;
        return;
    }
    w.purse.sell_wait = SELL_EVERY;
    // While watched the crew buy one look here, on the first turn they can
    // pay for it, before the selling goes on, but never ahead of food or
    // water that runs low.
    if w.watching()
        && w.purse.bought_at < t.n + 1
        && to_buy(w, &t).is_none()
        && let Some(look) = crew_pick(w, &t)
    {
        w.purse.bought_at = t.n + 1;
        let _ = buy(w, look, events);
    }
    let at = w.boat.center() + vec2(0.0, -14.0);
    if let Some((g, n)) = to_sell(w, &t) {
        let got = n * t.pays(g);
        *w.stores.get_mut(g) -= n;
        w.purse.coins += got;
        w.purse.earned += got;
        w.purse.pops.push(CoinPop {
            pos: at,
            amount: got,
            age: 0,
        });
        let dear = if t.wants(g) { ", a good price" } else { "" };
        w.say(format!(
            "Sold {n} {} at {} for {got} coins{dear}.",
            g.name(),
            t.name
        ));
        events.push(Event::Sold { coins: got });
        return;
    }
    if let Some((g, n, cost)) = to_buy(w, &t) {
        let caps = stores::caps(&w.boat);
        w.purse.coins -= cost;
        let got = w.stores.add(g, n, &caps);
        w.flotsam.popups.push(crate::flotsam::Popup {
            pos: at,
            good: g,
            amount: got,
            age: 0,
        });
        w.say(format!(
            "Bought {n} {} at {} for {cost} coins; it was running low.",
            g.name(),
            t.name
        ));
        events.push(Event::Restocked { good: g, n: got });
    }
}
