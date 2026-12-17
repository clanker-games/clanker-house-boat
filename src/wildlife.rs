//! Life along the river, drawn from the seed and the clock and kept nowhere:
//! ducks paddling by the banks, fish that jump, deer drinking in the hills,
//! sheep in the fields, birds crossing high up, fireflies by the banks on
//! a dry night and the moon on the water when the sky is clear. It changes
//! nothing.

use crate::World;
use crate::colors::*;
use crate::draw::fl;
use crate::river::{Region, hash, hash3, index_of, unit};
use engine::prelude::*;

const VIEW: Vec2 = Vec2 {
    x: crate::VIEW_W,
    y: crate::VIEW_H,
};

/// The stretches of river on screen, `size` px long each, with their hash.
fn stretches(w: &World, size: f32, salt: u32) -> impl Iterator<Item = (f32, u32)> + '_ {
    let x0 = w.camera.x - size;
    let x1 = w.camera.x + VIEW.x + size;
    (index_of(x0, size)..=index_of(x1, size))
        .map(move |n| (n as f32 * size, hash(w.river.seed ^ salt, n as u32)))
}

/// Whether a point is on screen, with a small margin.
fn seen(w: &World, p: Vec2) -> bool {
    Rect::new(
        w.camera.x - 12.0,
        w.camera.y - 12.0,
        VIEW.x + 24.0,
        VIEW.y + 24.0,
    )
    .contains(p)
}

/// Everything on the water and the banks, under the boat.
pub fn low(w: &World, d: &mut DrawList) {
    ducks(w, d);
    jumping_fish(w, d);
    deer(w, d);
    sheep(w, d);
}

/// What flies, over everything.
pub fn high(w: &World, d: &mut DrawList) {
    birds(w, d);
}

/// A family of ducks paddling slowly against the current near a bank, then
/// turning back, in the calm regions.
fn ducks(w: &World, d: &mut DrawList) {
    let t = w.tick as f32;
    for (x, h) in stretches(w, 260.0, 0xD0C) {
        let region = w.river.region(x);
        if w.season() == crate::weather::Season::Winter {
            continue;
        }
        let chance = match region {
            Region::Pines | Region::Farmland | Region::Marsh => 0.55,
            Region::Delta => 0.35,
            _ => 0.0,
        };
        if unit(h) >= chance {
            continue;
        }
        let sway = trig::sin(t * 0.004 + unit(hash(h, 1)) * core::f32::consts::TAU);
        let ax = x + 60.0 + unit(hash(h, 2)) * 140.0 + sway * 40.0;
        let side = if hash(h, 3).is_multiple_of(2) {
            1.0
        } else {
            -1.0
        };
        let heading = if trig::cos(t * 0.004 + unit(hash(h, 1)) * core::f32::consts::TAU) > 0.0 {
            1.0
        } else {
            -1.0
        };
        let count = 2 + hash(h, 4) % 4;
        for k in 0..count {
            let px = ax - heading * k as f32 * (if k == 0 { 0.0 } else { 7.0 } + 2.0);
            let half = w.river.half_width(px);
            let py = w.river.center(px) + side * (half - 10.0 - (k % 2) as f32 * 3.0);
            let p = fl(vec2(px, py + trig::sin(t * 0.05 + k as f32) * 0.6));
            if !seen(w, p) {
                continue;
            }
            let big = k == 0;
            let id = hash(h, 10 + k);
            // A ripple behind, the body, the head and its bill.
            d.line(
                p - vec2(heading * 6.0, -1.0),
                p - vec2(heading * 3.0, -1.0),
                FOAM,
            )
            .tag("duck", id);
            // The mother brown with a green head, the ducklings yellow.
            let (body, crown, r) = if big {
                (WOOD3, LEAF3, 3.0)
            } else {
                (FIRE2, FIRE2, 2.0)
            };
            d.circle(p + vec2(1.0, 1.0), r, INK)
                .blend(Blend::Darker)
                .tag("duck", id);
            d.circle(p, r, body).tag("duck", id);
            let head = p + vec2(heading * r, -1.5);
            d.circle(head, r * 0.6, crown).tag("duck", id);
            d.rect(
                Rect::new(head.x + heading * r * 0.6 - 0.5, head.y, 1.5, 1.0),
                FIRE1,
            )
            .tag("duck", id);
        }
    }
}

