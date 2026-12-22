//! Drawing the landmarks: what lies on the water under the boat, and what
//! stands over it (the bridge, birds in the air, the lighthouse's beam).

use engine::prelude::*;

use crate::World;
use crate::colors::*;
use crate::country_draw::house;
use crate::draw::fl;
use crate::landmarks::{self, Landmark, gate_x, roll, top_side};

/// The landmarks near the view, with their numbers and places.
fn near(w: &World) -> Vec<(u32, Landmark, f32)> {
    landmarks::between(w.camera.x - 1600.0, w.camera.x + crate::VIEW_W + 400.0)
}

/// What lies at water level: jetty, wreck, rafts, lock, herons, the lighthouse.
pub fn low(w: &World, d: &mut DrawList) {
    for (n, kind, lx) in near(w) {
        match kind {
            Landmark::Landing => landing(w, d, n, lx),
            Landmark::Barge => barge(w, d, n, lx),
            Landmark::Market => market(w, d, n, lx),
            Landmark::Lock => lock(w, d, n, lx),
            Landmark::Bridge => bridge_piers(w, d, lx),
            Landmark::Herons => herons(w, d, n, lx, false),
            Landmark::Lighthouse => lighthouse(w, d, n, lx),
            Landmark::Mill => mill(w, d, n, lx),
            Landmark::Ferry => ferry(w, d, n, lx),
            Landmark::Lanterns => lanterns(w, d, n, lx),
        }
    }
}

/// The ground the landmarks' buildings stand on, kept clear of trees.
pub fn clearings(w: &World) -> Vec<Rect> {
    let mut out = Vec::new();
    for (n, kind, lx) in near(w) {
        let (bank, dir) = bank_at(w, n, lx);
        match kind {
            Landmark::Landing => {
                out.push(Rect::new(lx - 36.0, bank + dir * 24.0 - 10.0, 28.0, 20.0));
            }
            Landmark::Mill => {
                out.push(Rect::new(lx + 14.0, bank + dir * 30.0 - 14.0, 34.0, 28.0));
            }
            Landmark::Lock => {
                let gate = gate_x(lx);
                let y = w.river.top(gate) - 44.0;
                out.push(Rect::new(gate - 10.0, y, 26.0, 20.0));
            }
            Landmark::Lighthouse => {
                let p = lighthouse_at(w, lx);
                out.push(Rect::new(p.x - 18.0, p.y - 40.0, 68.0, 54.0));
            }
            _ => {}
        }
    }
    out
}

/// What stands over the boat.
pub fn high(w: &World, d: &mut DrawList) {
    for (n, kind, lx) in near(w) {
        match kind {
            Landmark::Bridge => bridge(w, d, lx),
            Landmark::Herons => herons(w, d, n, lx, true),
            _ => {}
        }
    }
}

/// Lights after dark: the lighthouse lamp and the market's lanterns.
pub fn lights(w: &World, d: &mut DrawList) {
    for (n, kind, lx) in near(w) {
        match kind {
            Landmark::Lighthouse => {
                let p = lamp_at(w, lx);
                d.light(p, 150.0, Color::rgb(255, 230, 170))
                    .bands(5)
                    .dither()
                    .tag("lighthouse_light", n);
            }
            Landmark::Market => {
                for (k, (off, top)) in landmarks::market_rafts(n).into_iter().enumerate() {
                    let p = raft_at(w, lx + off, top, k as u32);
                    d.light(p, 36.0, Color::rgb(255, 196, 120))
                        .bands(4)
                        .dither()
                        .tag("market_light", n * 8 + k as u32);
                }
            }
            Landmark::Lanterns => {
                let (_, (r, g, b)) = landmarks::festival_colors(n);
                for (k, p) in lantern_spots(w, n, lx).into_iter().enumerate() {
                    d.light(p, 20.0, Color::rgb(r, g, b))
                        .bands(4)
                        .dither()
                        .tag("lantern_light", n * 64 + k as u32);
                }
            }
            Landmark::Mill => {
                let (bank, dir) = bank_at(w, n, lx);
                d.light(
                    vec2(lx + 30.0, bank + dir * 30.0),
                    30.0,
                    Color::rgb(255, 196, 120),
                )
                .bands(4)
                .dither()
                .tag("mill_light", n);
            }
            Landmark::Landing => {
                let (bank, dir) = bank_at(w, n, lx);
                d.light(
                    vec2(lx - 22.0, bank + dir * 24.0),
                    30.0,
                    Color::rgb(255, 196, 120),
                )
                .bands(4)
                .dither()
                .tag("hut_light", n);
            }
            _ => {}
        }
    }
}

