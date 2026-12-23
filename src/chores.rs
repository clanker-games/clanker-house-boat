//! What the crew do when nothing presses: chores that keep the boat, scrubbing
//! the deck first of all, and pastimes on a slow stretch. A chore comes from the
//! state of the boat, boards that have got dirty, a bed left unmade, a planter
//! not watered today, so someone walks there, sees to it and it shows. Neither
//! builds, buys or uses anything up, and both give way to needs, leaks,
//! carrying and building, and a stop at the bank.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::World;
use crate::boat::{Boat, BoatCell, Room};
use crate::crew::{Deed, GROWN, Job, Member, Ship, Spot, standable, walk_to};
use crate::growth;
use crate::river::hash3;
use crate::weather::{Season, Weather};

/// Work that keeps the boat, picked from the state of a cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Chore {
    /// Mopping boards that boots, mud and fish have dirtied.
    Scrub,
    /// Sweeping fallen leaves or snow off boards under the open sky.
    Sweep,
    /// Making a bed that was slept in.
    Bed,
    /// Watering a planter from the can.
    Water,
    /// Wiping a lantern's glass before the evening.
    Lantern,
    /// Raking out the stove.
    Stove,
    /// Mending the net by the rods.
    Nets,
    /// Restacking a crate, a barrel or a store.
    Stow,
    /// Hanging the washing out of a morning.
    HangOut,
    /// Taking it in before the evening.
    TakeIn,
    /// Fetching the eggs out of the coop.
    Eggs,
}

/// Something to pass the time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Pastime {
    Read,
    Whittle,
    /// Cards with whoever sits down opposite; patience till someone does.
    Cards,
    /// Sitting on the edge of the deck with their feet in the river.
    Paddle,
    /// Looking downstream through a spyglass.
    Spyglass,
    /// Dozing in the sun.
    Nap,
    /// A fuss of the ship's dog.
    Dog,
    /// Sitting down by someone for a talk.
    Chat,
    /// A soak in the bath.
    Bath,
}

impl Pastime {
    pub const ALL: [Pastime; 9] = [
        Pastime::Read,
        Pastime::Whittle,
        Pastime::Cards,
        Pastime::Paddle,
        Pastime::Spyglass,
        Pastime::Nap,
        Pastime::Dog,
        Pastime::Chat,
        Pastime::Bath,
    ];
}

/// Boards this dirty get cleaned; the marks show from a little before.
pub const DIRTY: u8 = 14;
/// As dirty as boards get.
const FILTHY: u8 = 60;
/// Dirt a trip ashore brings back on the boots, and a fish leaves by the rods.
pub const MUD: u8 = 8;
pub const SCALES: u8 = 3;
/// Steps the boards stay wet from the mop.
pub const WET: u16 = 900;
/// Boards cleaned in one go.
const STRETCH: u32 = 6;
/// What a watered planter gains: a fortieth of a day's growth.
const WATERED: u32 = 90;

/// The day as the crew see it, for picking what to do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Today {
    pub day: u32,
    pub hour: f32,
    pub weather: Weather,
    pub season: Season,
    /// Where the ship's dog is, or is trotting to.
    pub dog: Option<Spot>,
    /// The deck cell the snowman stands on.
    pub snowman: Option<(i32, i32)>,
}

impl Today {
    pub fn of(w: &World) -> Today {
        let (day, hour) = w.clock();
        Today {
            day,
            hour,
            weather: w.weather(),
            season: w.season(),
            dog: w
                .pet
                .as_ref()
                .map(|p| (0, p.to.x.floor() as i32, p.to.y.floor() as i32)),
            snowman: crate::boat_draw::snowman_cell(w),
        }
    }

    /// Dry, and not blowing a storm.
    fn fair(&self) -> bool {
        !self.weather.wet()
    }

    /// Whether washing dries today.
    pub fn drying(&self) -> bool {
        matches!(self.weather, Weather::Clear | Weather::Cloudy) && self.season != Season::Winter
    }
}

