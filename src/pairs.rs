//! Rooms that work together: some pieces do more side by side than apart, a
//! stove by a table, a planter by a barrel, and a bed does better away from
//! the noise. Two pieces are side by side when they touch on the same floor,
//! corners too, so there is still room to walk.
//!
//! It is all worked out from where the pieces stand; the world keeps only
//! which kinds the log has told of.

use crate::World;
use crate::boat::{Boat, BoatCell, Room};
use crate::crew::Spot;

/// A way for rooms to work together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pair {
    Galley,
    Larder,
    Garden,
    Livewell,
    Workshop,
    CommonRoom,
    GuestRoom,
    Crosstrees,
    QuietBed,
    HotBath,
    Nook,
    Bees,
}

/// How far off, in cells, the noise of work carries to a bed.
pub const EARSHOT: i32 = 2;

impl Pair {
    pub const ALL: [Pair; 12] = [
        Pair::Galley,
        Pair::Larder,
        Pair::Garden,
        Pair::Livewell,
        Pair::Workshop,
        Pair::CommonRoom,
        Pair::GuestRoom,
        Pair::Crosstrees,
        Pair::QuietBed,
        Pair::HotBath,
        Pair::Nook,
        Pair::Bees,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Pair::Galley => "galley",
            Pair::Larder => "cook's larder",
            Pair::Garden => "kitchen garden",
            Pair::Livewell => "livewell",
            Pair::Workshop => "workshop",
            Pair::CommonRoom => "common room",
            Pair::GuestRoom => "guest room",
            Pair::Crosstrees => "crow's nest",
            Pair::QuietBed => "quiet bed",
            Pair::HotBath => "hot bath",
            Pair::Nook => "reading nook",
            Pair::Bees => "bee garden",
        }
    }

    /// What makes one.
    pub fn takes(self) -> &'static str {
        match self {
            Pair::Galley => "a stove beside a table",
            Pair::Larder => "a stove beside a pantry",
            Pair::Garden => "a planter beside a barrel",
            Pair::Livewell => "a fishing spot beside a barrel",
            Pair::Workshop => "a workbench beside a woodpile",
            Pair::CommonRoom => "a table beside a lantern",
            Pair::GuestRoom => "a guest bunk beside a lantern",
            Pair::Crosstrees => "a sail beside a lookout",
            Pair::QuietBed => "a bed two cells from any noise",
            Pair::HotBath => "a bath beside a stove",
            Pair::Nook => "a bookshelf beside a lantern",
            Pair::Bees => "a planter beside a flower box",
        }
    }

    /// What it does.
    pub fn does(self) -> &'static str {
        match self {
            Pair::Galley => "the stove cooks for two more",
            Pair::Larder => "the cooking is quicker",
            Pair::Garden => "the planter grows faster",
            Pair::Livewell => "the fish bite sooner there",
            Pair::Workshop => "building and mending go faster",
            Pair::CommonRoom => "friends are made faster",
            Pair::GuestRoom => "a passenger tips more",
            Pair::Crosstrees => "the sail pulls harder",
            Pair::QuietBed => "whoever has it sleeps better",
            Pair::HotBath => "a soak rests them far more",
            Pair::Nook => "they learn more from a book",
            Pair::Bees => "the bees make the planter grow",
        }
    }

    /// The piece it is about, and what that wants beside it; a quiet bed wants
    /// nothing.
    fn rooms(self) -> (&'static [Room], &'static [Room]) {
        match self {
            Pair::Galley => (&[Room::Stove], &[Room::Table]),
            Pair::Larder => (&[Room::Stove], &[Room::Pantry]),
            Pair::Garden => (&[Room::Planter], &[Room::Barrel]),
            Pair::Livewell => (&[Room::Fishing], &[Room::Barrel]),
            Pair::Workshop => (&[Room::Workbench], &[Room::Woodpile]),
            Pair::CommonRoom => (&[Room::Table], &[Room::Lantern]),
            Pair::GuestRoom => (&[Room::Bunk], &[Room::Lantern]),
            Pair::Crosstrees => (&[Room::Sail], &[Room::Lookout]),
            Pair::QuietBed => (&[Room::Bed, Room::Bunk], &[]),
            Pair::HotBath => (&[Room::Tub], &[Room::Stove]),
            Pair::Nook => (&[Room::Shelf], &[Room::Lantern]),
            Pair::Bees => (&[Room::Planter], &[Room::Flowers]),
        }
    }
}