/// Fireworks over the lantern festival after dark: a spark climbs from the
/// bank, bursts into a ring in the festival's colors, and falls fading.
pub fn fireworks(w: &World, d: &mut DrawList) {
    if !w.night() {
        return;
    }
    const LIFE: u64 = 100;
    const RISE: u64 = 24;
    for (n, kind, lx) in near(w) {
        if kind != Landmark::Lanterns {
            continue;
        }
        let (colors, _) = landmarks::festival_colors(n);
        // Four launchers along the festival bank, each on its own beat.
        for k in 0..4u32 {
            let beat = w.tick + u64::from(k) * 37 + u64::from(n) * 11;
            let round = (beat / LIFE) as u32;
            let age = beat % LIFE;
            let x =
                lx - 120.0 + roll(n, 700 + k) * 260.0 + (roll(n, 710 + round * 4 + k) - 0.5) * 60.0;
            if !(w.camera.x - 60.0..w.camera.x + crate::VIEW_W + 60.0).contains(&x) {
                continue;
            }
            // Now and then a launcher rests a beat.
            if roll(n, 720 + round * 4 + k) < 0.25 {
                continue;
            }
            let (bank, dir) = bank_at(w, n, x);
            let base = vec2(x, bank + dir * 8.0);
            let high = 50.0 + roll(n, 730 + round * 4 + k) * 40.0;
            // Seen from above, a rocket climbs out over the water, not off the map.
            let top = base + vec2(0.0, -dir * high);
            let color = colors[((round + k) % 4) as usize];
            let id = n * 64 + k;
            if age < RISE {
                let p = base + (top - base) * (age as f32 / RISE as f32);
                d.rect(
                    Rect::new(p.x.floor(), p.y.floor(), 1.0, 2.0),
                    Color::rgb(255, 240, 200),
                )
                .blend(Blend::Add)
                .tag("firework", id);
                continue;
            }
            let k2 = (age - RISE) as f32 / (LIFE - RISE) as f32;
            let r = 4.0 + 20.0 * (1.0 - (1.0 - k2) * (1.0 - k2));
            let fall = 10.0 * k2 * k2;
            let a = (230.0 * (1.0 - k2)) as u8;
            let spark = Color::rgba(color.r, color.g, color.b, a);
            for s in 0..12u32 {
                let (sn, cs) = trig::sin_cos(s as f32 / 12.0 * core::f32::consts::TAU);
                let p = top + vec2(cs * r, sn * r + fall);
                d.rect(Rect::new(p.x.floor(), p.y.floor(), 2.0, 2.0), spark)
                    .blend(Blend::Add)
                    .tag("firework", id);
            }
            if age == RISE || age == RISE + 1 {
                d.circle(top, 10.0, Color::rgba(255, 240, 210, 90))
                    .blend(Blend::Add)
                    .tag("firework", id);
            }
        }
    }
}

/// The lighthouse's sweeping beam, over the dark.
pub fn beam(w: &World, d: &mut DrawList) {
    if !w.night() {
        return;
    }
    for (n, kind, lx) in near(w) {
        if kind != Landmark::Lighthouse {
            continue;
        }
        let p = lamp_at(w, lx);
        let a = w.tick as f32 * 0.02;
        let (s, c) = trig::sin_cos(a);
        let dir = vec2(c, s);
        let side = vec2(-s, c);
        // Three wedges, one in the other, so the middle is the brightest.
        for (k, wide) in [34.0f32, 22.0, 10.0].into_iter().enumerate() {
            let far = p + dir * 230.0;
            d.polygon(
                &[
                    p - side * 2.0,
                    far - side * wide,
                    far + side * wide,
                    p + side * 2.0,
                ],
                Color::rgba(255, 236, 180, 26),
            )
            .blend(Blend::Add)
            .tag("beam", n * 8 + k as u32);
        }
    }
}

/// The bank a landmark stands on, and the way out of the water (-1 up, +1 down).
fn bank_at(w: &World, n: u32, x: f32) -> (f32, f32) {
    if top_side(n) {
        (w.river.top(x), -1.0)
    } else {
        (w.river.bottom(x), 1.0)
    }
}

fn landing(w: &World, d: &mut DrawList, n: u32, lx: f32) {
    let (bank, dir) = bank_at(w, n, lx);
    // The jetty: planks out from the bank on posts.
    let len = 58.0;
    let y0 = if dir < 0.0 {
        bank - 10.0
    } else {
        bank - len + 10.0
    };
    let jetty = fl(vec2(lx - 7.0, y0));
    d.rect(Rect::new(jetty.x + 2.0, jetty.y + 2.0, 14.0, len), INK)
        .blend(Blend::Darker)
        .tag("jetty", n);
    d.rect(Rect::new(jetty.x, jetty.y, 14.0, len), WOOD1)
        .tag("jetty", n);
    let mut y = jetty.y + 1.0;
    while y < jetty.y + len - 1.0 {
        d.rect(Rect::new(jetty.x + 1.0, y, 12.0, 2.0), WOOD3)
            .tag("jetty", n);
        y += 3.0;
    }
    let tip = if dir < 0.0 {
        jetty.y + len - 2.0
    } else {
        jetty.y + 2.0
    };
    for px in [jetty.x - 1.0, jetty.x + 13.0] {
        d.circle(vec2(px + 1.0, tip), 2.0, WOOD0).tag("post", n);
    }
    // The fisher's hut on the bank.
    let hut = Rect::new(lx - 36.0, bank + dir * 24.0 - 10.0, 28.0, 20.0);
    house(w, d, hut, roll(n, 1).to_bits());
    // The fisher, waiting at the end of the jetty until the boat comes.
    if w.landmarks.next <= n {
        let p = fl(vec2(lx, tip + dir * 5.0));
        let up = (w.tick / 15).is_multiple_of(2);
        crate::wildlife::person(d, p, 29 + n, Some(up), 0.0, "fisher", n);
        // A wide straw hat.
        d.rect(Rect::new(p.x - 4.0, p.y - 3.0, 9.0, 1.0), FIELD2)
            .tag("fisher", n);
        d.rect(Rect::new(p.x - 2.0, p.y - 5.0, 5.0, 2.0), FIELD3)
            .tag("fisher", n);
    }
}