impl Chore {
    /// Steps it takes; for the boards, each one.
    pub fn steps(self) -> u32 {
        match self {
            Chore::Scrub => 240,
            Chore::Sweep => 180,
            Chore::Bed | Chore::Water | Chore::Lantern => 300,
            Chore::Stove | Chore::Stow | Chore::HangOut | Chore::TakeIn => 420,
            Chore::Nets => 900,
            Chore::Eggs => 200,
        }
    }

    /// Whether it is done standing on the cell, not beside it.
    fn on_it(self) -> bool {
        matches!(
            self,
            Chore::Scrub | Chore::Sweep | Chore::Nets | Chore::HangOut | Chore::TakeIn
        )
    }

    /// In words of at most 20 letters, to fit the crew panel.
    pub fn verb(self) -> &'static str {
        match self {
            Chore::Scrub => "scrubbing the deck",
            Chore::Sweep => "sweeping the deck",
            Chore::Bed => "making the bed",
            Chore::Water => "watering the plants",
            Chore::Lantern => "wiping the lantern",
            Chore::Stove => "raking out the stove",
            Chore::Nets => "mending the net",
            Chore::Stow => "tidying the stores",
            Chore::HangOut => "hanging out washing",
            Chore::TakeIn => "taking in washing",
            Chore::Eggs => "fetching the eggs",
        }
    }
}

/// Whether nothing covers the cell.
pub fn open_sky(boat: &Boat, s: Spot) -> bool {
    !boat.has(s.0 + 1, s.1, s.2)
}

/// Whether a cell's boards show dirt.
fn soils(room: Room) -> bool {
    matches!(room, Room::Deck | Room::Fishing)
}

/// The deck cells washing is hung over: the odd one, and on a boat with none
/// of those, one that suits.
pub fn washing_cells(boat: &Boat) -> Vec<Spot> {
    let pick = |s: Spot| hash3(s.1 as u32, s.2 as u32, 0x1A0D + u32::from(s.0));
    let deck = || {
        boat.cells
            .iter()
            .filter(|c| c.room == Room::Deck)
            .map(BoatCell::spot)
    };
    let odd: Vec<Spot> = deck().filter(|&s| pick(s).is_multiple_of(17)).collect();
    if !odd.is_empty() {
        return odd;
    }
    deck()
        .filter(|&s| open_sky(boat, s))
        .min_by_key(|&s| pick(s))
        .into_iter()
        .collect()
}

/// Whether there is washing on the line over this cell now.
pub fn washing_out(c: &BoatCell, today: &Today) -> bool {
    c.room == Room::Deck
        && c.tended > 0
        && c.tended == today.day
        && today.drying()
        && today.hour < 18.0
}

/// The chore a cell is due, if any.
pub fn due(boat: &Boat, c: &BoatCell, today: &Today, washing: &[Spot]) -> Option<Chore> {
    let at = |from: f32, to: f32| (from..to).contains(&today.hour);
    let since = today.day.saturating_sub(c.tended);
    let open = open_sky(boat, c.spot());
    match c.room {
        Room::Bed | Room::Bunk => {
            return (c.dirt > 0 && at(6.0, 13.0)).then_some(Chore::Bed);
        }
        Room::Coop => return (c.fill > 0 && at(6.5, 18.0)).then_some(Chore::Eggs),
        Room::Flowers => {
            let dry = since >= 1 && today.season != Season::Winter;
            return (dry && !(today.weather.wet() && open) && at(8.0, 18.0))
                .then_some(Chore::Water);
        }
        Room::Planter => {
            let thirsty = since >= 1
                && c.fill < GROWN
                && today.season != Season::Winter
                && !(today.weather.wet() && open);
            return (thirsty && at(8.0, 18.0)).then_some(Chore::Water);
        }
        Room::Lantern => return (since >= 1 && at(14.5, 18.5)).then_some(Chore::Lantern),
        Room::Stove => return (since >= 1 && at(9.0, 17.0)).then_some(Chore::Stove),
        Room::Fishing if since >= 2 && c.dirt < DIRTY && at(8.0, 17.0) && today.fair() => {
            return Some(Chore::Nets);
        }
        r if r.stows() || r == Room::Barrel => {
            return (since >= 3 && at(8.0, 18.0)).then_some(Chore::Stow);
        }
        _ => {}
    }
    if washing.contains(&c.spot()) {
        if washing_out(c, today) && at(14.5, 18.0) {
            return Some(Chore::TakeIn);
        }
        if since >= 1 && today.drying() && at(7.0, 12.0) {
            return Some(Chore::HangOut);
        }
    }
    // The rain sees to boards under the open sky; those under another floor
    // can wait longer.
    let enough = if open { DIRTY } else { DIRTY * 2 };
    if !soils(c.room) || c.dirt < enough || (today.weather.wet() && open) {
        return None;
    }
    Some(cleaning(open, today.season))
}

