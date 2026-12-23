//! Passengers and parcels: at a town, people wait on the quay for a ride and
//! parcels wait to be carried, each for a town further down. A passenger needs
//! a guest bunk to themselves, a parcel a crate to stand on, so what the
//! player builds is what the boat can carry. They pay when they get there.
//!
//! Passengers live aboard as the crew do (`Member::guest`): they eat, sleep in
//! their bunk, pass the time and sit down for the tune, but never work. Each
//! has a trade that helps a little while they are aboard, and leaves a tip as
//! good as the trip was. Nothing is ever lost by a late one: a town drifted
//! past is only the next town on.
//!
//! Who waits where comes from the seed alone; the world keeps who is aboard.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::boat::Room;
use crate::crew::{self, Job, Member, Spot, Trip};
use crate::friends;
use crate::moor::Mooring;
use crate::river::{MILE, hash};
use crate::stores::Good;
use crate::towns::{self, CoinPop, Town};
use crate::{Event, World};

/// The ids of passengers start here, clear of the crew's.
pub const FIRST_ID: u32 = 100_000;

/// The names of the crew who came as passengers start here.
pub const FROM_GUESTS: u8 = 100;

/// What passengers are called.
pub const GUESTS: [&str; 48] = [
    "Odette",
    "Barnaby",
    "Clementine",
    "Desmond",
    "Esme",
    "Fergus",
    "Greta",
    "Horatio",
    "Imogen",
    "Jasper",
    "Katya",
    "Lorenzo",
    "Mabel",
    "Nestor",
    "Ophelia",
    "Percival",
    "Quentin",
    "Rosalind",
    "Silas",
    "Tabitha",
    "Ulric",
    "Verity",
    "Wilfred",
    "Yolanda",
    "Ambrose",
    "Beatrix",
    "Cornelia",
    "Dashiell",
    "Eudora",
    "Felix",
    "Gwen",
    "Harriet",
    "Ignatius",
    "Josephine",
    "Konrad",
    "Leopold",
    "Marigold",
    "Neville",
    "Olive",
    "Phineas",
    "Quill",
    "Rupert",
    "Selma",
    "Theodore",
    "Ursula",
    "Violet",
    "Winifred",
    "Zachary",
];

/// What a passenger does for a living, and so what they are good for aboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Trade {
    Fiddler,
    Cook,
    Angler,
    Carpenter,
    Gardener,
    Doctor,
    Painter,
    Sailor,
    Teacher,
    Merchant,
}

impl Trade {
    pub const ALL: [Trade; 10] = [
        Trade::Fiddler,
        Trade::Cook,
        Trade::Angler,
        Trade::Carpenter,
        Trade::Gardener,
        Trade::Doctor,
        Trade::Painter,
        Trade::Sailor,
        Trade::Teacher,
        Trade::Merchant,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Trade::Fiddler => "fiddler",
            Trade::Cook => "cook",
            Trade::Angler => "angler",
            Trade::Carpenter => "carpenter",
            Trade::Gardener => "gardener",
            Trade::Doctor => "doctor",
            Trade::Painter => "painter",
            Trade::Sailor => "sailor",
            Trade::Teacher => "teacher",
            Trade::Merchant => "merchant",
        }
    }

    /// With its article: "an angler".
    pub fn a(self) -> String {
        let n = if self == Trade::Angler { "an" } else { "a" };
        format!("{n} {}", self.name())
    }

    /// What having one aboard does, in a few words for the page.
    pub fn does(self) -> &'static str {
        match self {
            Trade::Fiddler => "the evening tune rests everyone more",
            Trade::Cook => "meals fill more",
            Trade::Angler => "the fish bite sooner",
            Trade::Carpenter => "building and mending go faster",
            Trade::Gardener => "the planters grow faster",
            Trade::Doctor => "everyone sleeps better",
            Trade::Painter => "a glad heart: everyone rests longer",
            Trade::Sailor => "the hooks reach further",
            Trade::Teacher => "the crew learn faster",
            Trade::Merchant => "the towns pay a little more",
        }
    }
}

/// What a parcel is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Parcel {
    Hens,
    Clock,
    Letters,
    Bees,
    Cider,
    Tree,
    Books,
    Cheese,
    Goat,
}

impl Parcel {
    pub const ALL: [Parcel; 9] = [
        Parcel::Hens,
        Parcel::Clock,
        Parcel::Letters,
        Parcel::Bees,
        Parcel::Cider,
        Parcel::Tree,
        Parcel::Books,
        Parcel::Cheese,
        Parcel::Goat,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Parcel::Hens => "a coop of hens",
            Parcel::Clock => "a tall clock",
            Parcel::Letters => "a sack of letters",
            Parcel::Bees => "a hive of bees",
            Parcel::Cider => "a keg of cider",
            Parcel::Tree => "a pear sapling",
            Parcel::Books => "a trunk of books",
            Parcel::Cheese => "a wheel of cheese",
            Parcel::Goat => "a goat",
        }
    }

    /// The name with "the" in place of "a".
    pub fn the(self) -> String {
        format!("the {}", self.name().trim_start_matches("a "))
    }
}

