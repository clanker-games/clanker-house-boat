//! Building: what each piece costs, where it may go, and the build mode the
//! player works in (a bar of tools, a cursor on the boat's grid, a floor shown
//! and the tabs that pick it).

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::boat::{Boat, FLOORS, GRID_H, GRID_W, Room};
use crate::river::River;
use crate::stores::Stores;

/// What the build bar holds: more boat, a room on a cell, or taking one away.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tool {
    /// A hull cell on the deck, or a floor cell above one.
    Hull,
    Room(Room),
    /// Clears a room back to deck, or takes a bare cell away.
    Remove,
}

/// The bar, in the order of its digit keys: 1 is the hull.
pub const BAR: [Tool; 24] = [
    Tool::Hull,
    Tool::Room(Room::Crate),
    Tool::Room(Room::Woodpile),
    Tool::Room(Room::ScrapBin),
    Tool::Room(Room::Chest),
    Tool::Room(Room::Pantry),
    Tool::Room(Room::Barrel),
    Tool::Room(Room::Fishing),
    Tool::Room(Room::Planter),
    Tool::Room(Room::Bed),
    Tool::Room(Room::Stove),
    Tool::Room(Room::Lantern),
    Tool::Room(Room::Workbench),
    Tool::Room(Room::Stairs),
    Tool::Room(Room::Sail),
    Tool::Room(Room::Cabin),
    Tool::Room(Room::Lookout),
    Tool::Room(Room::Bunk),
    Tool::Room(Room::Table),
    Tool::Room(Room::Coop),
    Tool::Room(Room::Shelf),
    Tool::Room(Room::Tub),
    Tool::Room(Room::Flowers),
    Tool::Remove,
];

impl Tool {
    pub fn name(self, floor: u8) -> &'static str {
        match self {
            Tool::Hull if floor == 0 => "Hull",
            Tool::Hull => "Floor",
            Tool::Room(r) => r.name(),
            Tool::Remove => "Remove",
        }
    }

    /// What it costs.
    pub fn cost(self) -> Stores {
        match self {
            Tool::Hull => Stores::new(4, 0, 0, 0, 0),
            Tool::Remove => Stores::default(),
            Tool::Room(r) => match r {
                Room::Deck => Stores::default(),
                Room::Crate => Stores::new(3, 0, 0, 0, 0),
                Room::Barrel => Stores::new(3, 1, 0, 0, 0),
                Room::Fishing => Stores::new(2, 1, 0, 0, 0),
                Room::Planter => Stores::new(3, 0, 0, 1, 2),
                Room::Bed => Stores::new(3, 0, 3, 0, 0),
                Room::Bunk => Stores::new(4, 1, 2, 0, 0),
                Room::Table => Stores::new(4, 0, 1, 0, 0),
                Room::Coop => Stores::new(5, 1, 0, 4, 0),
                Room::Shelf => Stores::new(5, 0, 2, 0, 0),
                Room::Tub => Stores::new(2, 4, 1, 0, 4),
                Room::Flowers => Stores::new(3, 0, 0, 1, 1),
                Room::Stove => Stores::new(1, 4, 0, 0, 0),
                Room::Lantern => Stores::new(1, 1, 1, 0, 0),
                Room::Workbench => Stores::new(4, 2, 0, 0, 0),
                Room::Stairs => Stores::new(4, 1, 0, 0, 0),
                Room::Sail => Stores::new(3, 0, 4, 0, 0),
                Room::Cabin => Stores::new(5, 1, 1, 0, 0),
                Room::Lookout => Stores::new(4, 1, 1, 0, 0),
                Room::Woodpile => Stores::new(4, 0, 0, 0, 0),
                Room::ScrapBin => Stores::new(2, 2, 0, 0, 0),
                Room::Chest => Stores::new(3, 0, 1, 0, 0),
                Room::Pantry => Stores::new(3, 1, 0, 0, 0),
            },
        }
    }

    /// One line on what it is for, for the bar.
    pub fn about(self, floor: u8) -> &'static str {
        match self {
            Tool::Hull if floor == 0 => "more deck: must touch the boat",
            Tool::Hull => "starts over STAIRS, then spreads from there",
            Tool::Remove => "clears a room or deck: half its cost back",
            Tool::Room(r) => match r {
                Room::Deck => "open deck",
                Room::Crate => "holds more of all, and a parcel for a town",
                Room::Barrel => "holds water; fills in the rain",
                Room::Fishing => "a crew member fishes here; one more hook",
                Room::Planter => "grows food, faster in the sun up top",
                Room::Bed => "crew sleep here; room for one more crew",
                Room::Bunk => "room for a passenger, who pays at their town",
                Room::Stove => "two meals a day for four; warms the night",
                Room::Table => "the crew eat round it",
                Room::Coop => "two hens, and two eggs every morning",
                Room::Shelf => "whoever reads by it learns from it",
                Room::Tub => "a good soak is as good as a nap",
                Room::Flowers => "everyone tires more slowly; guests like it",
                Room::Lantern => "light at night; cheers the crew",
                Room::Workbench => "the crew fix leaks faster",
                Room::Stairs => "the way up: lay FLOOR over them a floor up",
                Room::Sail => "the boat goes faster",
                Room::Cabin => "a roof over a floor cell; cosy",
                Room::Lookout => "top floor: the helm sees further",
                Room::Woodpile => "holds 60 more wood, and nothing else",
                Room::ScrapBin => "holds 60 more scrap, and nothing else",
                Room::Chest => "holds 45 more cloth, and nothing else",
                Room::Pantry => "holds 40 more food, and nothing else",
            },
        }
    }
}