/// How boards are cleaned: leaves and snow are swept, the rest is mopped.
fn cleaning(open: bool, season: Season) -> Chore {
    if open && matches!(season, Season::Autumn | Season::Winter) {
        Chore::Sweep
    } else {
        Chore::Scrub
    }
}

/// Whether someone else is seeing to `s`.
fn taken(others: &[Member], s: Spot) -> bool {
    others
        .iter()
        .any(|o| o.target == s && (o.job.idle() || o.job == Job::Fish))
}

/// Whether standing at `s` is where to do `chore` to cell `t`: on it or beside
/// it, and only to make a bed on another bed.
fn at_hand(boat: &Boat, chore: Chore, t: Spot, s: Spot) -> bool {
    if chore.on_it() {
        return s == t;
    }
    let on_a_bed = boat
        .cell(s.0, s.1, s.2)
        .is_some_and(|c| matches!(c.room, Room::Bed | Room::Bunk));
    s.0 == t.0
        && Boat::neighbours(t.1, t.2).contains(&(s.1, s.2))
        && (!on_a_bed || chore == Chore::Bed)
}

/// Sets `m` to the nearest chore that is due, the washing and the eggs before
/// the rest. Now and then, with some left to do, they put it off for a pastime. Returns whether there is one in hand.
pub fn take_chore(m: &mut Member, others: &[Member], ship: &mut Ship) -> bool {
    let boat = &*ship.boat;
    let washing = washing_cells(boat);
    let dues: Vec<(Chore, Spot)> = boat
        .cells
        .iter()
        .filter_map(|c| due(boat, c, &ship.today, &washing).map(|k| (k, c.spot())))
        .filter(|&(_, s)| !taken(others, s))
        .collect();
    if dues.is_empty() || ship.rng.u32() % 10 < 3 {
        return false;
    }
    let from = m.cell();
    let walk = |wash: bool| {
        walk_to(boat, from, |s| {
            dues.iter().any(|&(k, t)| {
                at_hand(boat, k, t, s)
                    && (!wash || matches!(k, Chore::HangOut | Chore::TakeIn | Chore::Eggs))
            })
        })
    };
    // The washing and the eggs first: they want the best of the day.
    let Some(path) = walk(true).or_else(|| walk(false)) else {
        return false;
    };
    let end = path.last().copied().unwrap_or(from);
    let Some(&(chore, target)) = dues.iter().find(|&&(k, t)| at_hand(boat, k, t, end)) else {
        return false;
    };
    m.job = Job::Chore(chore);
    m.target = target;
    m.path = path;
    m.work = 0;
    m.spell = 0;
    true
}

/// Whether what a chore or a pastime is about is still there.
pub fn still_there(cell: &BoatCell, job: Job) -> bool {
    match job {
        Job::Chore(Chore::Bed) => matches!(cell.room, Room::Bed | Room::Bunk),
        Job::Chore(Chore::Water) => matches!(cell.room, Room::Planter | Room::Flowers),
        Job::Chore(Chore::Eggs) => cell.room == Room::Coop,
        Job::Pastime(Pastime::Bath) => cell.room == Room::Tub,
        Job::Chore(Chore::Lantern) => cell.room == Room::Lantern,
        Job::Chore(Chore::Stove) => cell.room == Room::Stove,
        Job::Chore(Chore::Nets) => cell.room == Room::Fishing,
        Job::Chore(Chore::Stow) => cell.room.stows() || cell.room == Room::Barrel,
        _ => cell.room.walkable(),
    }
}

