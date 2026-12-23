//! The boat: a grid of cells on up to three floors, and how it moves on the water.
//!
//! The grid is `GRID_W` by `GRID_H` cells of `CELL` pixels. `Boat::pos` is the
//! world position of the grid's top-left corner, so a cell's world rect is
//! `pos + (col, row) * CELL`. Floor 0 is the deck on the hull; a cell on a floor
//! above needs a cell under it.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::river::River;

/// A cell's side, in pixels.
pub const CELL: f32 = 16.0;
/// The grid's width and height, in cells.
pub const GRID_W: i32 = 18;
pub const GRID_H: i32 = 9;
/// Floors: the deck and two above it.
pub const FLOORS: u8 = 3;
/// How far up each floor above the deck is drawn, in pixels.
pub const FLOOR_LIFT: f32 = 8.0;

/// What stands on a cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Room {
    /// Bare deck, to walk on.
    Deck,
    Crate,
    Barrel,
    Planter,
    Fishing,
    Bed,
    Stove,
    Workbench,
    Sail,
    Lantern,
    Stairs,
    Lookout,
    /// A cabin roof over the deck below: only on the floors above.
    Cabin,
    /// Stores for one good each: more room for it than a crate gives.
    Woodpile,
    ScrapBin,
    Chest,
    Pantry,
    /// A curtained bunk for a passenger: the crew never sleep in it.
    Bunk,
    /// A table to eat at.
    Table,
    /// Built from plans bought at a town (`comforts.rs`): hens that lay, books
    /// to read, a bath to sit in and a box of flowers.
    Coop,
    Shelf,
    Tub,
    Flowers,
}

impl Room {
    pub const BUILDABLE: [Room; 22] = [
        Room::Crate,
        Room::Woodpile,
        Room::ScrapBin,
        Room::Chest,
        Room::Pantry,
        Room::Barrel,
        Room::Fishing,
        Room::Planter,
        Room::Bed,
        Room::Bunk,
        Room::Stove,
        Room::Table,
        Room::Workbench,
        Room::Lantern,
        Room::Stairs,
        Room::Sail,
        Room::Lookout,
        Room::Cabin,
        Room::Coop,
        Room::Shelf,
        Room::Tub,
        Room::Flowers,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Room::Deck => "Deck",
            Room::Crate => "Crate",
            Room::Barrel => "Rain barrel",
            Room::Planter => "Planter",
            Room::Fishing => "Fishing spot",
            Room::Bed => "Bed",
            Room::Stove => "Stove",
            Room::Workbench => "Workbench",
            Room::Sail => "Sail",
            Room::Lantern => "Lantern",
            Room::Stairs => "Stairs",
            Room::Lookout => "Lookout",
            Room::Cabin => "Cabin",
            Room::Woodpile => "Woodpile",
            Room::ScrapBin => "Scrap bin",
            Room::Chest => "Cloth chest",
            Room::Pantry => "Pantry",
            Room::Bunk => "Guest bunk",
            Room::Table => "Table",
            Room::Coop => "Hen coop",
            Room::Shelf => "Bookshelf",
            Room::Tub => "Bath",
            Room::Flowers => "Flower box",
        }
    }

    /// Whether crew can walk across it.
    pub fn walkable(self) -> bool {
        !matches!(
            self,
            Room::Crate
                | Room::Barrel
                | Room::Planter
                | Room::Stove
                | Room::Table
                | Room::Coop
                | Room::Shelf
                | Room::Tub
                | Room::Flowers
                | Room::Workbench
                | Room::Sail
                | Room::Woodpile
                | Room::ScrapBin
                | Room::Chest
                | Room::Pantry
        )
    }

    /// Whether goods are stowed in it, so the crew fetch them from it.
    pub fn stows(self) -> bool {
        matches!(
            self,
            Room::Crate | Room::Woodpile | Room::ScrapBin | Room::Chest | Room::Pantry
        )
    }
}