/// Why a piece cannot go somewhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Refusal {
    OffGrid,
    Taken,
    NotTouching,
    OnLand,
    NothingBelow,
    NoStairs,
    NoCell,
    NotDeck,
    CabinUp,
    LookoutTop,
    FishingDeck,
    StairsTop,
    StairsUnder,
    NoDeck,
    Short,
    /// Nobody aboard has the plans: a town sells them.
    Plans,
    /// The most pieces are marked out already.
    Queue,
    Holds,
    Splits,
    KeepHull,
    OnlyStairs,
    Landing,
    /// A parcel for a town stands on this crate, or a passenger has this bunk.
    Fare,
}

impl Refusal {
    pub fn text(self) -> &'static str {
        match self {
            Refusal::OffGrid => "too far from the boat",
            Refusal::Taken => "already built",
            Refusal::NotTouching => "must touch the boat",
            Refusal::OnLand => "too near the bank",
            Refusal::NothingBelow => "needs a cell below",
            Refusal::NoStairs => "STAIRS first: mark them below, FLOOR on them",
            Refusal::NoCell => "build hull or floor here first",
            Refusal::NotDeck => "clear this cell first: REMOVE, or right click",
            Refusal::CabinUp => "cabins go on a floor above the deck",
            Refusal::LookoutTop => "the lookout goes on the top floor",
            Refusal::FishingDeck => "fishing spots go on the deck, by the water",
            Refusal::StairsTop => "this is the highest floor: no stairs up",
            Refusal::StairsUnder => "there is a floor over this cell already",
            Refusal::NoDeck => "no bare deck left on this floor",
            Refusal::Short => "not enough in the stores",
            Refusal::Plans => "needs the plans: a town sells them",
            Refusal::Queue => "enough marked out: let some go up first",
            Refusal::Holds => "it holds up the floor above",
            Refusal::Splits => "that would split the boat",
            Refusal::KeepHull => "the boat needs at least 4 cells",
            Refusal::OnlyStairs => "the only way up to the floor above",
            Refusal::Landing => "the top of the stairs: keep it clear",
            Refusal::Fare => "kept for a fare aboard: wait till its town",
        }
    }
}