fn barge(w: &World, d: &mut DrawList, n: u32, lx: f32) {
    let (_, dir) = bank_at(w, n, lx);
    let cy = w.river.center(lx) + dir * w.river.half_width(lx) * 0.6;
    let r = Rect::new(lx - 70.0, cy - 18.0, 140.0, 36.0);
    let r = Rect::new(r.x.floor(), r.y.floor(), r.w, r.h);
    // Under the water, darker; the hull's edge breaking the surface.
    d.rect(Rect::new(r.x - 2.0, r.y - 2.0, r.w + 4.0, r.h + 4.0), INK)
        .blend(Blend::Darker)
        .tag("barge", n);
    d.rect(r, WOOD0).tag("barge", n);
    d.rect(
        Rect::new(r.x + 3.0, r.y + 3.0, r.w - 6.0, r.h - 6.0),
        WATER1,
    )
    .tag("barge", n);
    let mut x = r.x + 10.0;
    while x < r.right() - 6.0 {
        d.rect(Rect::new(x, r.y + 3.0, 2.0, r.h - 6.0), WOOD1)
            .tag("rib", n);
        x += 14.0;
    }
    // The tilted wheelhouse at the stern, and a broken mast.
    d.rect(Rect::new(r.x + 8.0, r.y + 8.0, 24.0, 18.0), STONE1)
        .tag("wheelhouse", n);
    d.rect(Rect::new(r.x + 10.0, r.y + 10.0, 20.0, 6.0), STONE2)
        .tag("wheelhouse", n);
    d.line(
        vec2(r.x + 80.0, r.y + 18.0),
        vec2(r.x + 112.0, r.y - 6.0),
        WOOD0,
    )
    .tag("mast", n);
    d.line(
        vec2(r.x + 81.0, r.y + 18.0),
        vec2(r.x + 113.0, r.y - 6.0),
        WOOD1,
    )
    .tag("mast", n);
    // Foam where the water runs past it.
    let t = (w.tick / 10) as u32;
    for k in 0..8u32 {
        let fx = r.x + roll(n, k) * r.w;
        let fy = if k % 2 == 0 {
            r.y - 3.0
        } else {
            r.bottom() + 2.0
        };
        if (t + k).is_multiple_of(3) {
            d.rect(Rect::new(fx.floor(), fy, 4.0, 1.0), FOAM)
                .tag("barge_foam", n * 8 + k);
        }
    }
}

fn raft_at(w: &World, x: f32, top: bool, k: u32) -> Vec2 {
    let half = w.river.half_width(x);
    let y = w.river.center(x) + if top { -half * 0.62 } else { half * 0.62 };
    let bob = trig::sin(w.tick as f32 * 0.03 + k as f32) * 1.5;
    fl(vec2(x, y + bob))
}

fn market(w: &World, d: &mut DrawList, n: u32, lx: f32) {
    let awnings = [
        (ROOF2, ROOF3),
        (CLOTH2, CLOTH1),
        (LEAF3, LEAF2),
        (FIRE1, FIRE2),
    ];
    for (k, (off, top)) in landmarks::market_rafts(n).into_iter().enumerate() {
        let c = raft_at(w, lx + off, top, k as u32);
        let r = Rect::new(c.x - 18.0, c.y - 12.0, 36.0, 24.0);
        d.rect(Rect::new(r.x + 3.0, r.y + 3.0, r.w, r.h), INK)
            .blend(Blend::Darker)
            .tag("raft", n * 8 + k as u32);
        d.rect(r, WOOD1).tag("raft", n * 8 + k as u32);
        let mut x = r.x + 1.0;
        while x < r.right() - 1.0 {
            d.rect(Rect::new(x, r.y + 1.0, 3.0, r.h - 2.0), WOOD3)
                .tag("raft", n * 8 + k as u32);
            x += 4.0;
        }
        // The goods on the boards.
        d.circle(vec2(r.x + 6.0, r.bottom() - 6.0), 3.0, SAND2)
            .tag("goods", n * 8 + k as u32);
        d.circle(vec2(r.x + 13.0, r.bottom() - 5.0), 3.0, WOOD0)
            .tag("goods", n * 8 + k as u32);
        d.rect(
            Rect::new(r.right() - 11.0, r.bottom() - 9.0, 7.0, 6.0),
            WOOD4,
        )
        .tag("goods", n * 8 + k as u32);
        // A striped awning over the back half.
        let (a, b) = awnings[(k + n as usize) % awnings.len()];
        let aw = Rect::new(r.x + 2.0, r.y - 4.0, r.w - 4.0, 13.0);
        d.rect(aw, a).tag("awning", n * 8 + k as u32);
        let mut x = aw.x;
        while x < aw.right() {
            d.rect(Rect::new(x, aw.y, 3.0, aw.h), b)
                .tag("awning", n * 8 + k as u32);
            x += 6.0;
        }
        d.rect(Rect::new(aw.x, aw.bottom(), aw.w, 1.0), INK)
            .blend(Blend::Darker)
            .tag("awning", n * 8 + k as u32);
    }
}