/// One cell of the boat.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BoatCell {
    pub floor: u8,
    pub col: i32,
    pub row: i32,
    pub room: Room,
    /// 0 sound; above 0 it leaks, more the higher.
    pub leak: u8,
    /// A count a room keeps: a planter's growth, a barrel's water.
    pub fill: u32,
    /// How dirty the boards are, 0 clean; on a bed, whether it is unmade.
    #[serde(default)]
    pub dirt: u8,
    /// Steps till the boards dry from the mop.
    #[serde(default)]
    pub wet: u16,
    /// The day someone last saw to it (a planter watered, a lantern wiped, the
    /// washing hung out); 0 never.
    #[serde(default)]
    pub tended: u32,
}

impl BoatCell {
    /// A sound, clean cell.
    pub fn new(floor: u8, col: i32, row: i32, room: Room) -> BoatCell {
        BoatCell {
            floor,
            col,
            row,
            room,
            leak: 0,
            fill: 0,
            dirt: 0,
            wet: 0,
            tended: 0,
        }
    }

    /// Its place on the boat: floor, column, row.
    pub fn spot(&self) -> (u8, i32, i32) {
        (self.floor, self.col, self.row)
    }
}

/// The boat on the water.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Boat {
    /// The world position of the grid's top-left corner.
    pub pos: Vec2,
    /// Speed across the river, pixels a second, + down.
    pub vy: f32,
    /// Speed down the river last step, pixels a second.
    pub vx: f32,
    pub cells: Vec<BoatCell>,
    /// Steps until a knock on a bank or rock can hurt the hull again.
    pub knock_wait: u32,
    /// Steps since the last knock, for the shake.
    pub since_knock: u32,
    /// The rocks that have knocked the hull lately, by their x rounded, so a
    /// boat grinding past one rock takes one leak from it, not one a second.
    #[serde(default)]
    pub struck: Vec<i32>,
}

impl Boat {
    /// The starting boat: a hull of 5 by 3 with a little cabin roof.
    pub fn starter(pos: Vec2) -> Boat {
        let mut cells = Vec::new();
        for col in 6..11 {
            for row in 3..6 {
                cells.push(BoatCell::new(0, col, row, Room::Deck));
            }
        }
        let mut boat = Boat {
            pos,
            vy: 0.0,
            vx: 0.0,
            cells,
            knock_wait: 0,
            since_knock: 999,
            struck: Vec::new(),
        };
        boat.set_room(0, 7, 4, Room::Crate);
        boat.set_room(0, 6, 3, Room::Barrel);
        boat.set_room(0, 9, 5, Room::Fishing);
        // A small stove from the first minute, so the crew eat cooked.
        boat.set_room(0, 10, 3, Room::Stove);
        boat
    }

    pub fn cell(&self, floor: u8, col: i32, row: i32) -> Option<&BoatCell> {
        self.cells
            .iter()
            .find(|c| c.floor == floor && c.col == col && c.row == row)
    }

    pub fn cell_mut(&mut self, floor: u8, col: i32, row: i32) -> Option<&mut BoatCell> {
        self.cells
            .iter_mut()
            .find(|c| c.floor == floor && c.col == col && c.row == row)
    }

    pub fn set_room(&mut self, floor: u8, col: i32, row: i32, room: Room) {
        if let Some(cell) = self.cell_mut(floor, col, row) {
            cell.room = room;
            cell.fill = 0;
            cell.dirt = 0;
            cell.wet = 0;
            cell.tended = 0;
        }
    }

    pub fn has(&self, floor: u8, col: i32, row: i32) -> bool {
        self.cell(floor, col, row).is_some()
    }

    /// The hull's cells.
    pub fn hull(&self) -> impl Iterator<Item = &BoatCell> {
        self.cells.iter().filter(|c| c.floor == 0)
    }

    /// The box of the hull in cells: (min col, min row, max col, max row).
    pub fn hull_cells_box(&self) -> (i32, i32, i32, i32) {
        let mut b = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
        for c in self.hull() {
            b.0 = b.0.min(c.col);
            b.1 = b.1.min(c.row);
            b.2 = b.2.max(c.col);
            b.3 = b.3.max(c.row);
        }
        b
    }