/// Whether `tool` can go at (floor, col, row), stores aside.
pub fn place_ok(
    boat: &Boat,
    river: &River,
    tool: Tool,
    floor: u8,
    col: i32,
    row: i32,
) -> Result<(), Refusal> {
    if !(0..GRID_W).contains(&col) || !(0..GRID_H).contains(&row) || floor >= FLOORS {
        return Err(Refusal::OffGrid);
    }
    match tool {
        Tool::Hull => {
            if boat.has(floor, col, row) {
                return Err(Refusal::Taken);
            }
            if floor == 0 {
                let touching = Boat::neighbours(col, row)
                    .iter()
                    .any(|&(c, r)| boat.has(0, c, r));
                if !touching {
                    return Err(Refusal::NotTouching);
                }
                let r = boat.cell_rect(col, row);
                let corners = [
                    r.center(),
                    r.center() + vec2(0.0, -5.0),
                    r.center() + vec2(0.0, 5.0),
                ];
                if !corners.iter().all(|&p| river.in_water(p)) {
                    return Err(Refusal::OnLand);
                }
                Ok(())
            } else {
                if !boat.has(floor - 1, col, row) {
                    return Err(Refusal::NothingBelow);
                }
                let on_floor = boat.cells.iter().any(|c| c.floor == floor);
                if !on_floor {
                    // A new floor starts over stairs.
                    let stairs = boat
                        .cell(floor - 1, col, row)
                        .is_some_and(|c| c.room == Room::Stairs);
                    return if stairs {
                        Ok(())
                    } else {
                        Err(Refusal::NoStairs)
                    };
                }
                let touching = Boat::neighbours(col, row)
                    .iter()
                    .any(|&(c, r)| boat.has(floor, c, r));
                let stairs = boat
                    .cell(floor - 1, col, row)
                    .is_some_and(|c| c.room == Room::Stairs);
                if touching || stairs {
                    Ok(())
                } else {
                    Err(Refusal::NotTouching)
                }
            }
        }
        Tool::Room(room) => {
            let Some(cell) = boat.cell(floor, col, row) else {
                return Err(Refusal::NoCell);
            };
            if cell.room != Room::Deck {
                return Err(if cell.room == room {
                    Refusal::Taken
                } else {
                    Refusal::NotDeck
                });
            }
            match room {
                Room::Cabin if floor == 0 => Err(Refusal::CabinUp),
                Room::Lookout if floor == 0 || floor != boat.top_floor() => {
                    Err(Refusal::LookoutTop)
                }
                Room::Stairs if floor + 1 >= FLOORS => Err(Refusal::StairsTop),
                Room::Stairs if boat.has(floor + 1, col, row) => Err(Refusal::StairsUnder),
                Room::Fishing if floor > 0 => Err(Refusal::FishingDeck),
                // Over stairs is where the crew step off them: nothing they
                // cannot walk on goes there, or the floor is cut off.
                r if !r.walkable()
                    && floor > 0
                    && boat
                        .cell(floor - 1, col, row)
                        .is_some_and(|c| c.room == Room::Stairs) =>
                {
                    Err(Refusal::Landing)
                }
                _ => Ok(()),
            }
        }
        Tool::Remove => can_clear(boat, floor, col, row),
    }
}

/// Why `tool` can go nowhere on `floor` as the boat stands, stores aside, or
/// `None` if it has a place there. The bar dims such a piece and says why.
pub fn floor_reason(boat: &Boat, river: &River, tool: Tool, floor: u8) -> Option<Refusal> {
    let mut seen: Vec<Refusal> = Vec::new();
    for col in 0..GRID_W {
        for row in 0..GRID_H {
            match place_ok(boat, river, tool, floor, col, row) {
                Ok(()) => return None,
                Err(why) if !seen.contains(&why) => seen.push(why),
                Err(_) => {}
            }
        }
    }
    // A rule about the floor itself says the most.
    let rules = [
        Refusal::CabinUp,
        Refusal::LookoutTop,
        Refusal::FishingDeck,
        Refusal::StairsTop,
        Refusal::NoStairs,
    ];
    if let Some(&rule) = rules.iter().find(|r| seen.contains(r)) {
        return Some(rule);
    }
    match tool {
        Tool::Room(_) if !boat.cells.iter().any(|c| c.floor == floor) => Some(Refusal::NoCell),
        Tool::Room(_) => Some(Refusal::NoDeck),
        Tool::Hull | Tool::Remove => None,
    }
}

/// Whether `tool` can be built there with these stores.
pub fn can_build(
    boat: &Boat,
    river: &River,
    stores: &Stores,
    tool: Tool,
    floor: u8,
    col: i32,
    row: i32,
) -> Result<(), Refusal> {
    place_ok(boat, river, tool, floor, col, row)?;
    if stores.has(&tool.cost()) {
        Ok(())
    } else {
        Err(Refusal::Short)
    }
}

/// Builds it: takes the cost and changes the boat. The caller checked `can_build`.
pub fn build(boat: &mut Boat, stores: &mut Stores, tool: Tool, floor: u8, col: i32, row: i32) {
    stores.take(&tool.cost());
    put(boat, tool, floor, col, row);
}

