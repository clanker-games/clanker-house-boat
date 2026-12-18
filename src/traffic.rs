//! Other boats on the river: now and then a paddle steamer comes up from
//! behind, overtakes on the far side and churns away downstream.

use crate::World;
use crate::boat::Boat;
use crate::colors::*;
use crate::draw::fl;
use crate::river::River;
use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// The steamer's size from above, pixels.
pub const LEN: f32 = 64.0;
pub const BEAM: f32 = 22.0;
/// How much faster than the current it goes, pixels a second.
const PUSH: f32 = 42.0;
/// The mile of the first steamer, then miles between them.
pub const FIRST_MILE: u32 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Steamer {
    /// Its middle.
    pub pos: Vec2,
    /// Where it keeps across the river, from the middle of the water.
    pub off: f32,
    /// Where the houseboat keeps meanwhile, from the middle of the water.
    pub boat_off: f32,
    /// Whether it has passed the houseboat yet.
    pub passed: bool,
    /// Steps it has been on the river, for the paddle and the smoke.
    pub age: u32,
}

/// The gap the steamer leaves between itself and the houseboat, pixels.
const GAP: f32 = 12.0;

/// Where across the river a steamer keeping `off` from the middle is, at `x`,
/// kept inside the water.
pub fn lane(river: &River, x: f32, off: f32) -> f32 {
    let room = (river.half_width(x) - BEAM * 0.5 - 6.0).max(0.0);
    river.center(x) + off.clamp(-room, room)
}

/// Where the steamer would keep to pass the boat close alongside, and where the
/// boat keeps meanwhile, if the water is wide enough here and a little way on.
pub fn way_past(boat: &Boat, river: &River) -> Option<(f32, f32)> {
    let hull = boat.hull_rect();
    let c = hull.center();
    let boat_off = c.y - river.center(c.x);
    let apart = hull.h * 0.5 + GAP + BEAM * 0.5;
    // Toward the middle first: there is usually more room that way.
    let toward = if boat_off > 0.0 { -1.0 } else { 1.0 };
    // A long boat across a bend takes up more of the river than its own beam.
    let centers = (0..=4).map(|k| river.center(hull.x + hull.w * k as f32 / 4.0));
    let (lo, hi) = centers.fold((f32::MAX, f32::MIN), |(a, b), c| (a.min(c), b.max(c)));
    let need = hull.h + (hi - lo) + GAP + BEAM + 20.0;
    let wide = (0..16).all(|k| {
        let x = hull.x - 200.0 + k as f32 * 100.0;
        river.half_width(x) * 2.0 >= need
    });
    // Not through rocks, where the houseboat gets knocked about, and not near
    // a fork, where an island would part the two.
    if !wide
        || !crate::forks::between(river.seed, hull.x - 1500.0, hull.right() + 3000.0).is_empty()
        || !river
            .rocks_between(hull.x - 200.0, hull.right() + 1300.0)
            .is_empty()
    {
        return None;
    }
    [toward, -toward].into_iter().find_map(|side| {
        let off = boat_off + side * apart;
        let fits = (0..8).all(|k| {
            let x = hull.x - 200.0 + k as f32 * 150.0;
            off.abs() <= river.half_width(x) - BEAM * 0.5 - 8.0
        });
        fits.then_some((off, boat_off))
    })
}

/// What the steamer did in a step.
pub enum Moment {
    None,
    Passed,
    Gone,
}

impl Steamer {
    pub fn new(boat: &Boat, river: &River, camera_x: f32, off: f32, boat_off: f32) -> Steamer {
        let x = camera_x.min(boat.hull_rect().x) - LEN;
        Steamer {
            pos: vec2(x, lane(river, x, off)),
            off,
            boat_off,
            passed: false,
            age: 0,
        }
    }

    pub fn rect(&self) -> Rect {
        Rect::new(self.pos.x - LEN * 0.5, self.pos.y - BEAM * 0.5, LEN, BEAM)
    }