    /// The hull's box in the world.
    pub fn hull_rect(&self) -> Rect {
        let (c0, r0, c1, r1) = self.hull_cells_box();
        Rect::new(
            self.pos.x + c0 as f32 * CELL,
            self.pos.y + r0 as f32 * CELL,
            (c1 - c0 + 1) as f32 * CELL,
            (r1 - r0 + 1) as f32 * CELL,
        )
    }

    pub fn center(&self) -> Vec2 {
        self.hull_rect().center()
    }

    /// A cell's rect in the world, before the lift of its floor.
    pub fn cell_rect(&self, col: i32, row: i32) -> Rect {
        Rect::new(
            self.pos.x + col as f32 * CELL,
            self.pos.y + row as f32 * CELL,
            CELL,
            CELL,
        )
    }

    /// The cell under a world point on floor 0's grid, in or out of the boat.
    pub fn grid_at(&self, p: Vec2) -> (i32, i32) {
        (
            ((p.x - self.pos.x) / CELL).floor() as i32,
            ((p.y - self.pos.y) / CELL).floor() as i32,
        )
    }

    pub fn count(&self, room: Room) -> usize {
        self.cells.iter().filter(|c| c.room == room).count()
    }

    pub fn hull_count(&self) -> usize {
        self.hull().count()
    }

    /// The highest floor with a cell, 0 for the deck alone.
    pub fn top_floor(&self) -> u8 {
        self.cells.iter().map(|c| c.floor).max().unwrap_or(0)
    }

    /// How many cells leak, and how much in all.
    pub fn leaks(&self) -> u32 {
        self.hull().map(|c| u32::from(c.leak)).sum()
    }

    /// The four neighbours on the same floor.
    pub fn neighbours(col: i32, row: i32) -> [(i32, i32); 4] {
        [
            (col - 1, row),
            (col + 1, row),
            (col, row - 1),
            (col, row + 1),
        ]
    }

    /// Whether every cell of each floor is joined to the others of its floor.
    pub fn connected(&self, floor: u8) -> bool {
        let on: Vec<&BoatCell> = self.cells.iter().filter(|c| c.floor == floor).collect();
        let Some(first) = on.first() else { return true };
        let mut seen = vec![(first.col, first.row)];
        let mut i = 0;
        while i < seen.len() {
            let (c, r) = seen[i];
            for (nc, nr) in Boat::neighbours(c, r) {
                if self.has(floor, nc, nr) && !seen.contains(&(nc, nr)) {
                    seen.push((nc, nr));
                }
            }
            i += 1;
        }
        seen.len() == on.len()
    }

    /// The hull's mass, which slows steering.
    pub fn mass(&self) -> f32 {
        self.cells.len() as f32
    }

    /// What the sails on the boat pull, in sails: half as much again for one
    /// set from a lookout beside it.
    pub fn sails(&self) -> f32 {
        let watched = crate::pairs::count(self, crate::pairs::Pair::Crosstrees);
        self.count(Room::Sail) as f32 + 0.5 * watched as f32
    }
}

/// The most an island pushes the hull aside in a step, px: a boat that runs
/// onto its head slides off one way or the other.
pub const ISLAND_PUSH: f32 = 6.0;