fn lock(w: &World, d: &mut DrawList, n: u32, lx: f32) {
    let gate = gate_x(lx);
    let start = lx - 120.0;
    let passed = w.landmarks.lock_passed.is_some_and(|p| p >= n);
    let filling = !passed && w.landmarks.lock_wait > 0;
    // The water in the chamber rises while the boat waits.
    if filling {
        let t = w.landmarks.lock_wait as f32 / landmarks::LOCK_STEPS as f32;
        let mut x = start;
        while x < gate {
            let r = Rect::new(x, w.river.top(x), 8.0, w.river.half_width(x) * 2.0);
            d.rect(r, Color::rgba(120, 170, 200, (60.0 * t) as u8))
                .tag("chamber", n);
            x += 8.0;
        }
    }
    // Stone walls along both banks.
    for top in [true, false] {
        let mut x = start.floor();
        while x < gate + 16.0 {
            let y = if top {
                w.river.top(x) - 10.0
            } else {
                w.river.bottom(x) - 4.0
            };
            let r = Rect::new(x, y.floor(), 2.0, 14.0);
            d.rect(r, STONE2).tag("lock_wall", n);
            // Two courses of blocks, their joints staggered.
            d.rect(Rect::new(r.x, r.y + 7.0, r.w, 1.0), STONE1)
                .tag("lock_wall", n);
            let along = (x - start.floor()) as i32;
            if along % 16 == 0 {
                d.rect(Rect::new(r.x, r.y, 1.0, 7.0), STONE1)
                    .tag("lock_wall", n);
            }
            if along % 16 == 8 {
                d.rect(Rect::new(r.x, r.y + 7.0, 1.0, 7.0), STONE1)
                    .tag("lock_wall", n);
            }
            // A light coping where the land meets it, a wet foot in the water.
            let (cope, foot) = if top {
                (r.y, r.bottom() - 2.0)
            } else {
                (r.bottom() - 1.0, r.y)
            };
            d.rect(Rect::new(r.x, cope, r.w, 1.0), STONE3)
                .tag("lock_wall", n);
            d.rect(Rect::new(r.x, foot, r.w, 2.0), STONE1)
                .tag("lock_wall", n);
            x += 2.0;
        }
    }
    // The gates: two leaves that meet in the middle, or lie open along the walls.
    let top = w.river.top(gate);
    let bottom = w.river.bottom(gate);
    let mid = (top + bottom) * 0.5;
    if passed {
        for (y, h) in [(top - 2.0, 10.0), (bottom - 8.0, 10.0)] {
            d.rect(Rect::new(gate - 40.0, y, 40.0, h * 0.6), WOOD1)
                .tag("gate", n);
            d.rect(Rect::new(gate - 40.0, y, 40.0, 1.0), WOOD0)
                .tag("gate", n);
        }
    } else {
        let swing = if filling { 0.0 } else { 2.0 };
        for (y0, y1) in [(top - 4.0, mid - swing), (mid + swing, bottom + 4.0)] {
            let r = Rect::new(gate - 4.0, y0, 8.0, y1 - y0);
            d.rect(Rect::new(r.x + 2.0, r.y + 2.0, r.w, r.h), INK)
                .blend(Blend::Darker)
                .tag("gate", n);
            d.rect(r, WOOD1).tag("gate", n);
            d.rect(Rect::new(r.x + 3.0, r.y, 2.0, r.h), WOOD3)
                .tag("gate", n);
            d.rect(Rect::new(r.x, r.y, r.w, 1.0), WOOD0).tag("gate", n);
        }
        // Water spilling through the gap while it fills.
        if filling && (w.tick / 6).is_multiple_of(2) {
            d.rect(Rect::new(gate - 6.0, mid - 1.0, 3.0, 2.0), FOAM)
                .tag("spill", n);
        }
    }
    // The keeper's hut on the near wall.
    let hut = Rect::new(gate - 10.0, w.river.top(gate) - 44.0, 26.0, 20.0);
    house(w, d, hut, 11);
}