/// What waits on a quay.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum What {
    Rider { trade: Trade, name: u8, look: u32 },
    Parcel(Parcel),
}

/// Someone or something waiting on a town's quay for a town further down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Offer {
    /// Its own number: the same one never comes up twice on a river.
    pub id: u32,
    pub what: What,
    /// The town it is for, by the landmark it comes after.
    pub to: u32,
    /// Coins it pays there.
    pub pays: u32,
    /// How far along the quay it waits from the town's place.
    pub along: f32,
}

impl Offer {
    pub fn is_rider(&self) -> bool {
        matches!(self.what, What::Rider { .. })
    }
}

/// Places on a quay for those waiting: the most of each a town has.
pub const MOST_RIDERS: u32 = 3;
pub const MOST_PARCELS: u32 = 3;

/// What a ride or a parcel pays: something for coming aboard and the rest by
/// the mile, half as much for each past the eighth.
pub fn price(rider: bool, miles: f32) -> u32 {
    let (start, mile) = if rider { (8.0, 4.0) } else { (5.0, 2.2) };
    (start + mile * (miles.min(8.0) + (miles - 8.0).max(0.0) * 0.5)).round() as u32
}

/// The name of the `k`th passenger at the town after landmark `n`: down the
/// list from the river's own place in it, so none comes up twice in the towns
/// of sixty miles.
fn name_of(seed: u32, n: u32, k: u32) -> u8 {
    let len = GUESTS.len() as u32;
    let place = hash(seed, 0x9A3E) % len + (n / 2) % len * MOST_RIDERS + k;
    // Five has no factor in common with the list, so this visits all of it.
    (place * 5 % len) as u8
}

/// Everything waiting at the town after landmark `n`, passengers first.
pub fn offers(seed: u32, n: u32) -> Vec<Offer> {
    let Some(t) = towns::of(seed, n) else {
        return Vec::new();
    };
    let h = hash(seed ^ 0xFA3E, n);
    // Always one of each, so there is always something to make room for.
    let riders = [1, 1, 2, 2, 2, 3][(h % 6) as usize];
    let parcels = [1, 2, 2, 3][((h >> 8) % 4) as usize];
    let mut out = Vec::new();
    for k in 0..riders + parcels {
        let rider = k < riders;
        let g = hash(h, 20 + k);
        // The next town, the one after, or now and then the third.
        let far = [1, 1, 1, 2, 2, 3][((g >> 3) % 6) as usize];
        let to = n + 2 * far;
        let x = towns::of(seed, to).map_or(t.x, |d| d.x);
        let what = if rider {
            What::Rider {
                // Different trades on the one quay.
                trade: Trade::ALL[((h >> 12) as usize + k as usize * 3) % Trade::ALL.len()],
                name: name_of(seed, n, k),
                look: hash(g, 5),
            }
        } else {
            What::Parcel(Parcel::ALL[((h >> 20) as usize + k as usize * 3) % Parcel::ALL.len()])
        };
        let along = if rider {
            26.0 + 11.0 * k as f32
        } else {
            -34.0 - 13.0 * (k - riders) as f32
        };
        out.push(Offer {
            id: n * 8 + k + 1,
            what,
            to,
            pays: price(rider, (x - t.x) / MILE),
            along,
        });
    }
    out
}

/// Where a passenger is on their way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    /// Walking along the quay to the plank and over it.
    Coming,
    Aboard,
    /// Walking to the plank and over it to the quay.
    Going,
}

/// A passenger.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rider {
    /// The number of the offer they were.
    pub offer: u32,
    pub trade: Trade,
    pub from: u32,
    pub to: u32,
    pub fare: u32,
    pub stage: Stage,
    /// How good the trip has been, 0 to 1: the tip goes by it.
    pub joy: f32,
    /// Whether their town was missed, so they ride on to the next.
    #[serde(default)]
    pub late: bool,
    /// Them, living aboard.
    pub m: Member,
}

impl Rider {
    /// The tip they leave: up to half their fare, none if they were late.
    pub fn tip(&self) -> u32 {
        if self.late {
            0
        } else {
            (self.fare as f32 * 0.5 * self.joy.clamp(0.0, 1.0)).round() as u32
        }
    }
}

/// Where a parcel is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    /// Still on the quay, with someone on the way to fetch it.
    Quay,
    /// In someone's arms.
    Arms,
    /// On its crate.
    Crate,
}

/// A parcel taken on.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Load {
    /// The number of the offer it was.
    pub offer: u32,
    pub kind: Parcel,
    pub from: u32,
    pub to: u32,
    pub pays: u32,
    pub place: Place,
    /// The crate kept for it.
    pub spot: Spot,
    /// Who carries it or is on the way to; 0 for nobody, else one more than
    /// their id.
    pub who: u32,
    #[serde(default)]
    pub late: bool,
}

/// Someone set down, on their way home from the quay.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Gone {
    pub look: u32,
    pub trade: Trade,
    pub at: Vec2,
    pub goal: Vec2,
    pub age: u32,
}

/// Steps someone set down stands waving before they walk off.
pub const WAVES: u32 = 150;
/// Steps between passengers setting off along the quay to come aboard.
const APART: u32 = 50;