/// Now and then a fish leaps out of the water and falls back with a ring.
fn jumping_fish(w: &World, d: &mut DrawList) {
    let period = 420u64;
    for (x, h) in stretches(w, 120.0, 0xF15) {
        let offset = (hash(h, 1) as u64) % period;
        let phase = (w.tick + offset) % period;
        // Which leap this is, so each lands somewhere new.
        let leap = ((w.tick + offset) / period) as u32;
        let hl = hash3(h, leap, 7);
        if unit(hl) > 0.6 || phase > 50 {
            continue;
        }
        let px = x + unit(hash(hl, 2)) * 120.0;
        let half = w.river.half_width(px);
        let py = w.river.center(px) + (unit(hash(hl, 3)) * 2.0 - 1.0) * half * 0.7;
        let at = vec2(px, py);
        if !seen(w, at) || !w.river.in_water(at) || w.boat.hull_rect().contains(at) {
            continue;
        }
        let id = hl;
        if phase < 24 {
            // In the air: an arc, head first.
            let k = phase as f32 / 24.0;
            let up = trig::sin(k * core::f32::consts::PI) * 7.0;
            let p = fl(at + vec2(k * 10.0 - 5.0, -up));
            d.line(p, p + vec2(3.0, if k < 0.5 { -1.0 } else { 1.0 }), STONE3)
                .tag("fish_jump", id);
            d.rect(Rect::new(p.x, p.y, 2.0, 1.0), STONE2)
                .tag("fish_jump", id);
            if phase < 6 {
                d.circle(fl(at - vec2(5.0, 0.0)), 1.5 + phase as f32 * 0.3, FOAM)
                    .tag("fish_jump", id);
            }
        } else {
            // The ring where it fell back, spreading.
            let r = 1.0 + (phase - 24) as f32 * 0.25;
            let c = fl(at + vec2(5.0, 0.0));
            d.line(c - vec2(r, 0.0), c - vec2(r * 0.5, -r * 0.5), FOAM)
                .tag("fish_ring", id);
            d.line(c + vec2(r, 0.0), c + vec2(r * 0.5, -r * 0.5), FOAM)
                .tag("fish_ring", id);
            d.line(
                c - vec2(r * 0.5, r * 0.5),
                c + vec2(r * 0.5, -r * 0.5) - vec2(0.0, r),
                FOAM,
            )
            .tag("fish_ring", id);
        }
    }
}

/// Deer at the water's edge in the hills and pines, heads down, now and then
/// looking up.
fn deer(w: &World, d: &mut DrawList) {
    for (x, h) in stretches(w, 300.0, 0xDEE) {
        let region = w.river.region(x);
        if !matches!(region, Region::Highland | Region::Pines) || unit(h) > 0.45 {
            continue;
        }
        let px = x + 40.0 + unit(hash(h, 1)) * 220.0;
        let side = if hash(h, 2).is_multiple_of(2) {
            1.0
        } else {
            -1.0
        };
        let half = w.river.half_width(px);
        let py = w.river.center(px) + side * (half + 9.0);
        let count = 1 + hash(h, 3) % 2;
        for k in 0..count {
            let p = fl(vec2(px + k as f32 * 13.0, py + side * k as f32 * 3.0));
            if !seen(w, p) {
                continue;
            }
            let id = hash(h, 10 + k);
            let looks_up = ((w.tick / 90) as u32 + hash(h, 4 + k)).is_multiple_of(5);
            let face = if hash(h, 6 + k).is_multiple_of(2) {
                1.0
            } else {
                -1.0
            };
            d.rect(Rect::new(p.x - 4.0 + 1.0, p.y + 1.0, 9.0, 4.0), INK)
                .blend(Blend::Darker)
                .tag("deer", id);
            d.rect(Rect::new(p.x - 4.0, p.y - 2.0, 8.0, 4.0), WOOD2)
                .tag("deer", id);
            d.rect(Rect::new(p.x - 4.0, p.y - 2.0, 8.0, 1.0), WOOD3)
                .tag("deer", id);
            d.rect(
                Rect::new(p.x - face * 4.0 - 1.0, p.y - 2.0, 2.0, 2.0),
                SNOW1,
            )
            .tag("deer", id);
            // The head: down to the water, or up.
            let head = if looks_up {
                p + vec2(face * 5.0, -4.0)
            } else {
                p + vec2(face * 6.0, -side * 2.0 + 1.0)
            };
            d.line(p + vec2(face * 3.0, -1.0), head, WOOD2)
                .tag("deer", id);
            d.circle(head, 1.5, WOOD1).tag("deer", id);
            if looks_up {
                d.line(head + vec2(-1.0, -1.0), head + vec2(-2.0, -4.0), WOOD0)
                    .tag("deer", id);
                d.line(head + vec2(1.0, -1.0), head + vec2(2.0, -4.0), WOOD0)
                    .tag("deer", id);
            }
        }
    }
}