/// What steers the boat this step: up and down, -1 to 1.
///
/// Where the river forks, `side` picks the way round the island: -1 above it,
/// 1 below. Elsewhere it changes nothing.
pub fn autopilot(boat: &Boat, river: &River, look: f32, want_y: Option<f32>, side: i8) -> f32 {
    let hull = boat.hull_rect();
    let cy = hull.center().y;
    let ahead = hull.right() + look * 0.5;
    // Aim for the middle of the water a little ahead, or of the way picked
    // when an island is coming.
    let far = ahead + 260.0;
    let aim_x = if river.island_half(far) > 0.0 && river.island_half(ahead) <= 0.0 {
        far
    } else {
        ahead
    };
    let (top, bottom) = river.lane(aim_x, side);
    let mut target = (top + bottom) * 0.5;
    // A thing worth catching pulls the aim toward it, but never past the water's edge.
    if let Some(y) = want_y {
        let (top, bottom) = river.lane(ahead, side);
        let mid = (top + bottom) * 0.5;
        let room = (bottom - top) * 0.5 - hull.h * 0.5 - 8.0;
        target = y.clamp(mid - room.max(0.0), mid + room.max(0.0));
    }
    // Keep inside the water at the boat's own x and ahead.
    let (mut lo, mut hi) = (f32::MIN, f32::MAX);
    for x in [hull.x, hull.center().x, hull.right(), ahead] {
        let (top, bottom) = river.lane(x, side);
        lo = lo.max(top + hull.h * 0.5 + 6.0);
        hi = hi.min(bottom - hull.h * 0.5 - 6.0);
    }
    if lo > hi {
        let mid = (lo + hi) * 0.5;
        lo = mid;
        hi = mid;
    }
    target = target.clamp(lo, hi);
    // Rocks alongside and ahead: aim for the nearest lane clear of all of
    // them, so a long boat does not dodge one rock into the next.
    let blocked: Vec<(f32, f32)> = river
        .rocks_between(hull.x - 16.0, hull.right() + look)
        .iter()
        .map(|rock| {
            let reach = hull.h * 0.5 + rock.radius + 8.0;
            (rock.pos.y - reach, rock.pos.y + reach)
        })
        .collect();
    if !blocked.is_empty() {
        let clear = |y: f32| blocked.iter().all(|&(a, b)| y <= a || y >= b);
        let mut candidates = vec![target, cy.clamp(lo, hi), lo, hi];
        for &(a, b) in &blocked {
            candidates.push(a);
            candidates.push(b);
        }
        let best = candidates
            .into_iter()
            .filter(|&y| y >= lo && y <= hi && clear(y))
            .min_by(|a, b| {
                let da = (a - target).abs() + (a - cy).abs() * 0.5;
                let db = (b - target).abs() + (b - cy).abs() * 0.5;
                da.total_cmp(&db)
            });
        if let Some(y) = best {
            target = y;
        } else {
            // No clear lane: the one that overlaps the rocks least.
            let overlap = |y: f32| -> f32 {
                blocked
                    .iter()
                    .map(|&(a, b)| (y - a).min(b - y).max(0.0))
                    .sum()
            };
            let steps = 24;
            target = (0..=steps)
                .map(|i| lo + (hi - lo) * i as f32 / steps as f32)
                .min_by(|a, b| overlap(*a).total_cmp(&overlap(*b)))
                .unwrap_or(target);
        }
    }
    let error = target - cy;
    let want_v = (error * 1.6).clamp(-60.0, 60.0);
    ((want_v - boat.vy) / 30.0).clamp(-1.0, 1.0)
}

/// The numbers of the boat's motion, from `[boat]` in the tuning.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoatTuning {
    /// How fast steering changes the speed across, pixels a second squared, for a boat of 15 cells.
    pub steer_accel: f32,
    /// The most speed across, pixels a second.
    pub steer_max: f32,
    /// How fast the speed across dies away with no steering, a share a second.
    pub drag: f32,
    /// Speed each sail adds, pixels a second.
    pub sail_push: f32,
    /// Share of the speed each point of leak takes away.
    pub leak_drag: f32,
    /// Steps between knocks that can hurt the hull.
    pub knock_wait: u32,
    /// Steps the anchor holds the boat before it drags free.
    #[serde(default = "anchor_hold")]
    pub anchor_hold: u32,
    /// Steps after the anchor comes up before it can be dropped again.
    #[serde(default = "anchor_rest")]
    pub anchor_rest: u32,
}

fn anchor_hold() -> u32 {
    3600
}

fn anchor_rest() -> u32 {
    1200
}

/// What the water did to the boat in a step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Knock {
    None,
    /// The hull hit a bank or a rock at this cell.
    Hit {
        col: i32,
        row: i32,
        rock: bool,
    },
}