/// What the boat keeps of its passengers and parcels.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Fares {
    #[serde(default)]
    pub riders: Vec<Rider>,
    #[serde(default)]
    pub loads: Vec<Load>,
    /// The offers taken lately, so they do not wait on the quay as well.
    #[serde(default)]
    pub taken: Vec<u32>,
    #[serde(default)]
    pub gone: Vec<Gone>,
    /// The player has said to leave passengers, or parcels, where they are.
    #[serde(default)]
    pub no_riders: bool,
    #[serde(default)]
    pub no_loads: bool,
    /// Set down so far, and the coins they paid, tips and all.
    #[serde(default)]
    pub carried: u32,
    #[serde(default)]
    pub delivered: u32,
    #[serde(default)]
    pub earned: u32,
    /// One past the last town where the log told of people left waiting, and
    /// the step it did.
    #[serde(default)]
    pub left_at: u32,
    #[serde(default)]
    pub left_tick: u64,
    /// The line the page points at.
    #[serde(default)]
    pub pick: u8,
    /// The last day the hens laid.
    #[serde(default)]
    pub laid: u32,
}

impl Fares {
    /// How many aboard ply this trade.
    pub fn aboard(&self, t: Trade) -> bool {
        self.riders
            .iter()
            .any(|r| r.trade == t && r.stage == Stage::Aboard)
    }

    /// The parcel in the arms of crew member `id`.
    pub fn in_arms(&self, id: u32) -> Option<&Load> {
        self.loads
            .iter()
            .find(|l| l.who == id + 1 && l.place == Place::Arms)
    }

    /// The parcel standing on a crate.
    pub fn on_crate(&self, s: Spot) -> Option<&Load> {
        self.loads
            .iter()
            .find(|l| l.spot == s && l.place == Place::Crate)
    }

    /// Whether a parcel of this kind is aboard.
    pub fn carries(&self, k: Parcel) -> bool {
        self.loads
            .iter()
            .any(|l| l.kind == k && l.place == Place::Crate)
    }

    /// Whether a crate stands under a parcel, or is kept for one.
    pub fn keeps(&self, s: Spot) -> bool {
        self.loads.iter().any(|l| l.spot == s)
    }

    /// The parcel crew member `id` has to do with.
    fn of(&self, id: u32) -> Option<usize> {
        self.loads.iter().position(|l| l.who == id + 1)
    }
}

/// Guest bunks nobody has yet.
pub fn free_bunks(w: &World) -> usize {
    w.boat
        .count(Room::Bunk)
        .saturating_sub(w.fares.riders.len())
}

/// The crates with no parcel on them and none on the way.
pub fn free_crates(w: &World) -> Vec<Spot> {
    w.boat
        .cells
        .iter()
        .filter(|c| c.room == Room::Crate && !w.fares.keeps(c.spot()))
        .map(|c| c.spot())
        .collect()
}

/// What still waits at town `n`.
pub fn waiting(w: &World, n: u32) -> Vec<Offer> {
    let mut left: Vec<Offer> = offers(w.river.seed, n)
        .into_iter()
        .filter(|o| !w.fares.taken.contains(&o.id))
        .collect();
    friends::other_names(w, &mut left);
    friends::on_quay(w, n, &mut left);
    left
}

fn next_rider(w: &World, n: u32) -> Option<Offer> {
    if w.fares.no_riders || free_bunks(w) == 0 {
        return None;
    }
    waiting(w, n).into_iter().find(Offer::is_rider)
}

fn next_parcel(w: &World, n: u32) -> Option<Offer> {
    if w.fares.no_loads || free_crates(w).is_empty() {
        return None;
    }
    waiting(w, n).into_iter().find(|o| !o.is_rider())
}

/// Whether someone or something aboard is for town `n`, or one before it.
pub fn to_land(w: &World, n: u32) -> bool {
    w.fares.riders.iter().any(|r| r.to <= n) || w.fares.loads.iter().any(|l| l.to <= n)
}

/// Whether there is anything to take on at town `n` with room for it.
pub fn to_take(w: &World, n: u32) -> bool {
    next_rider(w, n).is_some() || next_parcel(w, n).is_some()
}

/// Whether somebody at town `n` wants a ride and there is a bunk for them.
pub fn rider_waits(w: &World, n: u32) -> bool {
    next_rider(w, n).is_some()
}

/// Whether the boat lies at a town by day where somebody wants a ride and
/// there is no bunk aboard, while there is still time to build one.
pub fn wants_bunk(w: &World) -> bool {
    w.moor.is_some_and(|m| !m.leaving)
        && crate::moor::stalls_open(w)
        && !w.fares.no_riders
        && w.boat.count(Room::Bunk) == 0
        && towns::here(w).is_some_and(|t| waiting(w, t.n).iter().any(Offer::is_rider))
}