/// Sheep grazing on the farmland's banks, drifting a little as they eat.
fn sheep(w: &World, d: &mut DrawList) {
    for (x, h) in stretches(w, 200.0, 0x5EE) {
        if w.river.region(x) != Region::Farmland || unit(h) > 0.6 {
            continue;
        }
        let side = if hash(h, 2).is_multiple_of(2) {
            1.0
        } else {
            -1.0
        };
        let count = 3 + hash(h, 3) % 4;
        for k in 0..count {
            let hk = hash(h, 20 + k);
            let px =
                x + 30.0 + unit(hk) * 150.0 + trig::sin(w.tick as f32 * 0.002 + k as f32) * 4.0;
            let half = w.river.half_width(px);
            let py = w.river.center(px) + side * (half + 22.0 + unit(hash(hk, 1)) * 40.0);
            let p = fl(vec2(px, py));
            if !seen(w, p) {
                continue;
            }
            d.circle(p + vec2(1.0, 2.0), 3.0, INK)
                .blend(Blend::Darker)
                .tag("sheep", hk);
            d.circle(p, 3.0, SNOW1).tag("sheep", hk);
            d.circle(p + vec2(-0.5, -0.5), 2.0, SNOW2).tag("sheep", hk);
            let face = if hk.is_multiple_of(2) { 1.0 } else { -1.0 };
            d.circle(p + vec2(face * 3.0, 0.0), 1.3, INK)
                .tag("sheep", hk);
        }
    }
}

/// Every so often a line of birds crosses the screen high up, toward the sea.
fn birds(w: &World, d: &mut DrawList) {
    let period = 1500u64;
    let n = (w.tick / period) as u32;
    let phase = (w.tick % period) as f32;
    let h = hash(w.river.seed ^ 0xB1D, n);
    if unit(h) > 0.7 {
        return;
    }
    let travel = 600.0;
    if phase > travel {
        return;
    }
    let k = phase / travel;
    // Across the view in screen space, slightly downstream as the boat goes.
    let start = vec2(-40.0, 30.0 + unit(hash(h, 1)) * (VIEW.y - 120.0));
    let lead = start + vec2(k * (VIEW.x + 80.0), (unit(hash(h, 2)) - 0.5) * 60.0 * k);
    let count = 3 + hash(h, 3) % 5;
    let flap = (w.tick / 12).is_multiple_of(2);
    for b in 0..count {
        let row = b.div_ceil(2);
        let side = if b % 2 == 0 { 1.0 } else { -1.0 };
        let p = fl(w.camera + lead - vec2(row as f32 * 7.0, side * row as f32 * 5.0));
        let (back, spread) = if flap { (2.0, 4.0) } else { (4.0, 2.5) };
        let id = hash(h, 10 + b);
        d.line(p, p + vec2(-back, -spread), WHITE).tag("bird", id);
        d.line(p, p + vec2(-back, spread), WHITE).tag("bird", id);
        d.rect(Rect::new(p.x - 1.0, p.y, 2.0, 1.0), SNOW2)
            .tag("bird", id);
        // Its shadow on the ground, far below.
        d.rect(Rect::new(p.x - 2.0, p.y + 40.0, 4.0, 1.0), INK)
            .blend(Blend::Darker)
            .tag("bird_shadow", id);
    }
}