/// Changes the boat by the piece, the stores aside: the crew put up a piece
/// whose cost they have already carried to it.
pub fn put(boat: &mut Boat, tool: Tool, floor: u8, col: i32, row: i32) {
    match tool {
        Tool::Hull => {
            boat.cells
                .push(crate::boat::BoatCell::new(floor, col, row, Room::Deck));
            // Keep the cells in a fixed order: floor, row, col.
            boat.cells.sort_by_key(|c| (c.floor, c.row, c.col));
        }
        Tool::Room(room) => boat.set_room(floor, col, row, room),
        Tool::Remove => {}
    }
}

/// Whether the cell can be cleared: a room back to deck, a bare cell away.
pub fn can_clear(boat: &Boat, floor: u8, col: i32, row: i32) -> Result<(), Refusal> {
    let room = boat.cell(floor, col, row).ok_or(Refusal::NoCell)?.room;
    if room == Room::Deck {
        return can_remove_cell(boat, floor, col, row);
    }
    // Stairs with a floor above them stay: the floor would lose its way up.
    if room == Room::Stairs && boat.has(floor + 1, col, row) {
        let others = boat
            .cells
            .iter()
            .filter(|c| c.floor == floor && c.room == Room::Stairs)
            .count();
        if others <= 1 {
            return Err(Refusal::OnlyStairs);
        }
    }
    Ok(())
}

/// What clearing the cell gives back, the caps aside: half of what is there cost.
pub fn clear_gives(boat: &Boat, floor: u8, col: i32, row: i32) -> Option<Stores> {
    let room = boat.cell(floor, col, row)?.room;
    let cost = if room == Room::Deck {
        Tool::Hull.cost()
    } else {
        Tool::Room(room).cost()
    };
    let mut back = Stores::default();
    for g in crate::stores::Good::ALL {
        *back.get_mut(g) = cost.get(g) / 2;
    }
    Some(back)
}

/// Clears a room back to deck, giving back half its cost. Returns what came back.
pub fn clear(
    boat: &mut Boat,
    stores: &mut Stores,
    caps: &Stores,
    floor: u8,
    col: i32,
    row: i32,
) -> Result<Stores, Refusal> {
    can_clear(boat, floor, col, row)?;
    let room = boat.cell(floor, col, row).ok_or(Refusal::NoCell)?.room;
    if room == Room::Deck {
        boat.cells
            .retain(|c| !(c.floor == floor && c.col == col && c.row == row));
        return Ok(refund(stores, caps, &Tool::Hull.cost()));
    }
    boat.set_room(floor, col, row, Room::Deck);
    Ok(refund(stores, caps, &Tool::Room(room).cost()))
}

/// Gives back half of `cost`, within the caps.
fn refund(stores: &mut Stores, caps: &Stores, cost: &Stores) -> Stores {
    let mut back = Stores::default();
    for g in crate::stores::Good::ALL {
        *back.get_mut(g) = stores.add(g, cost.get(g) / 2, caps);
    }
    back
}

/// Whether a bare cell can come away: never one that holds up a floor, splits
/// its floor in two, or leaves the hull under 4 cells.
fn can_remove_cell(boat: &Boat, floor: u8, col: i32, row: i32) -> Result<(), Refusal> {
    if boat.has(floor + 1, col, row) {
        return Err(Refusal::Holds);
    }
    let left: Vec<(i32, i32)> = boat
        .cells
        .iter()
        .filter(|c| c.floor == floor && (c.col, c.row) != (col, row))
        .map(|c| (c.col, c.row))
        .collect();
    if floor == 0 && left.len() < 4 {
        return Err(Refusal::KeepHull);
    }
    if !connected(&left) {
        return Err(Refusal::Splits);
    }
    Ok(())
}

/// Whether the open boards of a floor stay in as many pieces as they are
/// with one more cell of it filled, so the crew can still walk round.
fn keeps_walkway(boat: &Boat, floor: u8, col: i32, row: i32) -> bool {
    let open = |skip: bool| -> Vec<(i32, i32)> {
        boat.cells
            .iter()
            .filter(|c| c.floor == floor && c.room.walkable())
            .filter(|c| !(skip && c.col == col && c.row == row))
            .map(|c| (c.col, c.row))
            .collect()
    };
    let after = open(true);
    !after.is_empty() && pieces(&after) <= pieces(&open(false))
}