fn bridge_piers(w: &World, d: &mut DrawList, lx: f32) {
    let c = w.river.center(lx);
    let half = w.river.half_width(lx);
    let beat = f32::from((w.tick / 16 % 2) as u8);
    for y in [c - half * 0.5, c + half * 0.5] {
        // The pier's foot stands out of both sides of the bridge, a point
        // upstream, with the water piling up against it.
        let p = fl(vec2(lx, y));
        for i in 0..9 {
            let i = i as f32;
            let tall = 3.0 + i * 1.5;
            d.rect(
                Rect::new(
                    p.x - 34.0 + i,
                    (p.y - tall * 0.5).floor() - 1.0,
                    1.0,
                    tall + 2.0,
                ),
                if i < 1.0 + beat { FOAM } else { STONE2 },
            )
            .tag("pier", 0);
        }
        d.rect(Rect::new(p.x - 25.0, p.y - 8.0, 54.0, 16.0), STONE2)
            .tag("pier", 0);
        d.rect(Rect::new(p.x - 25.0, p.y + 5.0, 54.0, 3.0), STONE1)
            .tag("pier", 0);
        for side in [-1.0f32, 1.0] {
            for i in 0..6 {
                let i = i as f32;
                let at = vec2(p.x - 34.0 + i * 2.0 - beat, p.y + side * (3.0 + i * 1.6));
                d.rect(Rect::new(at.x, at.y.floor(), 2.0, 1.0), FOAM)
                    .tag("pier_foam", 0);
            }
            let slip = ((w.tick / 5) % 8) as f32;
            for i in 0..3 {
                let x = p.x + 30.0 + i as f32 * 8.0 + slip;
                d.rect(Rect::new(x, p.y + side * 7.0, 5.0, 1.0), WATER4)
                    .tag("pier_foam", 0);
            }
        }
    }
}

fn bridge(w: &World, d: &mut DrawList, lx: f32) {
    let top = w.river.top(lx) - 40.0;
    let bottom = w.river.bottom(lx) + 40.0;
    let r = Rect::new(
        (lx - 22.0).floor(),
        top.floor(),
        44.0,
        (bottom - top).floor(),
    );
    // Its shadow on the water and on anything passing under.
    d.rect(Rect::new(r.x + 6.0, r.y + 6.0, r.w, r.h), INK)
        .blend(Blend::Darker)
        .tag("bridge_shadow", 0);
    // The road: worn earth down the middle between bands of cobbles.
    d.noise(r, &[STONE1, STONE2, STONE2, STONE2, STONE3], 3, 17)
        .octaves(2)
        .tag("bridge", 0);
    d.noise(
        Rect::new(r.x + 11.0, r.y, 22.0, r.h),
        &[SAND0, SAND1, SAND1, SAND1, SAND2],
        7,
        18,
    )
    .octaves(3)
    .tag("bridge", 0);
    // The cobbles creep into the earth here and there, and two ruts run on.
    let mut y = r.y;
    let mut k = 0u32;
    while y < r.bottom() - 3.0 {
        for (x, inward) in [(r.x + 11.0, 0.0), (r.x + 33.0, -1.0)] {
            let long = (roll(k, 5 + (inward as i32).unsigned_abs()) * 5.0).floor();
            d.rect(Rect::new(x + inward * long, y, long, 3.0), STONE2)
                .tag("cobbles", 0);
        }
        if k % 7 != 3 {
            for x in [16.0, 26.0] {
                d.rect(Rect::new(r.x + x, y, 1.0, 3.0), SAND0)
                    .tag("cobbles", 0);
            }
        }
        y += 3.0;
        k += 1;
    }
    // Parapets of coping stones, their inner faces in shade.
    for (x, shade) in [(r.x, r.x + 4.0), (r.right() - 5.0, r.right() - 6.0)] {
        d.rect(Rect::new(x, r.y, 5.0, r.h), STONE3)
            .tag("parapet", 0);
        d.rect(Rect::new(shade, r.y, 1.0, r.h), STONE1)
            .tag("parapet", 0);
        d.rect(Rect::new(x, r.y, 1.0, r.h), SNOW1).tag("parapet", 0);
        let mut y = r.y + 6.0;
        while y < r.bottom() {
            d.rect(Rect::new(x, y, 5.0, 1.0), STONE2).tag("parapet", 0);
            y += 9.0;
        }
    }
    // Someone crossing now and then.
    let t = (w.tick % 900) as f32 / 900.0;
    let p = fl(vec2(lx + 4.0, top + t * (bottom - top)));
    let pose = crate::figure_draw::Pose {
        step: 1 + (w.tick / 10 % 2) as u32,
        ..crate::figure_draw::Pose::STAND
    };
    crate::figure_draw::shadow(d, p, "walker", 0);
    let look = 13 + (w.tick / 900) as u32 * 29;
    crate::figure_draw::figure(d, p, look, pose, "walker", 0);
}