/// Moves the boat one step: down the river with the current, across with `steer`.
/// It never moves upstream.
pub fn drift(boat: &mut Boat, river: &River, steer: f32, current: f32, t: &BoatTuning) -> Knock {
    let mass = (boat.mass() / 15.0).max(1.0).sqrt();
    let accel = t.steer_accel / mass;
    let max = t.steer_max / mass.sqrt();
    if steer.abs() > 0.01 {
        boat.vy += steer.clamp(-1.0, 1.0) * accel * DT;
    } else {
        boat.vy -= boat.vy * (t.drag * DT).min(1.0);
    }
    boat.vy = boat.vy.clamp(-max, max);

    let hull = boat.hull_rect();
    let leak = (boat.leaks() as f32 * t.leak_drag).min(0.6);
    let speed = ((current * river.current(hull.center().x) + boat.sails() * t.sail_push)
        * (1.0 - leak))
        .max(0.0);
    boat.vx = speed;
    boat.pos.x += speed * DT;
    boat.pos.y += boat.vy * DT;
    boat.knock_wait = boat.knock_wait.saturating_sub(1);
    boat.since_knock = (boat.since_knock + 1).min(10_000);

    let mut knock = Knock::None;
    // Banks: sample along the hull, and push back what pokes out of the water.
    let hull = boat.hull_rect();
    let mut push = 0.0f32;
    let mut at = (0.0, 0.0);
    let samples = ((hull.w / 6.0).ceil() as i32).max(2);
    for i in 0..=samples {
        let x = hull.x + hull.w * i as f32 / samples as f32;
        let over_top = river.top(x) + 2.0 - hull.y;
        if over_top > push.abs() && over_top > 0.0 {
            push = over_top;
            at = (x, hull.y);
        }
        let over_bottom = hull.bottom() - (river.bottom(x) - 2.0);
        if over_bottom > push.abs() && over_bottom > 0.0 {
            push = -over_bottom;
            at = (x, hull.bottom() - 1.0);
        }
        // An island in the middle: push the hull back to the side it is on.
        let ih = river.island_half(x);
        if ih > 0.0 {
            let c = river.center(x);
            if hull.center().y < c {
                let over = (hull.bottom() - (c - ih - 2.0)).min(ISLAND_PUSH);
                if over > push.abs() && over > 0.0 {
                    push = -over;
                    at = (x, hull.bottom() - 1.0);
                }
            } else {
                let over = (c + ih + 2.0 - hull.y).min(ISLAND_PUSH);
                if over > push.abs() && over > 0.0 {
                    push = over;
                    at = (x, hull.y);
                }
            }
        }
    }
    if push != 0.0 {
        boat.pos.y += push;
        let hard = boat.vy.abs() > 18.0;
        boat.vy = -boat.vy * 0.3;
        if hard && boat.knock_wait == 0 {
            let (col, row) = boat.grid_at(vec2(at.0, at.1));
            knock = Knock::Hit {
                col,
                row,
                rock: false,
            };
        }
    }
    // Rocks: a circle against the hull's cells.
    let hull = boat.hull_rect();
    boat.struck.retain(|&x| x as f32 > hull.x - 40.0);
    for rock in river.rocks_between(hull.x - 12.0, hull.right() + 12.0) {
        let nearest = vec2(
            rock.pos.x.clamp(hull.x, hull.right()),
            rock.pos.y.clamp(hull.y, hull.bottom()),
        );
        let d = rock.pos - nearest;
        let len = d.length();
        if len < rock.radius {
            // Push the boat across the river, away from the rock.
            let side = if rock.pos.y > hull.center().y {
                -1.0
            } else {
                1.0
            };
            boat.pos.y += side * (rock.radius - len + 0.5).min(4.0);
            boat.vy = side * 20.0;
            let id = rock.pos.x.round() as i32;
            if boat.knock_wait == 0 && !boat.struck.contains(&id) {
                boat.struck.push(id);
                let (col, row) = boat.grid_at(nearest);
                knock = Knock::Hit {
                    col,
                    row,
                    rock: true,
                };
            }
        }
    }
    if let Knock::Hit { .. } = knock {
        boat.knock_wait = t.knock_wait;
        boat.since_knock = 0;
    }
    knock
}

/// The hull cell nearest a grid place, to take a knock.
pub fn nearest_hull_cell(boat: &Boat, col: i32, row: i32) -> Option<(i32, i32)> {
    boat.hull()
        .min_by_key(|c| ((c.col - col).abs() + (c.row - row).abs(), c.col, c.row))
        .map(|c| (c.col, c.row))
}
