//! Winter ice: floes come down the river in winter. They cannot be hooked; the
//! helm steers round them when it can, and one that grinds along the hull
//! springs a leak. In spring the last of them melt away.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::boat::{Boat, CELL};
use crate::colors::*;
use crate::draw::fl;
use crate::river::{River, hash, hash3};

/// Pixels between the places a floe may float, along the river.
pub const SPACING: f32 = 360.0;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Floe {
    pub id: u32,
    pub pos: Vec2,
    pub r: f32,
    /// Whether it has struck the hull already: each floe springs one leak at most.
    pub struck: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Ice {
    pub floes: Vec<Floe>,
    /// The next place along the river a floe may float, by its number.
    pub next: u32,
}

/// Whether a floe floats at place `k`, and where across and how big.
fn place(seed: u32, k: u32) -> Option<(f32, f32, f32)> {
    let h = hash(seed ^ 0x1CE5, k);
    if !h.is_multiple_of(2) {
        return None;
    }
    let jx = (hash3(seed ^ 0x1CE5, k, 1) % 1000) as f32 / 1000.0;
    let jy = (hash3(seed ^ 0x1CE5, k, 2) % 1000) as f32 / 1000.0;
    let jr = hash3(seed ^ 0x1CE5, k, 3) % 9;
    Some((
        k as f32 * SPACING + jx * SPACING * 0.6,
        jy * 1.7 - 0.85,
        6.0 + jr as f32,
    ))
}

/// What happened with the ice this step.
pub struct Strike {
    pub col: i32,
    pub row: i32,
}

impl Ice {
    /// Puts floes ahead of the view in winter, moves them with the current,
    /// melts them out of winter, and drops what is far behind.
    pub fn step(
        &mut self,
        river: &River,
        winter: bool,
        view_left: f32,
        view_w: f32,
        current: f32,
        speed: f32,
    ) {
        let ahead = view_left + view_w + 120.0;
        while (self.next as f32) * SPACING < ahead {
            let k = self.next;
            self.next += 1;
            if !winter {
                continue;
            }
            let Some((x, across, r)) = place(river.seed, k) else {
                continue;
            };
            if x < view_left + view_w {
                // Never in sight as it appears.
                continue;
            }
            let half = (river.half_width(x) - r - 2.0).max(0.0);
            let pos = vec2(x, river.center(x) + across * half);
            if river.in_water(pos) {
                self.floes.push(Floe {
                    id: k,
                    pos,
                    r,
                    struck: false,
                });
            }
        }
        for f in &mut self.floes {
            // They keep their place across the channel as it bends.
            let off = f.pos.y - river.center(f.pos.x);
            f.pos.x += current * river.current(f.pos.x) * speed / 60.0;
            f.pos.y = river.center(f.pos.x) + off;
            if !winter {
                f.r -= 0.01;
            }
            let c = river.center(f.pos.x);
            let half = (river.half_width(f.pos.x) - f.r - 2.0).max(0.0);
            f.pos.y = f.pos.y.clamp(c - half, c + half);
            f.pos.y = river.keep_in_channel(f.pos.x, f.pos.y, f.r + 2.0);
        }
        let behind = view_left - 160.0;
        self.floes.retain(|f| f.pos.x > behind && f.r >= 3.0);
    }

    /// Floes against the hull are shoved aside; the first touch of each springs
    /// a leak in the hull cell it hit, which is returned.
    pub fn shove(&mut self, boat: &Boat, river: &River) -> Vec<Strike> {
        let hull = boat.hull_rect();
        let mut out = Vec::new();
        for f in &mut self.floes {
            let near = Rect::new(
                hull.x - f.r,
                hull.y - f.r,
                hull.w + f.r * 2.0,
                hull.h + f.r * 2.0,
            );
            if !near.contains(f.pos) {
                continue;
            }
            let reach = f.r + CELL * 0.5;
            let mut best: Option<(f32, i32, i32)> = None;
            for cell in boat.hull() {
                let d = (boat.cell_rect(cell.col, cell.row).center() - f.pos).length();
                if d < reach && best.is_none_or(|(bd, _, _)| d < bd) {
                    best = Some((d, cell.col, cell.row));
                }
            }
            let Some((_, col, row)) = best else {
                continue;
            };
            if !f.struck {
                f.struck = true;
                out.push(Strike { col, row });
            }
            // Pushed out to the nearer side.
            let side = if f.pos.y < hull.center().y { -1.0 } else { 1.0 };
            let c = river.center(f.pos.x);
            let half = (river.half_width(f.pos.x) - f.r - 2.0).max(0.0);
            f.pos.y = (f.pos.y + side * 2.5).clamp(c - half, c + half);
            f.pos.y = river.keep_in_channel(f.pos.x, f.pos.y, f.r + 2.0);
        }
        out
    }

    /// Where across the river the helm should aim to keep clear of the nearest
    /// floe ahead or alongside, if one is near its way: held where it is when it
    /// is clear already, else far enough to the side the boat is on, or the
    /// other side if that has no room.
    pub fn dodge(&self, boat: &Boat, river: &River) -> Option<f32> {
        let hull = boat.hull_rect();
        let c = hull.center();
        let half = hull.h * 0.5;
        let mut near: Option<&Floe> = None;
        for f in &self.floes {
            // Ahead, or still alongside and not yet clear of the stern.
            let dx = f.pos.x - hull.right();
            if f.struck || !(-(hull.w + f.r)..240.0).contains(&dx) {
                continue;
            }
            if (f.pos.y - c.y).abs() > half + f.r + 30.0 {
                continue;
            }
            if near.is_none_or(|n| f.pos.x < n.pos.x) {
                near = Some(f);
            }
        }
        let f = near?;
        let gap = half + f.r + 14.0;
        if (f.pos.y - c.y).abs() >= gap {
            return Some(c.y);
        }
        let x = f.pos.x.max(c.x);
        let top = river.top(x) + half + 4.0;
        let bottom = river.bottom(x) - half - 4.0;
        let above = f.pos.y - gap;
        let below = f.pos.y + gap;
        let ways = if c.y < f.pos.y {
            [above, below]
        } else {
            [below, above]
        };
        ways.into_iter().find(|y| (top..=bottom).contains(y))
    }
}

/// The floes, with a shadow, drawn on the water.
pub fn draw(ice: &Ice, view: Rect, d: &mut DrawList) {
    let seen: Vec<&Floe> = ice.floes.iter().filter(|f| view.contains(f.pos)).collect();
    for f in &seen {
        d.circle(fl(f.pos) + vec2(2.0, 2.0), f.r, INK)
            .blend(Blend::Darker)
            .tag("ice_shadow", f.id);
    }
    for f in &seen {
        let p = fl(f.pos);
        let h = hash(f.id, 0x1CE);
        // A lumpy edge: the floe and two smaller lumps round it.
        let a = (h % 360) as f32 * 0.01745;
        let lump = (f.r * 0.6).max(2.0);
        let o1 = vec2(trig::cos(a), trig::sin(a)) * f.r * 0.6;
        let o2 = vec2(trig::cos(a + 2.4), trig::sin(a + 2.4)) * f.r * 0.55;
        d.circle(p + o1, lump, SNOW1).tag("ice", f.id);
        d.circle(p + o2, lump, SNOW1).tag("ice", f.id);
        d.circle(p, f.r, SNOW1).tag("ice", f.id);
        d.circle(p - vec2(1.0, 1.0), f.r - 1.5, SNOW2)
            .tag("ice", f.id);
        // A crack across the top.
        d.line(
            p - vec2(f.r * 0.4, 0.0),
            p + vec2(f.r * 0.3, f.r * 0.3),
            SNOW0,
        )
        .tag("ice", f.id);
    }
}