/// Whether somebody on the quay of town `n` wants a ride, and the bunk for
/// them is marked out with its goods aboard: the boat waits while it is built.
pub fn bunk_to_come(w: &World, n: u32) -> bool {
    if w.fares.no_riders || free_bunks(w) > 0 {
        return false;
    }
    let ready = crate::plans::ready(&w.boat, &w.river, &w.plans);
    let bunk = w.plans.iter().any(|p| {
        let carried = (w.crew.iter())
            .filter(|m| m.site == p.id)
            .fold(w.stores, |sum, m| crate::plans::plus(&sum, &m.carry));
        let mut owed = p.owed();
        if owed.wood > 0 {
            // What they keep back for the leaks does not go into it.
            owed.wood += w.tuning.build.keep_wood;
        }
        p.tool == crate::build::Tool::Room(Room::Bunk)
            && !p.done()
            && ready.contains(&p.id)
            && carried.has(&owed)
    });
    bunk && waiting(w, n).iter().any(Offer::is_rider)
}

/// Whether a passenger is on the plank or on the way to it, so the boat waits.
pub fn on_the_move(w: &World) -> bool {
    w.fares.riders.iter().any(|r| r.stage != Stage::Aboard)
}

/// A parcel aboard for town `n` that nobody has gone to fetch from its crate.
fn to_carry_off(w: &World, n: u32) -> Option<usize> {
    w.fares
        .loads
        .iter()
        .position(|l| l.to <= n && l.who == 0 && l.place == Place::Crate)
}

/// Whether there is a parcel for one of the crew to carry at town `n`, off
/// the boat or, by day, onto it.
pub fn carrying_left(w: &World, n: u32, day: bool) -> bool {
    to_carry_off(w, n).is_some() || (day && next_parcel(w, n).is_some())
}

/// Gives crew member `i` a parcel to see to at town `n`, if there is one: one
/// to carry off, whose crate they walk to first, or one to fetch. Returns the
/// walk they start with, or `None` if there is nothing for them.
pub fn send(w: &mut World, i: usize, n: u32, gangway: Spot, day: bool) -> Option<Vec<Spot>> {
    let from = w.crew[i].cell();
    let who = w.crew[i].id + 1;
    if let Some(k) = to_carry_off(w, n) {
        let spot = w.fares.loads[k].spot;
        let path = beside(w, from, spot)?;
        w.fares.loads[k].who = who;
        return Some(path);
    }
    if !day {
        return None;
    }
    let o = next_parcel(w, n)?;
    let path = crew::walk_over(&w.boat, from, |s| s == gangway)?;
    let spot = free_crates(w).into_iter().next()?;
    let What::Parcel(kind) = o.what else {
        return None;
    };
    take(w, o.id);
    w.fares.loads.push(Load {
        offer: o.id,
        kind,
        from: n,
        to: o.to,
        pays: o.pays,
        place: Place::Quay,
        spot,
        who,
        late: false,
    });
    Some(path)
}

fn take(w: &mut World, offer: u32) {
    w.fares.taken.push(offer);
    if w.fares.taken.len() > 24 {
        w.fares.taken.remove(0);
    }
}

/// The walk from `from` to stand beside cell `s`.
fn beside(w: &World, from: Spot, s: Spot) -> Option<Vec<Spot>> {
    crew::walk_over(&w.boat, from, |t| {
        t.0 == s.0 && crate::boat::Boat::neighbours(s.1, s.2).contains(&(t.1, t.2))
    })
}

/// One of the crew stands by the crate of the parcel they were sent for:
/// they lift it. Returns whether they did, and so go on to the plank.
pub fn lift(w: &mut World, i: usize) -> bool {
    let id = w.crew[i].id;
    match w.fares.of(id) {
        Some(k) if w.fares.loads[k].place == Place::Crate => {
            w.fares.loads[k].place = Place::Arms;
            true
        }
        _ => false,
    }
}

/// Whether crew member `id` has a parcel to see to.
pub fn busy(w: &World, id: u32) -> bool {
    w.fares.of(id).is_some()
}

/// Where in town crew member `id` takes the parcel they have, or fetches the
/// one they were sent for.
pub fn goal(w: &World, id: u32, t: &Town) -> Option<Vec2> {
    let l = &w.fares.loads[w.fares.of(id)?];
    match l.place {
        Place::Quay => {
            let o = offers(w.river.seed, t.n)
                .into_iter()
                .find(|o| o.id == l.offer)?;
            Some(stand(w, t, o.along))
        }
        // The chandler's door, where parcels are handed in.
        Place::Arms if l.to <= t.n => Some(towns::market(&w.river, t, None)),
        _ => None,
    }
}

/// Where on a town's quay what waits there stands.
pub fn stand(w: &World, t: &Town, along: f32) -> Vec2 {
    towns::on_ground(&w.river, t, along, 9.0)
}

/// Crew member `i` has got where the parcel was to go or to be fetched from:
/// hands it in for its pay, or takes it up.
pub fn hand_over(w: &mut World, i: usize, t: &Town, at: Vec2, events: &mut Vec<Event>) {
    let id = w.crew[i].id;
    let Some(k) = w.fares.of(id) else { return };
    let l = w.fares.loads[k];
    let name = w.crew[i].name();
    match l.place {
        Place::Quay => {
            w.fares.loads[k].place = Place::Arms;
            events.push(Event::Loaded { x: at.x, y: at.y });
            let to = town_name(w, l.to);
            w.say(format!(
                "{name} takes on {} for {to}: {} coins there.",
                l.kind.name(),
                l.pays
            ));
        }
        Place::Arms if l.to <= t.n => {
            w.fares.loads.remove(k);
            w.fares.delivered += 1;
            paid(w, l.pays, at);
            events.push(Event::HandedIn { coins: l.pays });
            let how = if l.late { ", a town late" } else { "" };
            w.say(format!(
                "{name} hands in {} at {}{how}: {} coins.",
                l.kind.the(),
                t.name,
                l.pays
            ));
        }
        _ => {}
    }
}

