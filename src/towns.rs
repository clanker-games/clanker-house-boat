//! Towns along the river: one in the stretch after every other landmark (the
//! landing, the market, the bridge, the lighthouse and the ferry), so they
//! come between the forks. Each town pays three times the going rate for two
//! goods, one of them brought by a way round the island just before it, so
//! the way picked pays at the quay. The crew sell as the boat drifts past the
//! quay, and buy a little food or water when it runs low. Coins buy looks for
//! the boat at each town's chandler: a bell, a weathervane, a swan at the
//! prow, lanterns, a new coat of paint. The shipwright fits the boat out in
//! three grades of each of four fittings, dearer each grade, that make the
//! voyage easier; the cookshop sends down a hot supper; and a box of
//! fireworks goes up from the deck the next fine night.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::boat::Room;
use crate::cooking::Dish;
use crate::forks;
use crate::landmarks;
use crate::river::hash;
use crate::stores::{self, Good, Stores};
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

/// A fitting from a town's shipwright, in three grades, each dearer than the
/// last and each a little better.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fitting {
    /// Better rods: the fish bite sooner, the crew's and the rod's.
    Tackle,
    /// Longer hook ropes: the hooks reach further.
    Ropes,
    /// Copper on the hull: a knock, a floe or a storm wave often springs no leak.
    Copper,
    /// Canvas to catch the rain: rain fills the barrels faster.
    Canvas,
}

/// The best grade of a fitting.
pub const TOP_GRADE: u8 = 3;

impl Fitting {
    pub const ALL: [Fitting; 4] = [
        Fitting::Tackle,
        Fitting::Ropes,
        Fitting::Copper,
        Fitting::Canvas,
    ];

    /// The name of grade `g`, 1 to 3.
    pub fn name(self, g: u8) -> &'static str {
        let names = match self {
            Fitting::Tackle => ["split cane rods", "greenheart rods", "silk lines and reels"],
            Fitting::Ropes => ["longer hook ropes", "tarred hemp ropes", "brass grapnels"],
            Fitting::Copper => [
                "copper on the bow",
                "copper to the waterline",
                "a copper bottom",
            ],
            Fitting::Canvas => [
                "rain canvas",
                "gutters to the barrels",
                "a rain tank on the roof",
            ],
        };
        names[usize::from(g.clamp(1, TOP_GRADE) - 1)]
    }

    /// What grade `g` costs, 1 to 3.
    pub fn price(self, g: u8) -> u32 {
        let prices = match self {
            Fitting::Tackle => [150, 350, 700],
            Fitting::Ropes => [120, 300, 600],
            Fitting::Copper => [200, 450, 900],
            Fitting::Canvas => [100, 250, 500],
        };
        prices[usize::from(g.clamp(1, TOP_GRADE) - 1)]
    }

    /// What it does, for the page and the log.
    pub fn does(self) -> &'static str {
        match self {
            Fitting::Tackle => "the fish bite sooner",
            Fitting::Ropes => "the hooks reach further",
            Fitting::Copper => "fewer knocks spring a leak",
            Fitting::Canvas => "rain fills the barrels faster",
        }
    }

    /// The share of the plain wait between bites (tackle) or catches of rain
    /// (canvas) at grade `g`.
    pub fn wait_share(g: u8) -> f32 {
        [1.0, 0.8, 0.65, 0.5][usize::from(g.min(TOP_GRADE))]
    }

    /// How much further the hooks reach at grade `g` of the ropes.
    pub fn reach_share(g: u8) -> f32 {
        [1.0, 1.15, 1.3, 1.45][usize::from(g.min(TOP_GRADE))]
    }

    /// The chance a knock, a floe or a storm wave springs no leak at grade
    /// `g` of the copper.
    pub fn shrug(g: u8) -> f32 {
        [0.0, 0.3, 0.5, 0.7][usize::from(g.min(TOP_GRADE))]
    }
}