fn herons(w: &World, d: &mut DrawList, n: u32, lx: f32, flying: bool) {
    let (before, after) = landmarks::span(Landmark::Herons);
    let x0 = lx - before;
    let x1 = lx + after;
    let more = landmarks::lap(n).min(3);
    if flying {
        for k in 0..3 + more * 2 {
            let len = x1 - x0;
            let t = ((w.tick as f32 * (0.4 + 0.1 * k as f32)) + roll(n, k) * len) % len;
            let x = x0 + t;
            let y = w.river.center(x) - 60.0 + roll(n, k + 10) * 120.0 + trig::sin(x * 0.01) * 20.0;
            let p = fl(vec2(x, y));
            let flap = if (w.tick / 12 + u64::from(k)).is_multiple_of(2) {
                4.0
            } else {
                1.0
            };
            d.circle(p + vec2(4.0, 10.0), 2.0, INK)
                .blend(Blend::Darker)
                .tag("heron_shadow", n * 16 + k);
            d.line(p + vec2(-6.0, -flap), p, SNOW1)
                .tag("heron_fly", n * 16 + k);
            d.line(p + vec2(-6.0, flap), p, SNOW1)
                .tag("heron_fly", n * 16 + k);
            d.rect(Rect::new(p.x - 2.0, p.y - 1.0, 6.0, 2.0), SNOW2)
                .tag("heron_fly", n * 16 + k);
            d.line(p + vec2(4.0, 0.0), p + vec2(8.0, 0.0), FIRE2)
                .tag("heron_fly", n * 16 + k);
        }
        return;
    }
    // Reeds along both banks, and herons standing in the shallows.
    let mut x = x0.max(w.camera.x - 40.0);
    let end = x1.min(w.camera.x + crate::VIEW_W + 40.0);
    let mut k = (x / 14.0) as u32;
    while x < end {
        for (top, off) in [(true, 0u32), (false, 7u32)] {
            let bank = if top {
                w.river.top(x)
            } else {
                w.river.bottom(x)
            };
            let into = if top { 4.0 } else { -4.0 };
            let sway = if (w.tick / 30 + u64::from(k)).is_multiple_of(2) {
                1.0
            } else {
                0.0
            };
            let base = fl(vec2(x + roll(k, off) * 8.0, bank + into));
            d.line(base, base + vec2(sway, -5.0), MARSH2)
                .tag("reed", k * 2 + off);
            d.line(base + vec2(2.0, 0.0), base + vec2(2.0 + sway, -7.0), MARSH3)
                .tag("reed", k * 2 + off);
            if roll(k, off + 3) < 0.12 + 0.04 * more as f32 {
                let p = fl(vec2(x, bank + into * 3.0));
                heron_standing(w, d, p, k * 2 + off);
            }
        }
        x += 14.0;
        k += 1;
    }
}

fn heron_standing(w: &World, d: &mut DrawList, p: Vec2, id: u32) {
    let dip = (w.tick / 40 + u64::from(id)).is_multiple_of(5);
    d.circle(p + vec2(2.0, 2.0), 3.0, INK)
        .blend(Blend::Darker)
        .tag("heron_shadow", id);
    d.rect(Rect::new(p.x - 4.0, p.y - 2.0, 7.0, 4.0), SNOW1)
        .tag("heron", id);
    d.rect(Rect::new(p.x - 4.0, p.y - 2.0, 3.0, 4.0), SNOW0)
        .tag("heron", id);
    let head = if dip {
        p + vec2(7.0, 3.0)
    } else {
        p + vec2(6.0, -3.0)
    };
    d.line(p + vec2(3.0, 0.0), head, SNOW2).tag("heron", id);
    d.line(head, head + vec2(3.0, 0.0), FIRE2).tag("heron", id);
}

/// Where the lighthouse stands: on the near bank, whichever side its number
/// gives, so the whole of the tower shows on the screen.
fn lighthouse_at(w: &World, lx: f32) -> Vec2 {
    fl(vec2(lx, w.river.bottom(lx) + 44.0))
}

/// How tall the lighthouse stands, foot to gallery, as drawn.
const LIGHT_TALL: f32 = 45.0;

/// Where its lamp is, at the top of the tower.
fn lamp_at(w: &World, lx: f32) -> Vec2 {
    lighthouse_at(w, lx) - vec2(0.0, LIGHT_TALL - 2.0)
}