/// Whether the night is dry, for fireflies.
fn dry_night(w: &World) -> bool {
    w.night()
        && matches!(
            w.weather(),
            crate::weather::Weather::Clear | crate::weather::Weather::Cloudy
        )
}

/// The fireflies on screen now, and whether each is lit: small swarms over the
/// banks of the quiet regions on a dry night, each blinking on its own beat.
fn fireflies(w: &World) -> Vec<(Vec2, bool, u32)> {
    let mut out = Vec::new();
    if !dry_night(w)
        || !matches!(
            w.season(),
            crate::weather::Season::Summer | crate::weather::Season::Spring
        )
    {
        return out;
    }
    let t = w.tick as f32;
    for (x, h) in stretches(w, 220.0, 0xF1F) {
        let chance = match w.river.region(x) {
            Region::Marsh => 0.8,
            Region::Pines | Region::Farmland => 0.5,
            Region::Delta => 0.3,
            _ => 0.0,
        };
        if unit(h) >= chance {
            continue;
        }
        let cx = x + unit(hash(h, 1)) * 220.0;
        let top = unit(hash(h, 2)) < 0.5;
        let bank = if top {
            w.river.top(cx) - 14.0
        } else {
            w.river.bottom(cx) + 14.0
        };
        for k in 0..7u32 {
            let id = hash3(h, k, 3);
            let phase = unit(id) * core::f32::consts::TAU;
            let (s, c) = trig::sin_cos(t * 0.011 + phase);
            let wobble = trig::sin(t * 0.023 + phase * 2.0);
            let p = vec2(
                cx + (unit(hash(id, 4)) - 0.5) * 70.0 + c * 9.0,
                bank + (unit(hash(id, 5)) - 0.5) * 24.0 + s * 5.0 + wobble * 2.0,
            );
            if !seen(w, p) {
                continue;
            }
            let lit = trig::sin(t * 0.035 + phase * 3.0) > 0.35;
            out.push((fl(p), lit, id));
        }
    }
    out
}

/// The fireflies' light, inside the dark.
pub fn lights(w: &World, d: &mut DrawList) {
    for (p, lit, id) in fireflies(w) {
        if lit {
            d.light(p, 7.0, Color::rgb(200, 255, 120))
                .bands(2)
                .tag("firefly_light", id);
        }
    }
}

/// What glows over the dark: lit fireflies, and the moon's path on the water
/// on a clear night, which stays where the eye is as the boat moves.
pub fn glow(w: &World, d: &mut DrawList) {
    for (p, lit, id) in fireflies(w) {
        if lit {
            d.rect(Rect::new(p.x, p.y, 1.0, 1.0), Color::rgb(230, 255, 150))
                .tag("firefly", id);
        }
    }
    if !w.night() || w.weather() != crate::weather::Weather::Clear {
        return;
    }
    let x = (w.camera.x + VIEW.x * 0.72).floor();
    let top = w.river.top(x) + 6.0;
    let bottom = w.river.bottom(x) - 6.0;
    let mid = (top + bottom) * 0.5;
    let half = (bottom - top) * 0.5;
    let t = w.tick / 9;
    for k in 0..14u32 {
        let h = hash3(t as u32, k, 0x300);
        if unit(h) < 0.35 {
            continue;
        }
        // Thicker near the middle of the path.
        let along = (k as f32 / 13.0) * 2.0 - 1.0;
        let y = mid + along * half;
        let wide = 3.0 + (1.0 - along.abs()) * 7.0 * unit(hash(h, 1));
        let dx = (unit(hash(h, 2)) - 0.5) * 10.0;
        d.rect(
            Rect::new((x + dx - wide * 0.5).floor(), y.floor(), wide.floor(), 1.0),
            Color::rgba(230, 236, 255, 130),
        )
        .blend(Blend::Add)
        .tag("moon_glint", k);
    }
}