/// How many pieces, side to side, the cells fall into.
fn pieces(cells: &[(i32, i32)]) -> usize {
    let mut seen: Vec<(i32, i32)> = Vec::new();
    let mut n = 0;
    for &start in cells {
        if seen.contains(&start) {
            continue;
        }
        n += 1;
        seen.push(start);
        let mut todo = vec![start];
        while let Some((c, r)) = todo.pop() {
            for nb in Boat::neighbours(c, r) {
                if cells.contains(&nb) && !seen.contains(&nb) {
                    seen.push(nb);
                    todo.push(nb);
                }
            }
        }
    }
    n
}

/// Whether the cells are one piece, side to side.
fn connected(cells: &[(i32, i32)]) -> bool {
    let Some(&first) = cells.first() else {
        return true;
    };
    let mut seen = vec![first];
    let mut todo = vec![first];
    while let Some((c, r)) = todo.pop() {
        for n in [(c + 1, r), (c - 1, r), (c, r + 1), (c, r - 1)] {
            if cells.contains(&n) && !seen.contains(&n) {
                seen.push(n);
                todo.push(n);
            }
        }
    }
    seen.len() == cells.len()
}

/// The build mode's state.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BuildMode {
    pub open: bool,
    /// The index in `BAR` of the tool picked.
    pub tool: usize,
    /// The floor shown and built on.
    pub floor: u8,
    /// The cursor's cell on the grid.
    pub cursor: (i32, i32),
    /// The last refusal, shown for a moment, and steps it has left.
    pub refused: Option<(Refusal, u32)>,
    /// {b} went down and no arrow has been pressed with it yet: letting it go
    /// shows the next floor.
    #[serde(default)]
    pub b_tap: bool,
    /// Steps an arrow has been held, for the cursor's repeat.
    #[serde(default)]
    pub held: u32,
}

impl BuildMode {
    pub fn new() -> BuildMode {
        BuildMode {
            open: false,
            tool: 0,
            floor: 0,
            cursor: (11, 4),
            refused: None,
            b_tap: false,
            held: 0,
        }
    }

    pub fn tool(&self) -> Tool {
        BAR[self.tool.min(BAR.len() - 1)]
    }

    /// The next piece of the bar, or the one before, round the ends.
    pub fn turn_tool(&mut self, by: i32) {
        self.tool = (self.tool as i32 + by).rem_euclid(BAR.len() as i32) as usize;
    }
}

/// Steps an arrow is held before the cursor goes on by itself, and the steps
/// between its moves from then on.
pub const REPEAT_AFTER: u32 = 18;
pub const REPEAT_EVERY: u32 = 4;

/// The stairs on the floor under `floor` with nothing over them yet: where a
/// new piece of `floor` can start.
pub fn ways_up(boat: &Boat, floor: u8) -> Vec<(i32, i32)> {
    if floor == 0 {
        return Vec::new();
    }
    boat.cells
        .iter()
        .filter(|c| {
            c.floor == floor - 1 && c.room == Room::Stairs && !boat.has(floor, c.col, c.row)
        })
        .map(|c| (c.col, c.row))
        .collect()
}

/// Whether `floor` has no cells yet.
pub fn bare_floor(boat: &Boat, floor: u8) -> bool {
    !boat.cells.iter().any(|c| c.floor == floor)
}

/// How many floors build mode shows: those the boat has and the next one up.
pub fn floors_shown(boat: &Boat) -> u8 {
    (boat.top_floor() + 2).min(FLOORS)
}

/// What a floor is called on its tab.
pub fn floor_name(floor: u8) -> String {
    if floor == 0 {
        "DECK".to_string()
    } else {
        format!("FLOOR {floor}")
    }
}

impl Default for BuildMode {
    fn default() -> Self {
        BuildMode::new()
    }
}