/// Coins for a fare, into the purse and rising from `at`.
fn paid(w: &mut World, coins: u32, at: Vec2) {
    w.fares.earned += coins;
    w.purse.coins += coins;
    w.purse.earned += coins;
    w.purse.pops.push(CoinPop {
        pos: at + vec2(0.0, -12.0),
        amount: coins,
        age: 0,
        paid: false,
    });
}

/// Crew member `i` is back aboard: a parcel in their arms goes on to its
/// crate, and one they never got to stays on the quay for another day.
pub fn aboard(w: &mut World, i: usize) {
    let id = w.crew[i].id;
    let Some(k) = w.fares.of(id) else { return };
    let l = w.fares.loads[k];
    match l.place {
        Place::Quay => {
            w.fares.loads.remove(k);
            w.fares.taken.retain(|&o| o != l.offer);
        }
        Place::Crate => w.fares.loads[k].who = 0,
        Place::Arms => {
            let from = w.crew[i].cell();
            match beside(w, from, l.spot) {
                Some(path) => {
                    let m = &mut w.crew[i];
                    m.job = Job::Stow;
                    m.target = l.spot;
                    m.path = path;
                    m.work = 0;
                }
                None => set_down(&mut w.fares.loads[k]),
            }
        }
    }
}

fn set_down(l: &mut Load) {
    l.place = Place::Crate;
    l.who = 0;
}

/// Crew member `id` has set the parcel in their arms on its crate.
pub fn stowed(w: &mut World, id: u32) {
    if let Some(k) = w.fares.of(id) {
        set_down(&mut w.fares.loads[k]);
    }
}

pub fn town_name(w: &World, n: u32) -> &'static str {
    towns::of(w.river.seed, n).map_or("the next town", |t| t.name)
}

/// The passengers' part of a stop at town `t`: those whose town it is get
/// off, and by day those there is a bunk for come aboard.
pub fn step_stop(
    w: &mut World,
    moor: &Mooring,
    t: &Town,
    day: bool,
    speed: f32,
    events: &mut Vec<Event>,
) {
    // Off first: each picks up their bag and makes for the plank.
    let plank: Spot = (0, moor.gangway.0, moor.gangway.1);
    for k in 0..w.fares.riders.len() {
        let r = &w.fares.riders[k];
        if r.stage != Stage::Aboard || r.to > t.n {
            continue;
        }
        if friends::stays(w, k) {
            let r = &w.fares.riders[k];
            let (fare, at) = (r.fare, r.m.world(&w.boat));
            paid(w, fare, at);
            friends::stay(w, k, t.name, events);
            // The rest have their turn on the next step.
            break;
        }
        let r = &w.fares.riders[k];
        let path = crew::walk_over(&w.boat, r.m.cell(), |s| s == plank).unwrap_or_default();
        let r = &mut w.fares.riders[k];
        r.stage = Stage::Going;
        r.m.job = Job::Ashore;
        r.m.trip = Trip::Off;
        r.m.path = path;
        r.m.work = 0;
        r.m.target = plank;
    }
    if day
        && !moor.leaving
        && moor.age % APART == 1
        && let Some(o) = next_rider(w, t.n)
        && let What::Rider { trade, name, look } = o.what
    {
        take(w, o.id);
        let old = w.friends.knows(name, look);
        friends::boards(w, name, look);
        let mut m = crew::new_member(FIRST_ID + o.id, name, look, &w.boat);
        m.guest = true;
        m.joined = w.clock().0;
        m.job = Job::Ashore;
        m.trip = Trip::Back;
        m.land = Some(stand(w, t, o.along));
        w.fares.riders.push(Rider {
            offer: o.id,
            trade,
            from: t.n,
            to: o.to,
            fare: o.pays,
            stage: Stage::Coming,
            // They know what to look forward to.
            joy: if old { 0.5 } else { 0.3 },
            late: false,
            m,
        });
    }
    let deck = moor.deck_end(&w.boat);
    let mut off = Vec::new();
    for k in 0..w.fares.riders.len() {
        let r = &mut w.fares.riders[k];
        if r.stage == Stage::Aboard || !r.m.path.is_empty() {
            continue;
        }
        let m = &mut r.m;
        let Some(mut at) = m.land else {
            m.land = Some(deck);
            m.trip = Trip::Plank;
            continue;
        };
        match m.trip {
            Trip::Back => {
                if crate::moor::walk_ashore(&w.river, &mut at, moor.landing, speed) {
                    m.trip = Trip::Up;
                }
                m.land = Some(at);
            }
            Trip::Up => {
                if crate::moor::walk(&mut at, deck, speed) {
                    m.land = None;
                    m.floor = 0;
                    m.at = vec2(moor.gangway.0 as f32 + 0.5, moor.gangway.1 as f32 + 0.5);
                    m.job = Job::Free;
                    m.trip = Trip::Off;
                    r.stage = Stage::Aboard;
                    let (who, name) = (r.m.id, r.m.name());
                    let (num, look) = (r.m.name, r.m.look);
                    let (trade, to, fare) = (r.trade, r.to, r.fare);
                    let to = town_name(w, to);
                    events.push(Event::Boarded { who });
                    if w.friends.knows(num, look) {
                        w.friends.back += 1;
                        w.say(format!(
                            "{name} the {} is back! For {to} this time: {fare} coins there.",
                            trade.name()
                        ));
                    } else {
                        w.say(format!(
                            "{name}, {}, comes aboard for {to}: {fare} coins there.",
                            trade.a()
                        ));
                    }
                } else {
                    m.land = Some(at);
                }
            }
            _ => {
                if crate::moor::walk(&mut at, moor.landing, speed) {
                    off.push(k);
                }
                m.land = Some(at);
            }
        }
    }
    for k in off.into_iter().rev() {
        let r = w.fares.riders.remove(k);
        let at = r.m.land.unwrap_or(moor.landing);
        let tip = r.tip();
        w.fares.carried += 1;
        paid(w, r.fare + tip, at);
        events.push(Event::SetDown { fare: r.fare, tip });
        w.say(thanks(&r, t.name, tip));
        friends::set_down(w, &r, t);
        let side = if r.m.look.is_multiple_of(2) {
            -1.0
        } else {
            1.0
        };
        w.fares.gone.push(Gone {
            look: r.m.look,
            trade: r.trade,
            at,
            goal: towns::on_ground(&w.river, t, side * 34.0, 26.0),
            age: 0,
        });
    }
}