/// One step at a chore, once there. Boards are cleaned one after another, the
/// next one along, up to a few in a go.
pub fn work(m: &mut Member, others: &[Member], ship: &mut Ship, chore: Chore) -> Option<Deed> {
    let rub = matches!(chore, Chore::Scrub | Chore::Sweep) && m.work % 70 == 30;
    if m.work < chore.steps() * 100 / growth::pace(m, growth::Skill::Upkeep) {
        return rub.then_some(Deed::Rubbed(chore));
    }
    m.work = 0;
    m.job = Job::Free;
    let (f, c, r) = m.target;
    let today = ship.today;
    if let Some(cell) = ship.boat.cell_mut(f, c, r) {
        match chore {
            Chore::Scrub => {
                cell.dirt = 0;
                cell.wet = WET;
            }
            Chore::Sweep | Chore::Bed => cell.dirt = 0,
            Chore::Water => {
                if cell.room == Room::Planter {
                    cell.fill = (cell.fill + WATERED).min(GROWN);
                }
                cell.tended = today.day;
            }
            Chore::TakeIn => cell.tended = 0,
            // The eggs go to the larder from here (`comforts::gather`).
            Chore::Eggs => {}
            Chore::Lantern | Chore::Stove | Chore::Nets | Chore::Stow | Chore::HangOut => {
                cell.tended = today.day;
            }
        }
    }
    m.spell += 1;
    // On to the next boards, unless there is something better to do.
    if matches!(chore, Chore::Scrub | Chore::Sweep) && m.spell < STRETCH && ship.ready.is_empty() {
        let boat = &*ship.boat;
        let worth = |s: Spot| {
            boat.cell(s.0, s.1, s.2).is_some_and(|x| {
                soils(x.room)
                    && x.dirt >= DIRTY / 2
                    && cleaning(open_sky(boat, s), today.season) == chore
            }) && !taken(others, s)
        };
        if let Some(path) = walk_to(boat, m.cell(), worth).filter(|p| p.len() <= 3)
            && let Some(&next) = path.last()
        {
            m.job = Job::Chore(chore);
            m.target = next;
            m.path = path;
        }
    }
    Some(Deed::Did(chore))
}

/// Open boards to sit down on: under the sky first, clear of the others, the
/// washing and the snowman.
fn seats(boat: &Boat, others: &[Member], today: &Today) -> Vec<Spot> {
    let free = |c: &&BoatCell| {
        c.room == Room::Deck
            && !taken(others, c.spot())
            && !washing_out(c, today)
            && !(c.floor == 0 && today.snowman == Some((c.col, c.row)))
    };
    let all: Vec<Spot> = boat.cells.iter().filter(free).map(BoatCell::spot).collect();
    let open: Vec<Spot> = all.iter().copied().filter(|&s| open_sky(boat, s)).collect();
    if open.is_empty() { all } else { open }
}

/// Someone sitting at cards with nobody opposite, and long enough still to go
/// to be worth joining.
fn dealt(others: &[Member]) -> Option<&Member> {
    others.iter().find(|o| {
        o.job == Job::Pastime(Pastime::Cards)
            && o.path.is_empty()
            && o.work + 400 < o.spell
            && opponent(o, others).is_none()
    })
}

/// Someone at something quiet, with the cards out near them and nobody to play
/// against: now and then they put it down and sit opposite. Returns whether
/// they do.
pub fn join_cards(m: &mut Member, others: &[Member], ship: &mut Ship) -> bool {
    let quiet = match m.job {
        Job::Pastime(p) => !matches!(p, Pastime::Cards | Pastime::Chat) && m.path.is_empty(),
        Job::Wander | Job::Free => true,
        _ => false,
    };
    // Between two jobs they look round once; at something, every so often.
    let looks = m.job == Job::Free || (ship.tick + u64::from(m.id) * 37).is_multiple_of(150);
    if !quiet || !looks {
        return false;
    }
    let Some(o) = dealt(others).filter(|_| ship.rng.u32().is_multiple_of(2)) else {
        return false;
    };
    let sit = seats(ship.boat, others, &ship.today);
    let (f, c, r) = o.target;
    let opposite: Vec<Spot> = [(f, c + 1, r), (f, c - 1, r)]
        .into_iter()
        .filter(|s| sit.contains(s))
        .collect();
    let left = o.spell - o.work;
    let from = m.cell();
    !opposite.is_empty()
        && start(
            m,
            ship.boat,
            from,
            Pastime::Cards,
            &opposite,
            left,
            ship.rng,
        )
}