/// Whether work at a room makes a noise.
pub fn noisy(r: Room) -> bool {
    matches!(
        r,
        Room::Workbench | Room::Stove | Room::Fishing | Room::Stairs | Room::Coop
    )
}

fn off(a: Spot, b: Spot) -> i32 {
    if a.0 != b.0 {
        return i32::MAX;
    }
    (a.1 - b.1).abs().max((a.2 - b.2).abs())
}

/// The piece that makes a pair with the one at `s`, if `s` is what the pair is
/// about; for a quiet bed, itself.
pub fn partner(b: &Boat, p: Pair, s: Spot) -> Option<Spot> {
    let (about, beside) = p.rooms();
    let c = b.cell(s.0, s.1, s.2)?;
    if !about.contains(&c.room) {
        return None;
    }
    if p == Pair::QuietBed {
        let loud = b
            .cells
            .iter()
            .any(|c| noisy(c.room) && off(c.spot(), s) <= EARSHOT);
        return (!loud).then_some(s);
    }
    b.cells
        .iter()
        .filter(|c| beside.contains(&c.room) && off(c.spot(), s) == 1)
        .map(BoatCell::spot)
        .min_by_key(|t| (t.1 - s.1).abs() + (t.2 - s.2).abs())
}

/// Every pair on the boat: what it is, the piece it is about and its partner.
pub fn all(b: &Boat) -> Vec<(Pair, Spot, Spot)> {
    let mut out = Vec::new();
    for p in Pair::ALL {
        let (about, _) = p.rooms();
        for c in b.cells.iter().filter(|c| about.contains(&c.room)) {
            if let Some(t) = partner(b, p, c.spot()) {
                out.push((p, c.spot(), t));
            }
        }
    }
    out
}

/// How many of a pair there are.
pub fn count(b: &Boat, p: Pair) -> usize {
    let (about, _) = p.rooms();
    b.cells
        .iter()
        .filter(|c| about.contains(&c.room) && partner(b, p, c.spot()).is_some())
        .count()
}

/// The pairs `room` would make at `s`, with the partner of each: as the piece
/// the pair is about, or as what another wants beside it.
pub fn would_make(b: &Boat, room: Room, s: Spot) -> Vec<(Pair, Spot)> {
    let mut with = b.clone();
    let Some(c) = with.cell_mut(s.0, s.1, s.2) else {
        return Vec::new();
    };
    c.room = room;
    let had = all(b);
    all(&with)
        .into_iter()
        .filter(|x| (x.1 == s || x.2 == s) && !had.contains(x))
        .map(|(p, a, t)| (p, if a == s { t } else { a }))
        .collect()
}

/// The beds the noise of `room` at `s` would reach that are quiet now.
pub fn would_wake(b: &Boat, room: Room, s: Spot) -> Vec<Spot> {
    if !noisy(room) {
        return Vec::new();
    }
    b.cells
        .iter()
        .filter(|c| off(c.spot(), s) <= EARSHOT)
        .filter(|c| partner(b, Pair::QuietBed, c.spot()).is_some())
        .map(BoatCell::spot)
        .collect()
}

/// How many the stoves cook for: four each, and two more where there is a
/// table beside one.
pub fn fed(b: &Boat) -> usize {
    b.count(Room::Stove) * crate::asks::STOVE_FEEDS + 2 * count(b, Pair::Galley)
}

/// The kinds of pair on the boat, as bits of `Pair::ALL`.
pub fn kinds(b: &Boat) -> u32 {
    all(b)
        .into_iter()
        .fold(0, |bits, (p, _, _)| bits | 1 << p as u32)
}

/// Tells of each kind of pair the first time the boat has it. The first look,
/// at a new world or an old save, marks what is there without a word.
pub fn step(w: &mut World, events: &mut Vec<crate::Event>) {
    if !w.tick.is_multiple_of(30) {
        return;
    }
    let now = kinds(&w.boat);
    let Some(had) = w.pairs else {
        w.pairs = Some(now);
        return;
    };
    let new = now & !had;
    if new == 0 {
        return;
    }
    w.pairs = Some(had | new);
    for p in Pair::ALL {
        if new & 1 << p as u32 == 0 {
            continue;
        }
        let what = p.takes();
        w.say(format!(
            "{}{} makes a {}: {}.",
            what[..1].to_uppercase(),
            &what[1..],
            p.name(),
            p.does()
        ));
        let at = all(&w.boat)
            .into_iter()
            .find(|x| x.0 == p)
            .map_or(w.boat.center(), |x| w.boat.cell_rect(x.1.1, x.1.2).center());
        events.push(crate::Event::Paired { x: at.x, y: at.y });
    }
}