/// Where a piece of `tool` would best go on the boat: the hull grows long
/// and low off open boards; fishing spots and sails go on the edge, the rest on
/// open deck toward the middle so the edges stay walkable; a floor goes over
/// the deck toward the middle. For the crew's asks, which point at a place.
pub fn best_spot(boat: &Boat, river: &River, tool: Tool) -> Option<(u8, i32, i32)> {
    let room = match tool {
        Tool::Remove => return None,
        Tool::Hull => {
            if let Some((c, r)) = hull_spot(boat, river) {
                return Some((0, c, r));
            }
            return (1..FLOORS).find_map(|f| floor_spot(boat, river, f).map(|(c, r)| (f, c, r)));
        }
        Tool::Room(room) => room,
    };
    let mut best: Option<(i32, u8, i32, i32)> = None;
    for c in &boat.cells {
        if place_ok(boat, river, tool, c.floor, c.col, c.row).is_err()
            || (!room.walkable() && !keeps_walkway(boat, c.floor, c.col, c.row))
        {
            continue;
        }
        let edge = Boat::neighbours(c.col, c.row)
            .iter()
            .filter(|&&(nc, nr)| !boat.has(c.floor, nc, nr))
            .count() as i32;
        let score = if room == Room::Fishing || room == Room::Sail {
            edge * 10
        } else {
            -edge * 10
        } - c.col
            - i32::from(c.floor) * 20
            // Where it would work with another piece, and not wake anybody.
            + 12 * crate::pairs::would_make(boat, room, c.spot()).len() as i32
            - 12 * crate::pairs::would_wake(boat, room, c.spot()).len() as i32;
        if best.is_none_or(|b| score > b.0) {
            best = Some((score, c.floor, c.col, c.row));
        }
    }
    best.map(|(_, f, c, r)| (f, c, r))
}

/// The next floor cell above: beside the others, toward the middle of the boat.
pub fn floor_spot(boat: &Boat, river: &River, f: u8) -> Option<(i32, i32)> {
    let (c0, r0, c1, r1) = boat.hull_cells_box();
    let mid = vec2((c0 + c1) as f32 * 0.5, (r0 + r1) as f32 * 0.5);
    let mut best: Option<(f32, i32, i32)> = None;
    for c in boat.cells.iter().filter(|c| c.floor + 1 == f) {
        if place_ok(boat, river, Tool::Hull, f, c.col, c.row).is_err()
            || !crate::plans::reachable(boat, (f, c.col, c.row))
        {
            continue;
        }
        let around = Boat::neighbours(c.col, c.row)
            .iter()
            .filter(|&&(nc, nr)| boat.has(f, nc, nr))
            .count() as f32;
        let score = around * 4.0 - (vec2(c.col as f32, c.row as f32) - mid).length();
        if best.is_none_or(|b| score > b.0) {
            best = Some((score, c.col, c.row));
        }
    }
    best.map(|(_, c, r)| (c, r))
}

/// The best place for one more hull cell: keep the boat a long, low shape,
/// growing down the river before across it.
fn hull_spot(boat: &Boat, river: &River) -> Option<(i32, i32)> {
    let (c0, r0, c1, r1) = boat.hull_cells_box();
    let wide = r1 - r0 + 1;
    let long = c1 - c0 + 1;
    let mut best: Option<(i32, i32, i32)> = None;
    for col in 0..GRID_W {
        for row in 0..GRID_H {
            if place_ok(boat, river, Tool::Hull, 0, col, row).is_err()
                || !crate::plans::reachable(boat, (0, col, row))
            {
                continue;
            }
            let around = Boat::neighbours(col, row)
                .iter()
                .filter(|&&(c, r)| boat.has(0, c, r))
                .count() as i32;
            // Off open boards, so the crew can walk out onto it.
            let walked = Boat::neighbours(col, row)
                .iter()
                .any(|&(c, r)| boat.cell(0, c, r).is_some_and(|x| x.room.walkable()));
            let mid = (GRID_H / 2 - row).abs();
            let grows_long = col < c0 || col > c1;
            let grows_wide = row < r0 || row > r1;
            let mut score = around * 20 - mid * 3 + if walked { 200 } else { 0 };
            if grows_wide && wide * 2 >= long {
                score -= 40;
            }
            if grows_long {
                score -= 5;
            }
            if best.is_none_or(|b| score > b.0) {
                best = Some((score, col, row));
            }
        }
    }
    best.map(|(_, c, r)| (c, r))
}

/// The build bar at the bottom of the screen, in canvas pixels: four rows of
/// six in the middle, each slot wide enough for a thumb. On a tablet the touch
/// controller lies over the game's bottom corners: its d-pad takes a finger up
/// to 153 across, and B from 481.
pub const SLOT_W: f32 = 54.0;
pub const SLOT_H: f32 = 28.0;
pub const ROW: usize = 6;
pub const BAR_Y: f32 = crate::VIEW_H - (BAR.len() / ROW) as f32 * SLOT_H - 1.0;