fn lighthouse(w: &World, d: &mut DrawList, n: u32, lx: f32) {
    let p = lighthouse_at(w, lx);
    // Rocks round its foot.
    for k in 0..7u32 {
        let (s, c) = trig::sin_cos(k as f32 * 0.9 + 0.3);
        let name = if roll(n, k) < 0.5 { "rock_s" } else { "rock_m" };
        d.sprite(name, p + vec2(c * 17.0, s * 10.0 + 2.0))
            .frame(k % 3)
            .tag("light_rocks", n * 8 + k);
    }
    // The tower's long shadow over the ground.
    for i in 0..22 {
        let i = i as f32;
        d.rect(Rect::new(p.x - 2.0 + i, p.y - 4.0 + i * 0.4, 9.0, 7.0), INK)
            .blend(Blend::Darker)
            .tag("lighthouse", n);
    }
    // The tower, a band at a time from the foot up, lit from the left.
    let tall = LIGHT_TALL;
    let mut up = 0.0;
    while up < tall {
        let half = (9.0 - 3.5 * up / tall).round();
        let red = ((up / 9.0) as i32) % 2 == 1;
        let (lit, mid, shade) = if red {
            (ROOF3, ROOF2, ROOF1)
        } else {
            (WHITE, SNOW2, SNOW0)
        };
        let y = p.y + 6.0 - up;
        for (x, w, c) in [
            (-half, half * 2.0, mid),
            (-half, 3.0, lit),
            (half - 5.0, 5.0, shade),
        ] {
            d.rect(Rect::new(p.x + x, y, w, 1.0), c)
                .tag("lighthouse", n);
        }
        up += 1.0;
    }
    d.rect(Rect::new(p.x - 2.0, p.y + 1.0, 4.0, 6.0), WOOD0)
        .tag("lighthouse", n);
    d.rect(Rect::new(p.x - 1.0, p.y - 14.0, 2.0, 3.0), INK)
        .tag("lighthouse", n);
    // The gallery, the lamp behind its glass, and the cap.
    let g = p.y + 6.0 - tall;
    d.rect(Rect::new(p.x - 8.0, g - 1.0, 16.0, 2.0), STONE0)
        .tag("lighthouse", n);
    d.rect(Rect::new(p.x - 8.0, g - 4.0, 16.0, 1.0), STONE1)
        .tag("lighthouse", n);
    let lamp = if w.night() || (w.tick / 30).is_multiple_of(2) {
        FIRE2
    } else {
        FIRE1
    };
    d.rect(Rect::new(p.x - 4.0, g - 8.0, 8.0, 7.0), lamp)
        .tag("lighthouse", n);
    for x in [-4.0, -1.0, 3.0] {
        d.rect(Rect::new(p.x + x, g - 8.0, 1.0, 7.0), STONE0)
            .tag("lighthouse", n);
    }
    for (i, half) in [5.0f32, 5.0, 4.0, 2.0].into_iter().enumerate() {
        d.rect(
            Rect::new(p.x - half, g - 9.0 - i as f32, half * 2.0, 1.0),
            if i == 0 { ROOF0 } else { ROOF1 },
        )
        .tag("lighthouse", n);
    }
    d.rect(Rect::new(p.x - 3.0, g - 11.0, 2.0, 1.0), ROOF3)
        .tag("lighthouse", n);
    d.rect(Rect::new(p.x - 0.5, g - 15.0, 1.0, 3.0), STONE0)
        .tag("lighthouse", n);
    // The keeper's cottage beside it.
    house(w, d, Rect::new(p.x + 26.0, p.y - 12.0, 24.0, 19.0), 7);
}

/// The old mill: a stone house on the bank and its wheel turning in the water.
fn mill(w: &World, d: &mut DrawList, n: u32, lx: f32) {
    let (bank, dir) = bank_at(w, n, lx);
    // The mill house, back from the water.
    let r = Rect::new(lx + 14.0, bank + dir * 30.0 - 14.0, 34.0, 28.0);
    house(w, d, r, 33);
    // Sacks of flour by the door.
    for k in 0..3 {
        let p = vec2(r.x + 4.0 + k as f32 * 4.0, r.bottom() + 3.0);
        d.circle(p, 2.5, CLOTH2).tag("sack", n * 4 + k);
    }
    // The wheel, half in the water at the bank's edge, turning with the current.
    let c = fl(vec2(lx, bank - dir * 4.0));
    d.circle(c + vec2(2.0, 2.0), 13.0, INK)
        .blend(Blend::Darker)
        .tag("wheel", n);
    d.circle(c, 13.0, WOOD1).tag("wheel", n);
    d.circle(c, 10.0, WOOD0).tag("wheel", n);
    let turn = w.tick as f32 * 0.03;
    for k in 0..8 {
        let a = turn + k as f32 * core::f32::consts::TAU / 8.0;
        let (s, co) = trig::sin_cos(a);
        let rim = c + vec2(co, s) * 12.0;
        d.line(c, rim, WOOD3).tag("spoke", n * 8 + k);
        d.rect(Rect::new(rim.x - 1.5, rim.y - 1.5, 3.0, 3.0), WOOD2)
            .tag("paddle", n * 8 + k);
    }
    d.circle(c, 2.0, STONE3).tag("hub", n);
    // Churned water below the wheel.
    if (w.tick / 8).is_multiple_of(2) {
        d.rect(Rect::new(c.x + 14.0, c.y - 2.0, 4.0, 2.0), FOAM)
            .tag("wheel_foam", n);
    } else {
        d.rect(Rect::new(c.x + 16.0, c.y + 1.0, 3.0, 2.0), FOAM)
            .tag("wheel_foam", n);
    }
}

