//! The ship's dog: found paddling in the river once in a voyage, it pads about
//! the deck, stops to sniff, and curls up to sleep at night. It needs nothing
//! and changes nothing but the crew's company.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::boat::Boat;

/// The mile the dog first shows up ahead, and how many miles later it comes
/// round again if it was missed.
pub const FIRST_MILE: u32 = 6;
pub const AGAIN_MILES: u32 = 4;

/// Cells a second it trots.
const TROT: f32 = 1.6;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pet {
    /// Where it is, in cells from the grid's corner, on the deck.
    pub at: Vec2,
    /// The middle of the cell it is trotting to.
    pub to: Vec2,
    /// Steps it stays put before it moves on.
    pub wait: u32,
    /// Which way it faces: true for the right.
    pub right: bool,
}

fn standable(boat: &Boat, col: i32, row: i32) -> bool {
    boat.cell(0, col, row).is_some_and(|c| c.room.walkable())
}

impl Pet {
    /// A dog just come aboard, on the first deck cell there is.
    pub fn new(boat: &Boat) -> Pet {
        let at = boat
            .cells
            .iter()
            .find(|c| c.floor == 0 && c.room.walkable())
            .map(|c| vec2(c.col as f32 + 0.5, c.row as f32 + 0.5))
            .unwrap_or(vec2(0.5, 0.5));
        Pet {
            at,
            to: at,
            wait: 60,
            right: true,
        }
    }

    /// One step: trot toward where it is going, or wait there, or pick a
    /// neighbouring cell to go to next. Asleep at night, it stays put longer.
    pub fn step(&mut self, boat: &Boat, rng: &mut Rng, night: bool) {
        let cell = (self.at.x.floor() as i32, self.at.y.floor() as i32);
        if !standable(boat, cell.0, cell.1) {
            *self = Pet::new(boat);
            return;
        }
        let gap = self.to - self.at;
        let len = gap.length();
        if len > 0.01 {
            let step = TROT * DT;
            if len <= step {
                self.at = self.to;
            } else {
                self.at += gap * (step / len);
            }
            if gap.x.abs() > 0.05 {
                self.right = gap.x > 0.0;
            }
            return;
        }
        if self.wait > 0 {
            self.wait -= 1;
            return;
        }
        let dirs = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        let start = (rng.u32() % 4) as usize;
        for k in 0..4 {
            let (dc, dr) = dirs[(start + k) % 4];
            let (c, r) = (cell.0 + dc, cell.1 + dr);
            if standable(boat, c, r) {
                self.to = vec2(c as f32 + 0.5, r as f32 + 0.5);
                break;
            }
        }
        self.wait = if night {
            rng.range_i32(900, 2400) as u32
        } else if rng.u32().is_multiple_of(4) {
            rng.range_i32(240, 600) as u32
        } else {
            rng.range_i32(10, 90) as u32
        };
    }

    /// Whether it is lying down asleep.
    pub fn asleep(&self, night: bool) -> bool {
        night && self.wait > 600
    }

    /// Whether it is on its way somewhere.
    pub fn trotting(&self) -> bool {
        (self.to - self.at).length() > 0.01
    }
}