/// What the log says of a passenger set down.
fn thanks(r: &Rider, town: &str, tip: u32) -> String {
    let name = r.m.name();
    let fare = r.fare;
    if r.late {
        return format!("{name} gets off at {town}, a town late, and pays the {fare} coins.");
    }
    if tip * 3 >= fare {
        format!("{name} gets off at {town} beaming: {fare} coins and {tip} more for a fine trip.")
    } else if tip > 0 {
        format!("{name} gets off at {town} and pays {fare} coins, and {tip} more.")
    } else {
        format!("{name} gets off at {town} and pays {fare} coins.")
    }
}

/// Each step, wherever the boat is: those set down walk home, a town drifted
/// past becomes the next one on, and parcels nobody has a hand to are put
/// where they belong.
pub fn step(w: &mut World, events: &mut Vec<Event>) {
    for g in &mut w.fares.gone {
        g.age += 1;
        if g.age > WAVES {
            let d = g.goal - g.at;
            let len = d.length();
            if len > 0.5 {
                g.at += d * (0.4 / len).min(1.0);
            }
        }
    }
    w.fares
        .gone
        .retain(|g| g.at.distance(g.goal) > 1.0 && g.age < 3000);
    if w.moor.is_none() {
        // Somebody the save or a change of plan left between the boat and the
        // quay: aboard if they were getting off, or left to wait if not on yet.
        let mut stays = Vec::new();
        for r in &mut w.fares.riders {
            match r.stage {
                Stage::Aboard => {}
                Stage::Going => {
                    r.stage = Stage::Aboard;
                    r.m.land = None;
                    r.m.job = Job::Free;
                    r.m.trip = Trip::Off;
                }
                Stage::Coming => stays.push(r.offer),
            }
        }
        w.fares.riders.retain(|r| !stays.contains(&r.offer));
        w.fares.taken.retain(|o| !stays.contains(o));
        overshot(w);
    }
    // A parcel whose carrier has been called to something else.
    for k in 0..w.fares.loads.len() {
        let l = w.fares.loads[k];
        if l.who == 0 {
            continue;
        }
        let job = w.member(l.who - 1).map(|m| m.job);
        if !matches!(job, Some(Job::Ashore | Job::Stow)) {
            match l.place {
                Place::Quay => {}
                _ => set_down(&mut w.fares.loads[k]),
            }
        }
    }
    let lost: Vec<u32> = w
        .fares
        .loads
        .iter()
        .filter(|l| {
            l.place == Place::Quay
                && !matches!(w.member(l.who.wrapping_sub(1)), Some(m) if m.job == Job::Ashore)
        })
        .map(|l| l.offer)
        .collect();
    if !lost.is_empty() {
        w.fares.loads.retain(|l| !lost.contains(&l.offer));
        w.fares.taken.retain(|o| !lost.contains(o));
    }
    if w.tick.is_multiple_of(60) {
        enjoy(w);
    }
    // Once a day, from six; a voyage begins with the hens already done.
    let (day, hour) = w.clock();
    if w.fares.laid == 0 {
        w.fares.laid = day;
    }
    if w.fares.laid < day && hour >= 6.0 {
        w.fares.laid = day;
        eggs(w, events);
        goat(w);
        crate::comforts::lay(w);
    }
}