    /// Whether it passes on the top side of the houseboat.
    pub fn above(&self) -> bool {
        self.off < self.boat_off
    }

    pub fn step(&mut self, river: &River, current: f32, boat: &Boat, view_right: f32) -> Moment {
        self.age += 1;
        let hull = boat.hull_rect();
        let mut speed = current * river.current(self.pos.x) + PUSH;
        let r = self.rect();
        let near = r.right() > hull.x - 80.0 && r.x < hull.right() + 10.0;
        // Out in the river it keeps its line; near the boat, a gap from its side.
        let mut want = if !near {
            river.center(self.pos.x) + self.off
        } else if self.above() {
            hull.y - GAP - BEAM * 0.5
        } else {
            hull.bottom() + GAP + BEAM * 0.5
        };
        // Near the boat it may go right up to the bank to keep clear of it.
        let margin = if near { -4.0 } else { 4.0 };
        let room = (river.half_width(self.pos.x) - BEAM * 0.5 - margin).max(0.0);
        let c = river.center(self.pos.x);
        want = want.clamp(c - room, c + room);
        self.pos.y += ((want - self.pos.y) * 0.2).clamp(-2.0, 2.0);
        // Behind the boat with no room yet to pass: slow down and wait.
        let r = self.rect();
        let gap = if self.above() {
            hull.y - r.bottom()
        } else {
            r.y - hull.bottom()
        };
        // Room to get by beside the boat here and over the stretch the two will
        // cover while it passes.
        let clear_way = {
            let mut x = r.right();
            let mut ok = true;
            while x < hull.right() + LEN + 400.0 {
                ok &= river.half_width(x) * 2.0 - hull.h - 12.0 >= BEAM + 6.0;
                x += 24.0;
            }
            let mut x = r.right();
            while x < hull.right() {
                let room = if self.above() {
                    hull.y - river.top(x)
                } else {
                    river.bottom(x) - hull.bottom()
                };
                ok &= room >= BEAM + 3.0;
                x += 24.0;
            }
            ok
        };
        if near && r.right() <= hull.x + 2.0 && (gap < GAP * 0.5 || !clear_way) {
            speed = speed.min(boat.vx.max(0.0));
        } else if near && gap < 4.0 {
            // Alongside and squeezed: put on steam to get by.
            speed += PUSH * 2.0;
        }
        self.pos.x += speed * DT;
        if !self.passed && self.rect().x > hull.right() {
            self.passed = true;
            return Moment::Passed;
        }
        if self.rect().x > view_right + 40.0 {
            return Moment::Gone;
        }
        Moment::None
    }

    /// Where the helm keeps the houseboat while the steamer goes by: over toward
    /// the far bank, from when the steamer shows until it is past.
    pub fn keep_clear(&self, boat: &Boat, river: &River) -> Option<f32> {
        let hull = boat.hull_rect();
        if self.rect().x > hull.right() + 30.0 {
            return None;
        }
        let ahead = hull.right() + 40.0;
        let half = hull.h * 0.5 + 10.0;
        Some(if self.above() {
            river.bottom(ahead) - half
        } else {
            river.top(ahead) + half
        })
    }
}

/// The next mile a steamer comes, after one at `mile`: six to ten miles on.
pub fn next_mile(seed: u32, mile: u32) -> u32 {
    mile + 6 + crate::river::hash(seed ^ 0x57EA, mile) % 5
}