/// The panel behind the slots.
pub fn panel_rect() -> Rect {
    let first = slot_rect(0);
    Rect::new(
        first.x - 4.0,
        first.y - 2.0,
        SLOT_W * ROW as f32 + 6.0,
        crate::VIEW_H - first.y + 2.0,
    )
}

/// The two lines on the picked piece over the slots, wider than they are, up
/// to where the controller's Shift and A take a finger.
pub fn header_rect() -> Rect {
    let p = panel_rect();
    Rect::new(p.x, p.y - 24.0, 524.0 - p.x, 24.0)
}

/// Whether a point on the screen is on the bar or the lines over it.
pub fn on_bar(p: Vec2) -> bool {
    panel_rect().contains(p) || header_rect().contains(p)
}

/// The button that shuts build mode, at the right of the picked piece's line.
pub fn done_rect() -> Rect {
    let p = header_rect();
    Rect::new(p.right() - 86.0, p.y + 1.0, 84.0, 11.0)
}

/// The tab of floor `f`, in a stack over the right end of the picked piece's
/// lines: the deck at the bottom, each floor above it.
pub fn floor_rect(f: u8) -> Rect {
    let p = header_rect();
    Rect::new(
        p.right() - 80.0,
        p.y - 16.0 - 16.0 * f32::from(f),
        76.0,
        15.0,
    )
}

/// The line of what the buttons do in build mode, over the left of the bar.
pub const HINTS: HintBar = HintBar {
    band_color: crate::draw::PANEL,
    key_color: crate::colors::FIRE2,
    text_color: crate::colors::WHITE,
    tag: ("build_hints", 0),
    ..HintBar::new(Rect::new(8.0, BAR_Y - 39.0, 430.0, 11.0))
};

/// What the buttons do in build mode right now.
pub fn hints(mode: &BuildMode) -> Vec<Hint> {
    let a = if mode.tool() == Tool::Remove {
        "remove"
    } else {
        "build"
    };
    HINTS.fit(vec![
        Hint::key(buttons::A, a),
        Hint::key(buttons::B, "floor"),
        Hint::key("{b}+<>", "piece"),
        Hint::key(buttons::START, "done"),
    ])
}

/// The canvas rect of slot `i` of the bar.
pub fn slot_rect(i: usize) -> Rect {
    let x0 = ((crate::VIEW_W - SLOT_W * ROW as f32) * 0.5).floor();
    Rect::new(
        x0 + (i % ROW) as f32 * SLOT_W,
        BAR_Y + (i / ROW) as f32 * SLOT_H,
        SLOT_W - 2.0,
        SLOT_H - 2.0,
    )
}

/// The button that opens build mode, bottom right.
pub fn button_rect() -> Rect {
    // Tall enough for a thumb on a phone as well as the mouse.
    Rect::new(crate::VIEW_W - 100.0, crate::VIEW_H - 20.0, 96.0, 17.0)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildTuning {
    /// No longer used: the crew build only what the player marks out. Kept
    /// so older snapshots load.
    #[serde(default, skip_serializing)]
    pub auto: bool,
    #[serde(default, skip_serializing)]
    pub auto_every: u32,
    /// Wood the crew never carry off to a piece marked out: it is kept for
    /// mending leaks.
    #[serde(default = "keep_wood")]
    pub keep_wood: u32,
    /// Goods a crew member carries from the crates to a piece marked out, a trip.
    #[serde(default = "carry")]
    pub carry: u32,
    /// Steps of work to put up a piece once its goods are all there, and the
    /// steps more for each good it costs.
    #[serde(default = "work_steps")]
    pub work_steps: u32,
    #[serde(default = "work_per_good")]
    pub work_per_good: u32,
    /// The share of their walking pace the crew keep with goods in their arms.
    #[serde(default = "laden_walk")]
    pub laden_walk: f32,
}

fn keep_wood() -> u32 {
    4
}

fn carry() -> u32 {
    1
}

fn work_steps() -> u32 {
    600
}

fn work_per_good() -> u32 {
    150
}

fn laden_walk() -> f32 {
    0.6
}