/// Who `m` is playing cards with: the one sitting beside them at it too.
pub fn opponent<'a>(m: &Member, all: impl IntoIterator<Item = &'a Member>) -> Option<&'a Member> {
    let cards = Job::Pastime(Pastime::Cards);
    all.into_iter().find(|o| {
        o.id != m.id
            && m.job == cards
            && o.job == cards
            && o.target.0 == m.target.0
            && o.target.2 == m.target.2
            && (o.target.1 - m.target.1).abs() == 1
    })
}

/// Who `m` is having a talk with: whoever sits right beside them, at
/// something quiet or at the talk too.
pub fn listener<'a>(m: &Member, all: impl IntoIterator<Item = &'a Member>) -> Option<&'a Member> {
    if m.job != Job::Pastime(Pastime::Chat) || !m.path.is_empty() {
        return None;
    }
    let near = |o: &&Member| {
        o.id != m.id
            && o.path.is_empty()
            && o.target.0 == m.target.0
            && (o.target.1 - m.target.1).abs() + (o.target.2 - m.target.2).abs() == 1
            && matches!(o.job, Job::Pastime(_) | Job::Fish)
    };
    all.into_iter().filter(near).min_by_key(|o| o.id)
}

/// Sets `m` to a pastime that suits the day and the boat, not the one they did
/// last, and their own favorite twice as often. Returns whether they found one;
/// if not they look at the view, as they sometimes choose to anyway.
pub fn take_pastime(m: &mut Member, others: &[Member], ship: &mut Ship) -> bool {
    let boat = &*ship.boat;
    let today = ship.today;
    if today.weather == Weather::Storm {
        return false;
    }
    let from = m.cell();
    let sit = seats(boat, others, &today);
    let mut choices: Vec<(Pastime, Vec<Spot>)> = Vec::new();
    // Someone has the cards out: a chair opposite is hard to pass up.
    if let Some(o) = dealt(others)
        && ship.rng.u32() % 10 < 7
    {
        let (f, c, r) = o.target;
        let opposite: Vec<Spot> = [(f, c + 1, r), (f, c - 1, r)]
            .into_iter()
            .filter(|s| sit.contains(s))
            .collect();
        let left = o.spell - o.work;
        if !opposite.is_empty() && start(m, boat, from, Pastime::Cards, &opposite, left, ship.rng) {
            return true;
        }
    }
    // Or someone sits quietly by themselves: now and then they join them.
    if m.last != Some(Pastime::Chat)
        && ship.rng.u32() % 10 < if favorite(m) == Pastime::Chat { 6 } else { 4 }
        && let Some(o) = growth::chat_with(m, others, ship.bonds, ship.rng)
    {
        let (f, c, r) = o.target;
        let beside: Vec<Spot> = Boat::neighbours(c, r)
            .into_iter()
            .map(|(c, r)| (f, c, r))
            .filter(|s| sit.contains(s))
            .collect();
        let left = if o.job == Job::Fish {
            900
        } else {
            o.spell - o.work
        };
        if !beside.is_empty() && start(m, boat, from, Pastime::Chat, &beside, left, ship.rng) {
            return true;
        }
    }
    let warm = today.season != Season::Winter;
    let fine = matches!(today.weather, Weather::Clear | Weather::Cloudy);
    for p in Pastime::ALL {
        let spots: Vec<Spot> = match p {
            // By the bookshelf, where there is one.
            Pastime::Read => {
                let by: Vec<Spot> = (sit.iter().copied())
                    .filter(|&s| crate::comforts::shelf_by(boat, s).is_some())
                    .collect();
                if by.is_empty() { sit.clone() } else { by }
            }
            Pastime::Whittle => sit.clone(),
            Pastime::Bath if fine || today.season != Season::Winter => boat
                .cells
                .iter()
                .filter(|c| c.room == Room::Tub && !taken(others, c.spot()))
                .map(BoatCell::spot)
                .collect(),
            // With room for another to sit down opposite.
            Pastime::Cards => sit
                .iter()
                .copied()
                .filter(|&(f, c, r)| sit.contains(&(f, c + 1, r)) || sit.contains(&(f, c - 1, r)))
                .collect(),
            Pastime::Paddle if warm && fine => sit
                .iter()
                .copied()
                .filter(|&(f, c, r)| f == 0 && !boat.has(0, c, r + 1))
                .collect(),
            Pastime::Nap if warm && fine && (12.0..17.0).contains(&today.hour) => sit.clone(),
            Pastime::Spyglass if today.fair() => boat
                .cells
                .iter()
                .filter(|c| {
                    c.room.walkable()
                        && !matches!(c.room, Room::Bed | Room::Bunk)
                        && open_sky(boat, c.spot())
                        && !boat.has(c.floor, c.col + 1, c.row)
                        && !taken(others, c.spot())
                })
                .map(BoatCell::spot)
                .collect(),
            Pastime::Dog => today.dog.into_iter().collect(),
            // A talk was offered above.
            _ => Vec::new(),
        };
        if spots.is_empty() || m.last == Some(p) {
            continue;
        }
        choices.push((p, spots.clone()));
        // The afternoon is short, and made for a nap.
        // And a bath is not to be missed.
        if favorite(m) == p || matches!(p, Pastime::Nap | Pastime::Bath) {
            choices.push((p, spots));
        }
    }
    // One time in eight or so they just look at the river.
    let k = ship.rng.index(choices.len() + 1);
    let Some((p, spots)) = choices.into_iter().nth(k) else {
        return false;
    };
    let long = 600 + ship.rng.range_i32(0, 600) as u32;
    start(m, boat, from, p, &spots, long, ship.rng)
}