/// A supper from the cookshop costs this much for each of the crew.
pub const SUPPER_EACH: u32 = 8;
/// A box of fireworks.
pub const FIREWORKS: u32 = 150;
/// The most boxes of fireworks the boat keeps waiting.
pub const BOXES_MOST: u8 = 2;
/// How long a show from the deck lasts, steps: an hour of the clock.
pub const SHOW: u64 = 600;
/// The coins the crew keep back before a supper or fireworks.
pub const TREAT_BACK: u32 = 150;

/// Something on a town's page to buy: a look, a fitting's next grade, a
/// supper or a box of fireworks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ware {
    Look(Look),
    Fit(Fitting),
    Supper,
    Fireworks,
    /// How to make a dish.
    Recipe(Dish),
    /// How to build one of the pieces of `comforts.rs`.
    Plans(Room),
}

/// What a supper costs for this many crew.
pub fn supper_price(crew: usize) -> u32 {
    SUPPER_EACH * (crew.max(1) as u32)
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
    /// The shipwright's two fittings.
    pub fits: [Fitting; 2],
    /// The dish the cookshop would teach the crew.
    pub recipe: Dish,
    /// The piece the shipwright has the plans of.
    pub plans: Room,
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

    /// The name of its quay: "Marram quay", and "Hollin Quay" as it is.
    pub fn quay_name(&self) -> String {
        if self.name.ends_with("Quay") {
            self.name.to_string()
        } else {
            format!("{} quay", self.name)
        }
    }

    /// The span of river its quay works over.
    pub fn quay(&self) -> (f32, f32) {
        (self.x - QUAY_BEFORE, self.x + QUAY_AFTER)
    }

    /// Everything on its page to buy, in order: the chandler's three looks,
    /// the shipwright's two fittings and plans, the cookshop's supper and recipe, and
    /// fireworks.
    pub fn wares(&self) -> [Ware; 9] {
        [
            Ware::Look(self.stock[0]),
            Ware::Look(self.stock[1]),
            Ware::Look(self.stock[2]),
            Ware::Fit(self.fits[0]),
            Ware::Fit(self.fits[1]),
            Ware::Plans(self.plans),
            Ware::Supper,
            Ware::Recipe(self.recipe),
            Ware::Fireworks,
        ]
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
    let f0 = (hash(h, 8) % 4) as usize;
    let f1 = (f0 + 1 + (hash(h, 9) % 3) as usize) % 4;
    Some(Town {
        n,
        x,
        top: hash(h, 7).is_multiple_of(2),
        name,
        wants: [w0, w1],
        stock: [Look::ALL[s0], Look::ALL[s1], Look::ALL[s2]],
        fits: [Fitting::ALL[f0], Fitting::ALL[f1]],
        recipe: crate::cooking::at_town(seed, n),
        plans: crate::comforts::at_town(seed, n),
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

/// A "+12" in coins that rises from the boat, or a "-12" for a toll paid.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CoinPop {
    pub pos: Vec2,
    pub amount: u32,
    pub age: u32,
    /// Paid out, not taken in.
    #[serde(default)]
    pub paid: bool,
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
    /// The fittings put in, one entry a grade, in the order fitted.
    #[serde(default)]
    pub fitted: Vec<Fitting>,
    /// The plans bought.
    #[serde(default)]
    pub plans: Vec<Room>,
    /// Coins spent at the towns, all trip.
    #[serde(default)]
    pub spent: u32,
    /// One past the landmark number of the last town the crew had a fitting at.
    #[serde(default)]
    pub fitted_at: u32,
    /// One past the landmark number of the last town a supper came from.
    #[serde(default)]
    pub supper_at: u32,
    /// One past the landmark number of the last town fireworks came from.
    #[serde(default)]
    pub fireworks_at: u32,
    /// Boxes of fireworks waiting for a fine night.
    #[serde(default)]
    pub boxes: u8,
    /// The step a show from the deck began, while one goes on.
    #[serde(default)]
    pub show: Option<u64>,
    /// Shows set off from the deck, all trip.
    #[serde(default)]
    pub shows: u32,
    /// Coins paid in tolls, all trip; counted in `spent` too.
    #[serde(default)]
    pub tolls: u32,
    /// Tolls the keepers waved through for want of coins, all trip.
    #[serde(default)]
    pub waived: u32,
    /// One past the landmark number of the last fork whose toll was asked.
    #[serde(default)]
    pub way_toll: u32,
    /// One past the landmark number of the last town the boat tied up at.
    #[serde(default)]
    pub docked: u32,
}

impl Purse {
    pub fn has(&self, l: Look) -> bool {
        self.looks.contains(&l)
    }

    /// The grade of a fitting on the boat, 0 to 3.
    pub fn grade(&self, f: Fitting) -> u8 {
        self.fitted.iter().filter(|&&x| x == f).count() as u8
    }

    /// Takes `n` coins out for something bought.
    fn spend(&mut self, n: u32) {
        self.coins -= n;
        self.spent += n;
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
    let half = w.boat.hull_rect().h * 0.5;
    let near = bank(w, &t);
    Some(if t.top {
        near + JETTY + half + 10.0
    } else {
        near - JETTY - half - 10.0
    })
}

/// Where the bank of town `t` comes nearest along the boat and a little ahead,
/// so a bend does not bring a jetty under the hull.
pub fn bank(w: &World, t: &Town) -> f32 {
    let hull = w.boat.hull_rect();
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
    near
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
    w.purse.spend(look.price());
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

/// What a ware costs now, or None if there is nothing more of it to buy.
pub fn ware_price(w: &World, ware: Ware) -> Option<u32> {
    match ware {
        Ware::Look(l) => (!w.purse.has(l)).then_some(l.price()),
        Ware::Fit(f) => {
            let g = w.purse.grade(f);
            (g < TOP_GRADE).then(|| f.price(g + 1))
        }
        Ware::Supper => Some(supper_price(w.crew.len())),
        Ware::Fireworks => Some(FIREWORKS),
        Ware::Recipe(d) => (!w.kitchen.knows(d)).then_some(d.price()),
        Ware::Plans(r) => crate::comforts::price(r).filter(|_| !w.purse.plans.contains(&r)),
    }
}

/// Buys a ware at the quay: a look, the next grade of a fitting, a supper
/// for the crew or a box of fireworks.
pub fn buy_ware(w: &mut World, ware: Ware, events: &mut Vec<Event>) -> Result<(), NoSale> {
    let t = here(w).ok_or(NoSale::NoTown)?;
    if !t.wares().contains(&ware) {
        return Err(NoSale::NotStocked);
    }
    match ware {
        Ware::Look(l) => return buy(w, l, events),
        Ware::Fit(f) => {
            let g = w.purse.grade(f);
            if g >= TOP_GRADE {
                return Err(NoSale::Owned);
            }
            let price = f.price(g + 1);
            if w.purse.coins < price {
                return Err(NoSale::Short);
            }
            w.purse.spend(price);
            w.purse.fitted.push(f);
            let name = f.name(g + 1);
            w.say(format!(
                "The shipwright at {} fits {name} for {price} coins: {}.",
                t.name,
                f.does()
            ));
        }
        Ware::Supper => {
            if w.purse.supper_at > t.n {
                return Err(NoSale::Owned);
            }
            let price = supper_price(w.crew.len());
            if w.purse.coins < price {
                return Err(NoSale::Short);
            }
            w.purse.spend(price);
            w.purse.supper_at = t.n + 1;
            for m in &mut w.crew {
                m.food = 1.0;
                m.water = 1.0;
                m.rest = (m.rest + 0.2).min(1.0);
            }
            w.say(format!(
                "A hot supper comes down from the cookshop at {}: pies and cider all round, {price} coins.",
                t.name
            ));
        }
        Ware::Recipe(d) => {
            if w.kitchen.knows(d) {
                return Err(NoSale::Owned);
            }
            if w.purse.coins < d.price() {
                return Err(NoSale::Short);
            }
            w.purse.spend(d.price());
            crate::cooking::learn(w, d);
            w.say(format!(
                "The cookshop at {} writes down how to make {}, for {} coins.",
                t.name,
                d.name(),
                d.price()
            ));
        }
        Ware::Plans(r) => {
            let price = crate::comforts::price(r).unwrap_or(0);
            if w.purse.plans.contains(&r) {
                return Err(NoSale::Owned);
            }
            if w.purse.coins < price {
                return Err(NoSale::Short);
            }
            w.purse.spend(price);
            w.purse.plans.push(r);
            w.say(format!(
                "The shipwright at {} draws up the plans of a {} for {price} coins. It is in the build bar now.",
                t.name,
                r.name().to_lowercase()
            ));
        }
        Ware::Fireworks => {
            if w.purse.fireworks_at > t.n || w.purse.boxes >= BOXES_MOST {
                return Err(NoSale::Owned);
            }
            if w.purse.coins < FIREWORKS {
                return Err(NoSale::Short);
            }
            w.purse.spend(FIREWORKS);
            w.purse.fireworks_at = t.n + 1;
            w.purse.boxes += 1;
            w.say(format!(
                "A box of fireworks from {} for {FIREWORKS} coins, for the next fine night.",
                t.name
            ));
        }
    }
    events.push(Event::Bought);
    Ok(())
}

/// Whether a ware is sold out to this boat at this town: a look on the boat,
/// a fitting at its top grade, a supper had or fireworks bought here, or two
/// boxes waiting.
pub fn sold_out(w: &World, t: &Town, ware: Ware) -> bool {
    match ware {
        Ware::Look(l) => w.purse.has(l) && !(l.is_paint() && w.purse.paint() != Some(l)),
        Ware::Fit(f) => w.purse.grade(f) >= TOP_GRADE,
        Ware::Supper => w.purse.supper_at > t.n,
        Ware::Fireworks => w.purse.fireworks_at > t.n || w.purse.boxes >= BOXES_MOST,
        Ware::Recipe(d) => w.kitchen.knows(d),
        Ware::Plans(r) => w.purse.plans.contains(&r),
    }
}

/// Sets off a box of fireworks from the deck when one waits and the night is
/// fine, between nine and eleven; ends the show after an hour of the clock.
fn step_show(w: &mut World, events: &mut Vec<Event>) {
    if let Some(at) = w.purse.show {
        if w.tick >= at + SHOW {
            w.purse.show = None;
        }
        return;
    }
    if w.purse.boxes == 0 || w.build.open {
        return;
    }
    let hour = w.clock().1;
    if !(21.0..23.0).contains(&hour) || w.weather().wet() {
        return;
    }
    w.purse.boxes -= 1;
    w.purse.show = Some(w.tick);
    w.purse.shows += 1;
    w.say("The crew set off a box of fireworks from the deck.");
    events.push(Event::Fireworks);
}

/// The good the crew would take into town to sell now, and how many: of what
/// is over the share of its room they keep (`trade.keep`) and not set aside for
/// pieces marked out, the one that brings the most coins.
pub fn to_sell(w: &World, t: &Town) -> Option<(Good, u32)> {
    let caps = stores::caps(&w.boat);
    let free = w.free_stores();
    let keep = w.tuning.trade.keep.clamp(0.0, 1.0);
    Good::ALL
        .into_iter()
        .filter_map(|g| {
            let kept = (caps.get(g) as f32 * keep).ceil() as u32;
            let n = free.get(g).saturating_sub(kept).min(SELL_MOST);
            (n >= 2).then_some((g, n))
        })
        .max_by_key(|&(g, n)| (n * t.pays(g), t.wants(g)))
}

/// The good the crew would buy at a town because it runs low, if they can
/// pay: food or water under a fifth of its cap, or less water than two for
/// everyone aboard, since nothing drifts in while the boat lies at a quay.
pub fn to_buy(w: &World, t: &Town) -> Option<(Good, u32, u32)> {
    let caps = stores::caps(&w.boat);
    [Good::Water, Good::Food]
        .into_iter()
        .filter(|&g| {
            let each = if g == Good::Water { 2 } else { 0 };
            let heads = (w.crew.len() + w.fares.riders.len()) as u32;
            let low = caps
                .get(g)
                .div_ceil(5)
                .max((each * heads).min(caps.get(g) / 2));
            w.stores.get(g) < low
        })
        .find_map(|g| {
            let each = t.sells(g)?;
            let n = (w.purse.coins / each).min(6);
            (n >= 2).then_some((g, n, n * each))
        })
}

/// The towns' part of a step: arriving, the fireworks, and the coins rising.
/// The trading itself is done on foot, with the boat tied up at the quay
/// (`moor.rs`).
pub fn step(w: &mut World, events: &mut Vec<Event>) {
    step_show(w, events);
    for p in &mut w.purse.pops {
        p.age += 1;
        p.pos.y -= 0.3;
    }
    w.purse.pops.retain(|p| p.age < 90);
    let Some(t) = here(w) else {
        return;
    };
    if w.purse.seen < t.n + 1 {
        w.purse.seen = t.n + 1;
        w.purse.arrived = w.tick;
        w.purse.pick = 0;
        w.say(format!(
            "{}. They pay three times the going rate here for {}.",
            t.quay_name(),
            t.wants_words()
        ));
        events.push(Event::Town {
            n: t.n,
            bell: w.purse.has(Look::Bell),
        });
    }
}

/// Whether there is trading for the crew to do at town `t`: something to
/// sell, or food or water to buy.
pub fn trade_left(w: &World, t: &Town) -> bool {
    to_sell(w, t).is_some() || to_buy(w, t).is_some()
}

/// A point on a town's ground: `along` the bank from its place, `away` from
/// the water's edge onto the land.
pub fn on_ground(river: &crate::river::River, t: &Town, along: f32, away: f32) -> Vec2 {
    let x = t.x + along;
    if t.top {
        vec2(x, river.top(x) - away)
    } else {
        vec2(x, river.bottom(x) + away)
    }
}

/// Where the crew take a good to sell: the stall of a good the town wants, or
/// the chandler's door for the rest and for buying.
pub fn market(river: &crate::river::River, t: &Town, g: Option<Good>) -> Vec2 {
    match g.and_then(|g| t.wants.iter().position(|&x| x == g)) {
        Some(0) => on_ground(river, t, -94.0, 6.0),
        Some(_) => on_ground(river, t, 72.0, 6.0),
        None => on_ground(river, t, 0.0, 21.0),
    }
}

/// Sells what a crew member carries into town: the coins go in the purse and
/// rise from where they stand. Says how many coins it brought.
pub fn sell_load(w: &mut World, i: usize, t: &Town, at: Vec2, events: &mut Vec<Event>) -> u32 {
    let mut got = 0;
    let carry = w.crew[i].carry;
    for g in Good::ALL {
        let n = carry.get(g);
        if n == 0 {
            continue;
        }
        let coins = crate::fares::haggle(w, &w.crew[i], n * t.pays(g));
        got += coins;
        let dear = if t.wants(g) { ", a good price" } else { "" };
        let name = w.crew[i].name();
        w.say(format!(
            "{name} sold {n} {} at {} for {coins} coins{dear}.",
            g.name(),
            t.name
        ));
    }
    if got == 0 {
        return 0;
    }
    w.crew[i].carry = Stores::default();
    w.purse.coins += got;
    w.purse.earned += got;
    w.purse.pops.push(CoinPop {
        pos: at + vec2(0.0, -10.0),
        amount: got,
        age: 0,
        paid: false,
    });
    events.push(Event::Sold { coins: got });
    got
}

/// Buys food or water that runs low, if the purse can pay, into a crew
/// member's arms to carry aboard.
pub fn buy_load(w: &mut World, i: usize, t: &Town, events: &mut Vec<Event>) {
    let Some((g, n, cost)) = to_buy(w, t) else {
        return;
    };
    w.purse.spend(cost);
    *w.crew[i].carry.get_mut(g) += n;
    let name = w.crew[i].name();
    w.say(format!(
        "{name} bought {n} {} at {} for {cost} coins; it was running low.",
        g.name(),
        t.name
    ));
    events.push(Event::Restocked { good: g, n });
}