/// The rope ferry: a rope across the river and a raft that pulls itself along
/// it, crossing while the boat waits.
fn ferry(w: &World, d: &mut DrawList, n: u32, lx: f32) {
    let top = w.river.top(lx) - 14.0;
    let bottom = w.river.bottom(lx) + 14.0;
    d.line(vec2(lx, top), vec2(lx, bottom), INK)
        .tag("ferry_rope", n);
    for y in [top, bottom] {
        d.circle(vec2(lx + 1.0, y + 1.0), 3.0, INK)
            .blend(Blend::Darker)
            .tag("ferry_post", n);
        d.circle(vec2(lx, y), 3.0, WOOD1).tag("ferry_post", n);
    }
    // Where the raft is: at the top bank until the boat comes, across while it
    // waits, then at the bottom bank.
    let from = w.river.top(lx) + 12.0;
    let to = w.river.bottom(lx) - 12.0;
    let t = if w.landmarks.passed(n) {
        1.0
    } else if w.landmarks.lock_wait > 0 && w.landmarks.next > n {
        let t = w.landmarks.lock_wait as f32 / landmarks::FERRY_STEPS as f32;
        t * t * (3.0 - 2.0 * t)
    } else {
        0.0
    };
    let c = fl(vec2(lx, from + (to - from) * t));
    let r = Rect::new(c.x - 11.0, c.y - 8.0, 22.0, 16.0);
    d.rect(Rect::new(r.x + 2.0, r.y + 2.0, r.w, r.h), INK)
        .blend(Blend::Darker)
        .tag("ferry", n);
    d.rect(r, WOOD2).tag("ferry", n);
    let mut x = r.x + 1.0;
    while x < r.right() - 1.0 {
        d.rect(Rect::new(x, r.y, 1.0, r.h), WOOD1).tag("ferry", n);
        x += 4.0;
    }
    // A cart and its pony, and the ferryman at the rope.
    d.rect(Rect::new(r.x + 3.0, r.y + 4.0, 8.0, 8.0), ROOF2)
        .tag("cart", n);
    d.rect(Rect::new(r.x + 3.0, r.y + 4.0, 8.0, 2.0), ROOF3)
        .tag("cart", n);
    d.rect(Rect::new(r.x + 13.0, r.y + 6.0, 5.0, 3.0), SAND1)
        .tag("pony", n);
    let pull = if t > 0.0 && t < 1.0 && (w.tick / 20).is_multiple_of(2) {
        1.0
    } else {
        0.0
    };
    let p = vec2(c.x - 1.0 + pull, r.y + 2.0);
    crate::wildlife::person(d, p, 46 + n, None, 0.0, "ferryman", n);
}

/// Where the festival's lanterns float now: drifting downstream across the
/// stretch, each coming back round to its start.
fn lantern_spots(w: &World, n: u32, lx: f32) -> Vec<Vec2> {
    let (before, after) = landmarks::span(Landmark::Lanterns);
    let len = before + after;
    let view = w.camera.x - 40.0..w.camera.x + crate::VIEW_W + 40.0;
    let mut out = Vec::new();
    for k in 0..40u32 {
        let off = (roll(n, 200 + k) * len + w.tick as f32 * 0.12) % len;
        let x = lx - before + off;
        if !view.contains(&x) {
            continue;
        }
        let across = roll(n, 300 + k) * 1.6 - 0.8;
        let bob = trig::sin(w.tick as f32 * 0.05 + k as f32) * 1.0;
        let y = w.river.center(x) + across * w.river.half_width(x) + bob;
        out.push(fl(vec2(x, y)));
    }
    out
}

/// The lantern festival: paper lanterns on the water and strung along the
/// bank, and a crowd watching.
fn lanterns(w: &World, d: &mut DrawList, n: u32, lx: f32) {
    let (colors, _) = landmarks::festival_colors(n);
    for (k, p) in lantern_spots(w, n, lx).into_iter().enumerate() {
        let k = k as u32;
        d.rect(Rect::new(p.x - 2.0, p.y + 1.0, 5.0, 2.0), INK)
            .blend(Blend::Darker)
            .tag("lantern", n * 64 + k);
        d.rect(Rect::new(p.x - 2.0, p.y - 1.0, 4.0, 3.0), WOOD1)
            .tag("lantern", n * 64 + k);
        d.rect(
            Rect::new(p.x - 1.0, p.y - 3.0, 2.0, 3.0),
            colors[(k % 4) as usize],
        )
        .tag("lantern", n * 64 + k);
    }
    // Strings of lanterns along the bank, and people watching from it.
    let (_, dir) = bank_at(w, n, lx);
    let mut x = lx - 160.0;
    let mut k = 0u32;
    while x < lx + 200.0 {
        if (w.camera.x - 20.0..w.camera.x + crate::VIEW_W + 20.0).contains(&x) {
            let (bank, _) = bank_at(w, n, x);
            let y = bank + dir * 16.0;
            if k.is_multiple_of(6) {
                d.rect(Rect::new(x, y - 2.0, 2.0, 10.0), WOOD1)
                    .tag("lantern_post", n * 64 + k);
            } else {
                let sag = trig::sin((k % 6) as f32 / 6.0 * core::f32::consts::PI) * 3.0;
                d.circle(vec2(x, y + sag), 1.5, colors[(k % 4) as usize])
                    .tag("lantern_string", n * 64 + k);
            }
            if k % 5 == 2 {
                let p = fl(vec2(x + 3.0, y + dir * 10.0));
                let look = (roll(n, 900 + k) * 997.0) as u32;
                crate::wildlife::person(d, p, look, None, 0.0, "watcher", n * 64 + k);
            }
        }
        x += 8.0;
        k += 1;
    }
}