/// What each of them likes best, from their looks.
pub fn favorite(m: &Member) -> Pastime {
    Pastime::ALL[(m.look / 7 + m.id) as usize % Pastime::ALL.len()]
}

/// Sits `m` down to `p` at one of `spots` for `long` steps, if there is a way.
fn start(
    m: &mut Member,
    boat: &Boat,
    from: Spot,
    p: Pastime,
    spots: &[Spot],
    long: u32,
    rng: &mut Rng,
) -> bool {
    let target = spots[rng.index(spots.len())];
    let by = |s: Spot| {
        if matches!(p, Pastime::Dog | Pastime::Bath) {
            s.0 == target.0 && Boat::neighbours(target.1, target.2).contains(&(s.1, s.2))
        } else {
            s == target
        }
    };
    let Some(path) =
        walk_to(boat, from, by).filter(|_| p == Pastime::Bath || standable(boat, target))
    else {
        return false;
    };
    m.job = Job::Pastime(p);
    m.last = Some(p);
    m.target = target;
    m.path = path;
    m.work = 0;
    m.spell = if p == Pastime::Dog { long / 2 } else { long };
    true
}

/// One step at a pastime: the first tells of it, and it ends with its time.
pub fn pass_time(m: &mut Member, p: Pastime) -> Option<Deed> {
    if m.work >= m.spell {
        m.job = Job::Free;
    }
    (m.work == 1).then_some(Deed::SatDown(p))
}

/// Boots on the boards: each cell walked over gets a little dirtier.
pub fn soil(boat: &mut Boat, s: Spot, by: u8) {
    if let Some(c) = boat.cell_mut(s.0, s.1, s.2)
        && soils(c.room)
    {
        c.dirt = c.dirt.saturating_add(by).min(FILTHY);
    }
}

/// What the day does to the deck: leaves fall in autumn, snow in winter, rain
/// washes the open boards, and mopped ones dry.
pub fn weather_the_deck(w: &mut World) {
    for c in &mut w.boat.cells {
        c.wet = c.wet.saturating_sub(1);
    }
    if !w.tick.is_multiple_of(60) {
        return;
    }
    let (season, weather) = (w.season(), w.weather());
    let odds = match season {
        Season::Autumn => 60,
        Season::Winter if weather.wet() => 16,
        Season::Winter => 60,
        _ => 0,
    };
    let rain = weather.wet() && season != Season::Winter;
    let (beat, seed) = ((w.tick / 60) as u32, w.river.seed);
    for i in 0..w.boat.cells.len() {
        let c = &w.boat.cells[i];
        let s = c.spot();
        if !soils(c.room) || !open_sky(&w.boat, s) {
            continue;
        }
        let c = &mut w.boat.cells[i];
        let id = (s.1 * 131 + s.2 * 17 + i32::from(s.0)) as u32;
        if rain {
            c.dirt = c.dirt.saturating_sub(1);
        } else if odds > 0 && hash3(seed, id, beat).is_multiple_of(odds) {
            c.dirt = c.dirt.saturating_add(3).min(FILTHY);
        }
    }
}