/// Those whose town has gone by ride on to the next one.
fn overshot(w: &mut World) {
    if w.fares.riders.is_empty() && w.fares.loads.is_empty() {
        return;
    }
    let x = w.boat.center().x;
    let seed = w.river.seed;
    let past = |to: u32| towns::of(seed, to).is_some_and(|t| x > t.quay().1);
    let mut said = Vec::new();
    for r in &mut w.fares.riders {
        if past(r.to) {
            let was = r.to;
            r.to += 2;
            r.late = true;
            said.push((r.m.name().to_string(), was, r.to));
        }
    }
    for l in &mut w.fares.loads {
        if past(l.to) {
            let was = l.to;
            l.to += 2;
            if !l.late {
                l.pays = (l.pays * 2).div_ceil(3);
            }
            l.late = true;
            let the = l.kind.the();
            said.push((
                format!("{}{}", the[..1].to_uppercase(), &the[1..]),
                was,
                l.to,
            ));
        }
    }
    for (who, was, to) in said {
        let line = format!(
            "{} has gone by. {who} will go ashore at {}.",
            town_name(w, was),
            town_name(w, to)
        );
        w.say(line);
    }
}

/// What the passengers and parcels aboard do for everyone.
pub fn help(w: &World, h: &mut crew::Help) {
    let f = &w.fares;
    if f.aboard(Trade::Angler) {
        h.fish += 18;
    }
    if f.aboard(Trade::Carpenter) {
        h.craft += 25;
    }
    if f.aboard(Trade::Doctor) {
        h.sleep *= 1.2;
    }
    if f.aboard(Trade::Painter) {
        h.awake *= 1.15;
    }
    if f.aboard(Trade::Fiddler) {
        h.tune *= 2.0;
    }
    if f.aboard(Trade::Cook) {
        h.meal += 0.1;
    }
}

/// How fast the planters grow, in hundredths of the usual: a gardener tends
/// them, and bees are at the flowers.
pub fn green(w: &World) -> u32 {
    let mut pace = 100;
    if w.fares.aboard(Trade::Gardener) {
        pace += 25;
    }
    if w.fares.carries(Parcel::Bees) {
        pace += 10;
    }
    pace
}

/// What the towns pay `m` for `coins` worth of goods: more for someone who
/// knows how to sell, and with a merchant aboard to talk them up.
pub fn haggle(w: &World, m: &Member, coins: u32) -> u32 {
    let mut pays = 100 + 4 * u32::from(m.skills.level(crate::growth::Skill::Trading));
    if w.fares.aboard(Trade::Merchant) {
        pays += 10;
    }
    (coins * pays).div_ceil(100)
}

/// The goat's morning: some milk, and what it ate that it should not have.
fn goat(w: &mut World) {
    let Some(l) = (w.fares.loads.iter())
        .find(|l| l.kind == Parcel::Goat && l.place == Place::Crate)
        .copied()
    else {
        return;
    };
    let caps = crate::stores::caps(&w.boat);
    let milk = w.stores.add(Good::Food, 1, &caps);
    if milk > 0 {
        w.flotsam.popups.push(crate::flotsam::Popup {
            pos: w.boat.cell_rect(l.spot.1, l.spot.2).center(),
            good: Good::Food,
            amount: milk,
            age: 0,
        });
    }
    let h = hash(l.offer, w.clock().0);
    let name = match w.crew.len() {
        0 => "somebody",
        n => w.crew[(h >> 8) as usize % n].name(),
    };
    let town = town_name(w, l.to);
    let line = match h % 8 {
        0 => format!("The goat has eaten the end off {name}'s scarf."),
        1 if milk > 0 => format!("The goat gave some milk, and ate {name}'s breakfast."),
        2 => format!("{name} wakes up nose to nose with the goat."),
        3 => "The goat has eaten yesterday's page of the log.".to_string(),
        4 => format!("The goat has eaten its label. It said {town}."),
        5 => format!("{name} and the goat have looked at each other for an hour."),
        6 => "The goat has eaten most of the mop.".to_string(),
        _ => format!("The goat has one of {name}'s socks and will not say which."),
    };
    w.say(line);
}

/// The hens in the coops lay, an egg each by morning.
fn eggs(w: &mut World, events: &mut Vec<Event>) {
    let coops: Vec<Load> = w
        .fares
        .loads
        .iter()
        .filter(|l| l.kind == Parcel::Hens && l.place == Place::Crate)
        .copied()
        .collect();
    let caps = crate::stores::caps(&w.boat);
    let mut laid = 0;
    for l in coops {
        if w.stores.add(Good::Food, 1, &caps) == 0 {
            break;
        }
        laid += 1;
        let pos = w.boat.cell_rect(l.spot.1, l.spot.2).center();
        w.flotsam.popups.push(crate::flotsam::Popup {
            pos,
            good: Good::Food,
            amount: 1,
            age: 0,
        });
        events.push(Event::Egg { x: pos.x, y: pos.y });
    }
    match laid {
        0 => {}
        1 => w.say("The hens have laid: an egg for breakfast."),
        n => w.say(format!("The hens have laid: {n} eggs for breakfast.")),
    }
}