/// The steamer, its wake and its smoke. Drawn with the boats.
pub fn draw(w: &World, d: &mut DrawList) {
    let Some(s) = &w.steamer else {
        return;
    };
    let r = s.rect();
    let x = r.x.floor();
    let y = r.y.floor();
    let t = s.age as f32 / 60.0;
    // The wake: two lines of foam spreading back from the stern.
    for k in 0..6 {
        let back = 8.0 + k as f32 * 10.0;
        let spread = 3.0 + k as f32 * 3.0;
        let a = (220.0 - k as f32 * 34.0) as u8;
        let c = Color::rgba(200, 228, 226, a);
        d.rect(Rect::new(x - back, y - spread + 2.0, 6.0, 1.0), c)
            .tag("steamer_wake", k);
        d.rect(Rect::new(x - back, y + BEAM + spread - 3.0, 6.0, 1.0), c)
            .tag("steamer_wake", k);
    }
    // Shadow, hull and the white decks.
    d.rect(Rect::new(x + 3.0, y + 3.0, LEN, BEAM), INK)
        .blend(Blend::Darker)
        .tag("steamer", 0);
    d.rect(Rect::new(x, y, LEN - 6.0, BEAM), WOOD1)
        .tag("steamer", 0);
    // A pointed bow.
    for i in 0..6 {
        let inset = i as f32 * 1.6;
        d.rect(
            Rect::new(x + LEN - 6.0 + i as f32, y + inset, 1.0, BEAM - inset * 2.0),
            WOOD1,
        )
        .tag("steamer", 0);
    }
    d.rect(Rect::new(x + 10.0, y + 2.0, LEN - 20.0, BEAM - 4.0), WHITE)
        .tag("steamer", 1);
    d.rect(
        Rect::new(x + 10.0, y + BEAM * 0.5 - 1.0, LEN - 20.0, 1.0),
        ROOF2,
    )
    .tag("steamer", 1);
    d.rect(
        Rect::new(x + 18.0, y + 5.0, LEN - 34.0, BEAM - 10.0),
        CLOTH2,
    )
    .tag("steamer", 2);
    // The paddle wheel at the stern, turning.
    d.rect(Rect::new(x - 8.0, y + 2.0, 9.0, BEAM - 4.0), WOOD2)
        .tag("steamer_wheel", 0);
    let turn = (s.age / 5 % 3) as f32;
    let mut px = x - 7.0 + turn;
    while px < x {
        d.rect(Rect::new(px, y + 2.0, 1.0, BEAM - 4.0), WOOD0)
            .tag("steamer_wheel", 1);
        px += 3.0;
    }
    // Passengers along the rails.
    for k in 0..5 {
        let px = x + 14.0 + k as f32 * 8.0;
        let c = [ROOF3, CLOTH0, FIRE1, WATER4, LEAF4][k as usize];
        d.rect(Rect::new(px, y + 2.0, 2.0, 2.0), c)
            .tag("steamer_folk", k);
        if k % 2 == 1 {
            d.rect(Rect::new(px + 2.0, y + BEAM - 4.0, 2.0, 2.0), c)
                .tag("steamer_folk", k + 5);
        }
    }
    // Two funnels with smoke streaming back.
    for (f, fx) in [(0u32, 26.0), (1, 36.0)] {
        let c = vec2(x + fx, y + BEAM * 0.5);
        d.circle(c, 3.0, INK).tag("steamer_funnel", f);
        d.circle(c, 2.0, ROOF1).tag("steamer_funnel", f);
        for k in 0..4 {
            let phase = (t * 0.9 + k as f32 * 0.25 + f as f32 * 0.12) % 1.0;
            let p = c + vec2(
                -phase * 30.0,
                -phase * 16.0 + trig::sin(t * 2.0 + k as f32) * 1.5,
            );
            let a = (150.0 * (1.0 - phase)) as u8;
            d.circle(fl(p), 2.0 + phase * 4.0, Color::rgba(110, 108, 116, a))
                .tag("steamer_smoke", f * 4 + k);
        }
    }
}

/// Its lit windows after dark.
pub fn lights(w: &World, d: &mut DrawList) {
    let Some(s) = &w.steamer else {
        return;
    };
    let r = s.rect();
    for k in 0..3 {
        let p = vec2(r.x + 18.0 + k as f32 * 14.0, r.center().y);
        d.light(p, 22.0, Color::rgb(255, 210, 140))
            .bands(4)
            .dither()
            .tag("steamer_light", k);
    }
}