/// The dog stays put for whoever is coming to make a fuss of it.
pub fn hold_the_dog(w: &mut World) {
    // It had trotted off by the time they turned round: they leave it be.
    if let Some(p) = &w.pet {
        let at = (0, p.to.x.floor() as i32, p.to.y.floor() as i32);
        let riders = w.fares.riders.iter_mut().map(|r| &mut r.m);
        for m in w.crew.iter_mut().chain(riders) {
            if m.job != Job::Pastime(Pastime::Dog) {
                continue;
            }
            if m.target != at {
                m.job = Job::Free;
                m.path.clear();
            } else if p.trotting() && m.path.is_empty() {
                // It is still on its way: they wait for it.
                m.work = 0;
            }
        }
    }
    let called = w
        .aboard()
        .any(|m| m.job == Job::Pastime(Pastime::Dog) && m.land.is_none());
    if let Some(p) = &mut w.pet
        && called
        && !p.trotting()
    {
        p.wait = p.wait.max(30);
    }
}

/// Steps between two lines of the log about chores and pastimes: a few a day.
const SAY_EVERY: u64 = 3000;

/// Tells of a chore begun or a pastime sat down to, now and then.
pub fn tell(w: &mut World, who: u32, job: Job) {
    if w.idle_told > 0 && w.tick < w.idle_told + SAY_EVERY {
        return;
    }
    let Some(m) = w.member(who) else { return };
    let name = m.name();
    let line = match job {
        Job::Chore(Chore::Scrub) => format!("{name} fetches the mop and scrubs the deck."),
        Job::Chore(Chore::Sweep) if w.season() == Season::Winter => {
            format!("{name} sweeps the snow off the deck.")
        }
        Job::Chore(Chore::Sweep) => format!("{name} sweeps the leaves overboard."),
        Job::Chore(Chore::HangOut) => format!("{name} hangs the washing out to dry."),
        Job::Chore(Chore::Nets) => format!("{name} sits down to mend the net."),
        Job::Pastime(Pastime::Cards) => match opponent(m, w.aboard()) {
            Some(o) => format!("{name} sits down to cards with {}.", o.name()),
            None => return,
        },
        Job::Pastime(Pastime::Chat) => match listener(m, w.aboard()) {
            Some(o) => format!("{name} sits down by {} for a talk.", o.name()),
            None => return,
        },
        Job::Pastime(Pastime::Paddle) => format!("{name} dangles their feet in the river."),
        Job::Pastime(Pastime::Nap) => format!("{name} dozes off in the sun."),
        Job::Pastime(Pastime::Whittle) => format!("{name} whittles a stick."),
        Job::Pastime(Pastime::Dog) => format!("{name} makes a fuss of the dog."),
        Job::Pastime(Pastime::Bath) => format!("{name} gets in the bath, and sings."),
        Job::Chore(Chore::Eggs) => format!("{name} fetches the eggs from the coop."),
        _ => return,
    };
    w.idle_told = w.tick;
    w.say(line);
}

/// A pastime in words of at most 20 letters.
pub fn pastime_verb(p: Pastime) -> &'static str {
    match p {
        Pastime::Read => "reading a book",
        Pastime::Whittle => "whittling",
        Pastime::Cards => "playing patience",
        Pastime::Paddle => "dangling their feet",
        Pastime::Spyglass => "at the spyglass",
        Pastime::Nap => "dozing in the sun",
        Pastime::Dog => "petting the dog",
        Pastime::Chat => "having a chat",
        Pastime::Bath => "having a bath",
    }
}