/// Once a second, what the trip is like for each passenger: a bunk at night, a
/// full stomach, company, a clean deck and something to look at.
fn enjoy(w: &mut World) {
    let day = w.tuning.day.length.max(1) as f32 / 60.0;
    let sights = w.landmark_near();
    // Everyone likes a cat beside them.
    let cat = (w.cat.as_ref())
        .filter(|c| c.there())
        .map(|c| (c.floor, c.at));
    let deck: Vec<u32> = w
        .boat
        .cells
        .iter()
        .filter(|c| c.room == Room::Deck)
        .map(|c| u32::from(c.dirt))
        .collect();
    let flowers = w.boat.count(Room::Flowers).min(3) as f32;
    let clean = deck.iter().sum::<u32>() < 8 * deck.len().max(1) as u32;
    for r in &mut w.fares.riders {
        if r.stage != Stage::Aboard {
            continue;
        }
        let m = &r.m;
        let settled = m.path.is_empty();
        let in_bunk = settled
            && m.job == Job::Sleep
            && w.boat
                .cell(m.floor, m.cell().1, m.cell().2)
                .is_some_and(|c| c.room == Room::Bunk);
        // Shares of the whole scale a day of each is worth.
        let mut gain = 0.0;
        if in_bunk {
            gain += 0.5;
            // A lantern to read by, and no work next door.
            let s = m.cell();
            for p in [crate::pairs::Pair::GuestRoom, crate::pairs::Pair::QuietBed] {
                if crate::pairs::partner(&w.boat, p, s).is_some() {
                    gain += 0.4;
                }
            }
        }
        if settled && m.job == Job::Gather {
            gain += 1.6;
        }
        if settled && m.job == Job::Dine {
            gain += 2.5;
        }
        if settled && matches!(m.job, Job::Pastime(_)) {
            gain += 0.3;
        }
        if sights {
            gain += 0.4;
        }
        if cat.is_some_and(|c| c.0 == m.floor && (m.at - c.1).length() < 1.6) {
            gain += 0.5;
        }
        if clean {
            gain += 0.1;
        }
        gain += 0.1 * flowers;
        if settled && m.job == Job::Pastime(crate::chores::Pastime::Bath) {
            gain += 2.0;
        }
        if m.food < 0.1 || m.water < 0.1 {
            gain -= 1.0;
        }
        r.joy = (r.joy + gain / day).clamp(0.0, 1.0);
    }
}

/// Everyone has slept the night through, `share` of a day: the passengers too,
/// in their bunks.
pub fn slept(w: &mut World, share: f32) {
    for r in &mut w.fares.riders {
        r.m.rest = 1.0;
        r.joy = (r.joy + 0.6 * share).min(1.0);
    }
}

/// The boat casts off from town `t`: the log tells, once a town, of people
/// left on the quay for want of a bunk, or parcels for want of a crate.
pub fn left_behind(w: &mut World, t: &Town) {
    if w.fares.left_at > t.n {
        return;
    }
    w.fares.left_at = t.n + 1;
    let left = waiting(w, t.n);
    let riders = left.iter().filter(|o| o.is_rider()).count();
    let parcels = left.len() - riders;
    let line = if riders > 0 && !w.fares.no_riders && free_bunks(w) == 0 {
        w.fares.left_tick = w.tick;
        if w.boat.count(Room::Bunk) == 0 {
            "Folk on the quay wanted a ride, and we have no guest bunk.".to_string()
        } else if riders == 1 {
            format!(
                "Every guest bunk is taken: one is left waiting at {}.",
                t.name
            )
        } else {
            format!(
                "Every guest bunk is taken: {riders} are left waiting at {}.",
                t.name
            )
        }
    } else if parcels > 0 && !w.fares.no_loads && w.fares.loads.is_empty() {
        if w.boat.count(Room::Crate) > 0 {
            // There was room: the boat left before they were fetched.
            return;
        }
        "Parcels wait on the quay, and we have no crate to stand them on.".to_string()
    } else if parcels > 0 && !w.fares.no_loads && free_crates(w).is_empty() {
        "Every crate has a parcel on it: the rest wait on the quay.".to_string()
    } else {
        return;
    };
    w.say(line);
}

/// What holds at the end of every step: a bunk for each passenger, and each
/// parcel on a crate of its own, in someone's arms or still on the quay.
pub fn check(w: &World) -> Result<(), String> {
    let f = &w.fares;
    if f.riders.len() > w.boat.count(Room::Bunk) {
        return Err(format!(
            "{} passengers and {} bunks",
            f.riders.len(),
            w.boat.count(Room::Bunk)
        ));
    }
    for (i, l) in f.loads.iter().enumerate() {
        let on = w.boat.cell(l.spot.0, l.spot.1, l.spot.2);
        if on.is_none_or(|c| c.room != Room::Crate) {
            return Err(format!("{} has no crate at {:?}", l.kind.name(), l.spot));
        }
        if f.loads[i + 1..].iter().any(|o| o.spot == l.spot) {
            return Err(format!("two parcels for the crate at {:?}", l.spot));
        }
        if l.place == Place::Arms && w.member(l.who.wrapping_sub(1)).is_none() {
            return Err(format!("{} is in nobody's arms", l.kind.name()));
        }
    }
    Ok(())
}
