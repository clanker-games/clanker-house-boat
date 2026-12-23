//! Life along the river, drawn from the seed and the clock and kept nowhere:
//! ducks paddling by the banks, fish that jump, deer drinking in the hills,
//! sheep in the fields, otters diving by the banks, kingfishers on their
//! branches, birds crossing high up, fireflies by the banks on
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
    mist(w, d);
    lily_pads(w, d);
    fish_shoals(w, d);
    swimmers(w, d);
    skaters(w, d);
    leaves(w, d);
    dragonflies(w, d);
    ducks(w, d);
    otters(w, d);
    kingfishers(w, d);
    jumping_fish(w, d);
    deer(w, d);
    sheep(w, d);
    folk(w, d);
    regatta(w, d);
    night_anglers(w, d);
    bonfire_folk(w, d);
}

/// Stars caught on the water on clear nights: points of light fixed to the
/// sky, so they keep their place on the screen as the river goes by beneath,
/// and twinkle.
fn star_glints(w: &World, d: &mut DrawList) {
    use crate::weather::Weather;
    let hour = w.clock().1;
    if w.weather() != Weather::Clear || !(21.0..24.0).contains(&hour) && !(0.0..4.0).contains(&hour)
    {
        return;
    }
    const CELL: f32 = 24.0;
    let cam = w.camera;
    let hull = w.boat.hull_rect();
    let hull = Rect::new(hull.x - 4.0, hull.y - 40.0, hull.w + 8.0, hull.h + 48.0);
    let cols = (VIEW.x / CELL) as u32;
    let rows = (VIEW.y / CELL) as u32;
    for row in 0..rows {
        for col in 0..cols {
            let h = hash3(0x57A2, col, row);
            if unit(h) >= 0.35 {
                continue;
            }
            let p = vec2(
                cam.x.floor() + col as f32 * CELL + unit(hash(h, 1)) * CELL,
                cam.y.floor() + row as f32 * CELL + unit(hash(h, 2)) * CELL,
            );
            let top = w.river.top(p.x);
            let bottom = w.river.bottom(p.x);
            if p.y < top + 4.0 || p.y > bottom - 4.0 || hull.contains(p) {
                continue;
            }
            let phase = (w.tick / 10 + u64::from(h % 97)) % 12;
            let alpha = match phase {
                0 => 220,
                1 | 11 => 150,
                _ => 70,
            };
            d.rect(
                Rect::new(p.x.floor(), p.y.floor(), 1.0, 1.0),
                Color::rgba(220, 230, 255, alpha),
            )
            .tag("star_glint", h);
        }
    }
}

/// Shoals of little fish under the surface on clear days outside winter,
/// shadows holding against the current near the banks and darting now and then.
fn fish_shoals(w: &World, d: &mut DrawList) {
    use crate::weather::{Season, Weather};
    if w.night()
        || w.season() == Season::Winter
        || !matches!(w.weather(), Weather::Clear | Weather::Cloudy)
    {
        return;
    }
    let t = w.tick as f32;
    for (x, h) in stretches(w, 260.0, 0xF15B) {
        if unit(h) >= 0.5 {
            continue;
        }
        let top = hash(h, 1).is_multiple_of(2);
        let cx = x + 30.0 + unit(hash(h, 2)) * 200.0;
        let bank = if top {
            w.river.top(cx)
        } else {
            w.river.bottom(cx)
        };
        let out = 16.0 + unit(hash(h, 3)) * 24.0;
        // The shoal sways about its place, and every few seconds darts.
        let dart = ((w.tick + u64::from(h % 300)) % 300) as f32 / 300.0;
        let lunge = if dart > 0.9 {
            (dart - 0.9) * 120.0
        } else {
            0.0
        };
        let c = vec2(
            cx + trig::sin(t * 0.011 + unit(h) * 6.0) * 10.0 - lunge,
            bank + if top { out } else { -out } + trig::sin(t * 0.017 + unit(h)) * 3.0,
        );
        if !seen(w, c) {
            continue;
        }
        let count = 4 + hash(h, 4) % 4;
        for k in 0..count {
            let hk = hash(h, 10 + k);
            let off = vec2(
                (unit(hk) - 0.5) * 34.0 + trig::sin(t * 0.05 + k as f32) * 1.5,
                (unit(hash(hk, 1)) - 0.5) * 16.0,
            );
            let p = fl(c + off);
            let shade = Color::rgba(10, 30, 50, 110);
            d.rect(Rect::new(p.x, p.y, 3.0, 1.0), shade)
                .tag("shoal", hk);
            let flick = if (w.tick / 8 + u64::from(k)).is_multiple_of(2) {
                -1.0
            } else {
                1.0
            };
            d.rect(Rect::new(p.x + 3.0, p.y + flick * 0.5, 1.0, 1.0), shade)
                .tag("shoal", hk);
        }
    }
}

/// Lily pads in the marsh shallows, still on the water while the boat goes
/// by. Some flower in summer, and a frog sits on a few until the hull comes
/// close, when it is gone with a ring on the water. None in winter.
fn lily_pads(w: &World, d: &mut DrawList) {
    use crate::weather::Season;
    let season = w.season();
    if season == Season::Winter {
        return;
    }
    let pad = Color::rgb(66, 150, 70);
    let pad_dark = Color::rgb(40, 108, 54);
    let hull = w.boat.hull_rect();
    for (x, h) in stretches(w, 90.0, 0x1171) {
        if w.river.region(x + 45.0) != Region::Marsh || unit(h) >= 0.7 {
            continue;
        }
        let side = if hash(h, 1).is_multiple_of(2) {
            1.0
        } else {
            -1.0
        };
        let count = 2 + hash(h, 2) % 4;
        for k in 0..count {
            let hk = hash(h, 10 + k);
            let px = x + unit(hk) * 90.0;
            let edge = w.river.center(px) + side * w.river.half_width(px);
            let p = fl(vec2(px, edge - side * (6.0 + unit(hash(hk, 1)) * 22.0)));
            if !seen(w, p) {
                continue;
            }
            let r = 2.5 + unit(hash(hk, 2)) * 2.0;
            d.circle(p, r, pad).tag("lily", hk);
            // The notch in the pad.
            d.rect(Rect::new(p.x, p.y - 0.5, r, 1.0), pad_dark)
                .tag("lily", hk);
            if season == Season::Summer && hash(hk, 3).is_multiple_of(3) {
                let petal = if hash(hk, 4).is_multiple_of(2) {
                    Color::rgb(244, 236, 240)
                } else {
                    Color::rgb(236, 160, 190)
                };
                d.rect(Rect::new(p.x - 1.0, p.y - 2.0, 3.0, 2.0), petal)
                    .tag("lily", hk);
                d.rect(
                    Rect::new(p.x, p.y - 2.0, 1.0, 1.0),
                    Color::rgb(240, 210, 80),
                )
                .tag("lily", hk);
            } else if hash(hk, 5).is_multiple_of(5) {
                // A frog sits on it until the bow comes within 40 px, then it
                // is gone with a ring that spreads as the boat comes on. It
                // comes back once the boat is well past.
                let bow = hull.x + hull.w;
                let ahead = p.x - bow;
                if ahead > 40.0 || p.x < hull.x - 160.0 {
                    d.rect(
                        Rect::new(p.x - 1.0, p.y - 1.0, 3.0, 2.0),
                        Color::rgb(120, 170, 60),
                    )
                    .tag("frog", hk);
                    d.rect(Rect::new(p.x - 1.0, p.y - 1.0, 1.0, 1.0), INK)
                        .tag("frog", hk);
                } else if ahead > 0.0 {
                    let k = 1.0 - ahead / 40.0;
                    let rr = r + 2.0 + k * 5.0;
                    d.rect_outline(
                        Rect::new(
                            (p.x - rr).floor(),
                            (p.y - rr * 0.5).floor(),
                            (rr * 2.0).floor(),
                            rr.floor(),
                        ),
                        Color::rgba(200, 225, 240, (100.0 * (1.0 - k)) as u8),
                    )
                    .tag("frog_ring", hk);
                }
            }
        }
    }
}

/// A frozen pond a little way in from the bank on winter days, with two or
/// three skaters going round on it.
fn skaters(w: &World, d: &mut DrawList) {
    use crate::weather::Season;
    let hour = w.clock().1;
    if w.season() != Season::Winter || !(10.0..16.0).contains(&hour) {
        return;
    }
    let t = w.tick as f32;
    for (x, h) in stretches(w, 700.0, 0x5CA7) {
        let region = w.river.region(x + 350.0);
        if !matches!(region, Region::Farmland | Region::Pines | Region::Town) || unit(h) >= 0.45 {
            continue;
        }
        let side = if hash(h, 1).is_multiple_of(2) {
            1.0
        } else {
            -1.0
        };
        let cx = x + 120.0 + unit(hash(h, 2)) * 420.0;
        let bank = w.river.center(cx) + side * w.river.half_width(cx);
        let c = fl(vec2(cx, bank + side * 44.0));
        let (rx, ry): (f32, f32) = (26.0, 11.0);
        if !seen(w, c) {
            continue;
        }
        // The pond: a rim of snow, the ice, and a few scratched lines.
        for (grow, color) in [
            (2.0, Color::rgb(236, 240, 246)),
            (0.0, Color::rgb(176, 208, 226)),
        ] {
            let (ax, ay) = (rx + grow, ry + grow);
            let mut yy = -ay;
            while yy <= ay {
                let k = 1.0 - (yy / ay) * (yy / ay);
                let half = ax * k.max(0.0).sqrt();
                d.rect(
                    Rect::new(
                        (c.x - half).floor(),
                        (c.y + yy).floor(),
                        (half * 2.0).floor(),
                        1.0,
                    ),
                    color,
                )
                .tag("pond", h);
                yy += 1.0;
            }
        }
        for k in 0..3u32 {
            let hk = hash(h, 20 + k);
            let sx = c.x - 14.0 + unit(hk) * 26.0;
            let sy = c.y - 5.0 + unit(hash(hk, 1)) * 10.0;
            d.rect(
                Rect::new(sx.floor(), sy.floor(), 5.0, 1.0),
                Color::rgb(214, 232, 242),
            )
            .tag("pond", h);
        }
        // The skaters, round and round, each at their own pace.
        let count = 2 + hash(h, 3) % 2;
        for k in 0..count {
            let hk = hash(h, 10 + k);
            let speed = 0.008 + unit(hk) * 0.006;
            let a = t * speed + k as f32 * 2.1;
            let p = fl(c + vec2(trig::cos(a) * (rx - 7.0), trig::sin(a) * (ry - 4.0) - 3.0));
            person(d, p, hk, None, 0.0, "skater", hk);
            const SCARVES: [(u8, u8, u8); 3] = [(200, 60, 60), (60, 120, 190), (230, 180, 60)];
            let (r, g, b) = SCARVES[(hash(hk, 4) % 3) as usize];
            d.rect(
                Rect::new(p.x - 3.0, p.y + 1.0, 6.0, 1.0),
                Color::rgb(r, g, b),
            )
            .tag("skater", hk);
        }
    }
}

/// Children splashing in the shallows by the bank on warm summer
/// afternoons, in farmland and town: heads bobbing and rings spreading.
fn swimmers(w: &World, d: &mut DrawList) {
    use crate::weather::{Season, Weather};
    let hour = w.clock().1;
    if w.season() != Season::Summer
        || w.weather() != Weather::Clear
        || !(13.0..18.0).contains(&hour)
    {
        return;
    }
    let t = w.tick as f32;
    for (x, h) in stretches(w, 600.0, 0x5317) {
        let region = w.river.region(x + 300.0);
        if !matches!(region, Region::Farmland | Region::Town) || unit(h) >= 0.4 {
            continue;
        }
        let side = if hash(h, 1).is_multiple_of(2) {
            1.0
        } else {
            -1.0
        };
        let gx = x + 100.0 + unit(hash(h, 2)) * 400.0;
        let count = 2 + hash(h, 3) % 3;
        for k in 0..count {
            let hk = hash(h, 10 + k);
            let px = gx + k as f32 * 9.0 + 2.0 * trig::sin(t * 0.01 + k as f32);
            let bank = w.river.center(px) + side * w.river.half_width(px);
            let bob = trig::sin(t * 0.09 + unit(hk) * 6.0);
            let p = fl(vec2(
                px,
                bank - side * (7.0 + unit(hash(hk, 1)) * 8.0) + bob,
            ));
            if !seen(w, p) {
                continue;
            }
            let id = hk;
            // Ripples round each head, then the head, with wet hair.
            let ring = ((w.tick + u64::from(hk % 60)) % 60) as f32 / 60.0;
            let r = 3.0 + ring * 4.0;
            let wash = Color::rgba(200, 225, 240, (110.0 * (1.0 - ring)) as u8);
            for (dy, half) in [(-0.5, 0.7), (0.5, 1.0)] {
                let span = r * 2.0 * half;
                d.rect(
                    Rect::new(
                        (p.x - span * 0.5).floor(),
                        (p.y + r * dy + 1.0).floor(),
                        span.floor(),
                        1.0,
                    ),
                    wash,
                )
                .tag("swimmer", id);
            }
            let skin = crate::boat_draw::SKIN[(hk % 4) as usize];
            let hair = crate::boat_draw::HAIR[((hk / 4) % 5) as usize];
            d.circle(p, 2.5, skin).tag("swimmer", id);
            d.rect(Rect::new(p.x - 2.0, p.y - 3.0, 4.0, 2.0), hair)
                .tag("swimmer", id);
            // Arms splashing now and then.
            if (w.tick / 15 + u64::from(hk)).is_multiple_of(4) {
                d.rect(Rect::new(p.x - 5.0, p.y - 1.0, 2.0, 1.0), WHITE)
                    .tag("swimmer", id);
                d.rect(Rect::new(p.x + 4.0, p.y, 2.0, 1.0), WHITE)
                    .tag("swimmer", id);
            }
        }
    }
}

/// How thick the morning mist lies on the water, 0 to 1: still dawns of
/// spring and autumn, thickest an hour after first light, gone by half past 8.
pub fn mist_strength(w: &World) -> f32 {
    use crate::weather::{Season, Weather};
    if !matches!(w.season(), Season::Autumn | Season::Spring)
        || !matches!(w.weather(), Weather::Clear | Weather::Cloudy)
    {
        return 0.0;
    }
    let (_, hour) = w.clock();
    match hour {
        h if (4.5..6.0).contains(&h) => (h - 4.5) / 1.5,
        h if (6.0..7.0).contains(&h) => 1.0,
        h if (7.0..8.5).contains(&h) => (8.5 - h) / 1.5,
        _ => 0.0,
    }
}

/// Morning mist: long pale wisps lying low on the water, drifting slower
/// than the current.
fn mist(w: &World, d: &mut DrawList) {
    let strength = mist_strength(w);
    if strength <= 0.0 {
        return;
    }
    const GAP: f32 = 36.0;
    const DRIFT: f32 = 0.08;
    let t = w.tick as f32;
    let shift = t * DRIFT;
    let cam = w.camera;
    let first = ((cam.x - 80.0 - shift) / GAP).floor() as i32;
    let last = ((cam.x + crate::VIEW_W + 20.0 - shift) / GAP).ceil() as i32;
    for n in first..=last {
        let h = hash3(w.river.seed ^ 0x3157, n as u32, 11);
        let x = n as f32 * GAP + unit(hash(h, 1)) * GAP + shift;
        let across = unit(hash(h, 2)) * 1.6 - 0.8;
        let sway = 3.0 * trig::sin(t * 0.004 + unit(hash(h, 3)) * core::f32::consts::TAU);
        let y = w.river.center(x) + across * w.river.half_width(x) + sway;
        if !w.river.in_water(vec2(x, y)) {
            continue;
        }
        let long = 40.0 + unit(hash(h, 4)) * 50.0;
        if y < cam.y - 20.0 || y > cam.y + crate::VIEW_H + 20.0 {
            continue;
        }
        // Three layers, each a little shorter and thicker, so it looks soft.
        for k in 0..3u32 {
            let kf = k as f32;
            let len = long * (1.0 - 0.2 * kf);
            let tall = 3.0 + 2.0 * kf;
            let a = (strength * (26.0 + 8.0 * kf)) as u8;
            d.rect(
                Rect::new(
                    (x + long * 0.1 * kf).floor(),
                    (y - tall * 0.5).floor(),
                    len.floor(),
                    tall,
                ),
                Color::rgba(232, 236, 240, a),
            )
            .tag("mist", n as u32);
        }
    }
}

/// Fallen leaves floating down the river in autumn, and blossom petals in
/// spring: each drifts with the water from its own place, so the boat slowly
/// overtakes them.
fn leaves(w: &World, d: &mut DrawList) {
    use crate::weather::Season;
    const GAP: f32 = 12.0;
    const DRIFT: f32 = 0.25;
    let colors: &[Color] = match w.season() {
        Season::Autumn => &[
            Color::rgb(214, 112, 40),
            Color::rgb(190, 70, 40),
            Color::rgb(222, 178, 60),
            Color::rgb(160, 90, 45),
        ],
        Season::Spring => &[Color::rgb(244, 190, 210), Color::rgb(250, 230, 236)],
        _ => return,
    };
    // Petals are fewer than leaves.
    let autumn = w.season() == Season::Autumn;
    let share = if autumn { 0.8 } else { 0.4 };
    let t = w.tick as f32;
    let shift = t * DRIFT;
    let cam = w.camera;
    let first = ((cam.x - 20.0 - shift) / GAP).floor() as i32;
    let last = ((cam.x + crate::VIEW_W + 20.0 - shift) / GAP).ceil() as i32;
    for n in first..=last {
        let h = hash3(w.river.seed ^ 0x1EAF, n as u32, 7);
        if unit(h) >= share {
            continue;
        }
        let x = n as f32 * GAP + unit(hash(h, 1)) * GAP + shift;
        let across = unit(hash(h, 2)) * 1.7 - 0.85;
        let bob = trig::sin(t * 0.03 + unit(hash(h, 3)) * core::f32::consts::TAU);
        let y = w.river.center(x) + across * w.river.half_width(x) + bob;
        if !w.river.in_water(vec2(x, y)) {
            continue;
        }
        let p = fl(vec2(x, y));
        if p.y < cam.y - 10.0 || p.y > cam.y + crate::VIEW_H + 10.0 {
            continue;
        }
        let c = colors[(hash(h, 4) % colors.len() as u32) as usize];
        if autumn {
            // A leaf lying one way or the other, with a darker vein.
            let flat = hash(h, 5).is_multiple_of(2);
            let (lw, lh) = if flat { (3.0, 2.0) } else { (2.0, 3.0) };
            d.rect(Rect::new(p.x, p.y, lw, lh), c).tag("leaf", n as u32);
            d.rect(Rect::new(p.x, p.y, 1.0, 1.0), Color::rgb(110, 60, 30))
                .tag("leaf", n as u32);
        } else {
            d.rect(Rect::new(p.x, p.y, 2.0, 2.0), c)
                .tag("leaf", n as u32);
        }
    }
}

/// Dragonflies darting over the shallows near the banks on summer days, in
/// twos and threes, now hovering, now gone off a few pixels at a dash.
fn dragonflies(w: &World, d: &mut DrawList) {
    if w.season() != crate::weather::Season::Summer
        || w.night()
        || !matches!(
            w.weather(),
            crate::weather::Weather::Clear | crate::weather::Weather::Cloudy
        )
    {
        return;
    }
    const BODY: [Color; 3] = [
        Color::rgb(70, 170, 220),
        Color::rgb(90, 200, 150),
        Color::rgb(220, 90, 70),
    ];
    for (x, h) in stretches(w, 300.0, 0xD7A6) {
        if unit(h) >= 0.5 {
            continue;
        }
        let top = hash(h, 1).is_multiple_of(2);
        let count = 2 + hash(h, 2) % 2;
        for k in 0..count {
            let hk = hash(h, 10 + k);
            // Each hovers about its own spot, and every so often dashes to
            // another, held for a while.
            let hop = (w.tick + u64::from(hk % 97)) / 70;
            let spot = hash(hk, hop as u32);
            let bx = x + 40.0 + unit(hk) * 220.0 + unit(spot) * 30.0 - 15.0;
            let bank = if top {
                w.river.top(bx)
            } else {
                w.river.bottom(bx)
            };
            let out = 6.0 + unit(hash(spot, 1)) * 14.0;
            let jitter = trig::sin(w.tick as f32 * 0.9 + k as f32) * 0.6;
            let p = vec2(bx, bank + if top { out } else { -out } + jitter);
            if !seen(w, p) {
                continue;
            }
            let p = fl(p);
            let c = BODY[(hk % 3) as usize];
            // Body, and a flicker of wings across it.
            d.rect(Rect::new(p.x, p.y, 4.0, 1.0), c)
                .tag("dragonfly", hk);
            if (w.tick / 3 + u64::from(k)).is_multiple_of(2) {
                d.rect(
                    Rect::new(p.x + 1.0, p.y - 1.0, 1.0, 3.0),
                    Color::rgba(230, 240, 255, 170),
                )
                .tag("dragonfly", hk);
            }
        }
    }
}

/// What flies, over everything.
pub fn high(w: &World, d: &mut DrawList) {
    cloud_shadows(w, d);
    rainbow(w, d);
    kites(w, d);
    bats(w, d);
    birds(w, d);
    balloon(w, d);
}

/// Bats at dusk on summer and autumn evenings, flitting over the water by the
/// banks in quick, jinking loops.
fn bats(w: &World, d: &mut DrawList) {
    use crate::weather::{Season, Weather};
    let hour = w.clock().1;
    if !matches!(w.season(), Season::Summer | Season::Autumn)
        || !matches!(w.weather(), Weather::Clear | Weather::Cloudy)
        || !(19.5..22.0).contains(&hour)
    {
        return;
    }
    let t = w.tick as f32;
    for (x, h) in stretches(w, 400.0, 0xBA75) {
        if unit(h) >= 0.85 {
            continue;
        }
        let count = 2 + hash(h, 1) % 3;
        for k in 0..count {
            let hk = hash(h, 10 + k);
            let top = hash(hk, 1).is_multiple_of(2);
            let ax = x + 40.0 + unit(hk) * 320.0;
            let bank = if top {
                w.river.top(ax)
            } else {
                w.river.bottom(ax)
            };
            let ph = unit(hash(hk, 2)) * 6.0;
            let sx = trig::sin(t * 0.031 + ph) * 26.0 + trig::sin(t * 0.093 + ph * 2.0) * 9.0;
            let sy = trig::cos(t * 0.047 + ph) * 9.0 + trig::sin(t * 0.13 + ph) * 4.0;
            let out = 22.0 + unit(hash(hk, 3)) * 70.0 + sy;
            let p = vec2(ax + sx, bank + if top { out } else { -out });
            if !seen(w, p) {
                continue;
            }
            let p = fl(p);
            let ink = Color::rgb(34, 28, 40);
            d.rect(Rect::new(p.x, p.y, 2.0, 2.0), ink).tag("bat", hk);
            let up = (w.tick / 4 + u64::from(hk)).is_multiple_of(2);
            let wy = if up { -1.0 } else { 1.0 };
            d.rect(Rect::new(p.x - 3.0, p.y + wy, 3.0, 1.0), ink)
                .tag("bat", hk);
            d.rect(Rect::new(p.x + 2.0, p.y + wy, 3.0, 1.0), ink)
                .tag("bat", hk);
        }
    }
}

/// The shadows of a few fair-weather clouds sliding over land, water and boat
/// alike on clear days, a little faster than the river.
fn cloud_shadows(w: &World, d: &mut DrawList) {
    use crate::weather::Weather;
    let hour = w.clock().1;
    if !(8.0..18.0).contains(&hour) || w.weather() != Weather::Clear {
        return;
    }
    const GAP: f32 = 380.0;
    let drift = w.tick as f32 * 0.35;
    let cam = w.camera;
    let first = index_of(cam.x - drift - 200.0, GAP);
    let last = index_of(cam.x + VIEW.x - drift + 200.0, GAP);
    for n in first..=last {
        let h = hash(w.river.seed ^ 0xC10D, n as u32);
        if unit(h) >= 0.7 {
            continue;
        }
        let cx = n as f32 * GAP + drift + unit(hash(h, 1)) * 200.0;
        let c = vec2(cx, w.river.center(cx) + (unit(hash(h, 2)) - 0.5) * 260.0);
        let rx = 50.0 + unit(hash(h, 3)) * 50.0;
        let ry = 20.0 + unit(hash(h, 4)) * 16.0;
        let shade = Color::rgba(150, 162, 190, 130);
        // A heap of round lobes, wide and flat; each row is their whole span.
        let lobes: Vec<(Vec2, f32)> = (0..6u32)
            .map(|k| {
                let across = (k as f32 / 5.0 - 0.5) * 2.0;
                let r = (1.0 - 0.45 * across.abs()) * (0.75 + 0.35 * unit(hash(h, 10 + k)));
                let up = (unit(hash(h, 20 + k)) - 0.5) * ry * 0.9;
                (vec2(across * rx, up), r * ry)
            })
            .collect();
        let mut y = -ry * 1.6;
        while y <= ry * 1.6 {
            let spans = lobes.iter().filter_map(|(at, r)| {
                let q = 1.0 - ((y - at.y) / r) * ((y - at.y) / r);
                (q > 0.0).then(|| (at.x - q.sqrt() * r * 1.9, at.x + q.sqrt() * r * 1.9))
            });
            let (a, b) = spans.fold((f32::MAX, f32::MIN), |s, e| (s.0.min(e.0), s.1.max(e.1)));
            if b > a {
                d.rect(
                    Rect::new(
                        (c.x + a).floor(),
                        c.y.floor() + y.floor(),
                        (b - a).floor(),
                        1.0,
                    ),
                    shade,
                )
                .blend(Blend::Multiply)
                .tag("cloud_shadow", h);
            }
            y += 1.0;
        }
    }
}

/// A rainbow over the river on a fine morning after rain, centered below the
/// view so its arch spans the sky.
fn rainbow(w: &World, d: &mut DrawList) {
    let strength = w.rainbow();
    if strength <= 0.0 {
        return;
    }
    const BANDS: [(u8, u8, u8); 6] = [
        (230, 70, 70),
        (240, 150, 60),
        (240, 220, 90),
        (110, 200, 100),
        (90, 140, 230),
        (150, 100, 210),
    ];
    let center = w.camera + vec2(VIEW.x * 0.55, VIEW.y + 150.0);
    for (k, &(r, g, b)) in BANDS.iter().enumerate() {
        let radius = 330.0 - k as f32 * 3.0;
        let points: Vec<Vec2> = (0..=48)
            .map(|i| {
                let a = core::f32::consts::PI * (1.12 + 0.76 * i as f32 / 48.0);
                center + vec2(trig::cos(a), trig::sin(a)) * radius
            })
            .collect();
        let alpha = (95.0 * strength) as u8;
        d.stroke(&points, 3.0, Color::rgba(r, g, b, alpha))
            .tag("rainbow", k as u32);
    }
}

/// The steps a balloon takes to drift across the view, and how often one may.
const BALLOON_TRAVEL: u64 = 3000;
const BALLOON_EVERY: u64 = 4800;

/// Now and then on a fine day out of winter, a hot air balloon drifts slowly
/// across high over the river, its shadow sliding over the land below.
fn balloon(w: &World, d: &mut DrawList) {
    use crate::weather::{Season, Weather};
    let (_, hour) = w.clock();
    if !(8.0..18.0).contains(&hour)
        || w.season() == Season::Winter
        || !matches!(w.weather(), Weather::Clear | Weather::Cloudy)
    {
        return;
    }
    let n = (w.tick / BALLOON_EVERY) as u32;
    let phase = w.tick % BALLOON_EVERY;
    let h = hash(w.river.seed ^ 0xBA11, n);
    if unit(h) > 0.4 || phase >= BALLOON_TRAVEL {
        return;
    }
    let k = phase as f32 / BALLOON_TRAVEL as f32;
    // Across the view in screen space, against the way the boat goes, so it
    // drifts by slowly; a little across the river as it goes.
    let y0 = 40.0 + unit(hash(h, 1)) * (VIEW.y - 140.0);
    let at = vec2(VIEW.x + 40.0 - k * (VIEW.x + 80.0), y0 + k * 30.0);
    let p = fl(w.camera + at);
    let palettes = [
        [ROOF2, CLOTH2],
        [WATER4, SNOW2],
        [FIRE1, ROOF1],
        [LEAF4, CLOTH2],
    ];
    let [a, b] = palettes[(hash(h, 2) % 4) as usize];
    // The shadow, far below and off to the side.
    d.circle(p + vec2(30.0, 66.0), 12.0, INK)
        .blend(Blend::Darker)
        .tag("balloon_shadow", n);
    // The basket and its ropes, peeking out under the envelope.
    d.line(p + vec2(-4.0, 10.0), p + vec2(-2.0, 15.0), WOOD0)
        .tag("balloon", n);
    d.line(p + vec2(4.0, 10.0), p + vec2(2.0, 15.0), WOOD0)
        .tag("balloon", n);
    d.rect(Rect::new(p.x - 3.0, p.y + 14.0, 7.0, 5.0), WOOD1)
        .tag("balloon", n);
    d.rect(Rect::new(p.x - 2.0, p.y + 15.0, 5.0, 3.0), WOOD3)
        .tag("balloon", n);
    // The envelope from above: gores in two colors round a crown.
    d.circle(p, 15.0, INK).tag("balloon", n);
    d.circle(p, 14.0, a).tag("balloon", n);
    for (dx, half) in [(-10.0, 8.0), (-4.0, 13.0), (2.0, 13.0), (8.0, 8.0)] {
        d.rect(Rect::new(p.x + dx, p.y - half, 3.0, half * 2.0), b)
            .tag("balloon", n);
    }
    d.circle(p, 4.0, a).tag("balloon", n);
    d.circle(p, 2.0, b).tag("balloon", n);
    d.circle(p + vec2(-5.0, -6.0), 3.0, WHITE)
        .blend(Blend::Lighter)
        .tag("balloon", n);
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
    let spring = w.season() == crate::weather::Season::Spring;
    // Sheep keep clear of a bonfire and the folk round it.
    let fires = bonfires(w);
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
            if !seen(w, p) || fires.iter().any(|(f, _)| (*f - p).length() < 24.0) {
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
            // In spring some ewes have a lamb at heel, skipping now and then.
            if spring && !hash(hk, 7).is_multiple_of(3) {
                let hop = if (w.tick / 20 + u64::from(hk)).is_multiple_of(5) {
                    1.0
                } else {
                    0.0
                };
                let q = p + vec2(-face * 5.0, 2.0 - hop);
                d.circle(q + vec2(0.5, 1.5 + hop), 2.0, INK)
                    .blend(Blend::Darker)
                    .tag("lamb", hk);
                d.circle(q, 2.0, SNOW2).tag("lamb", hk);
                d.rect(Rect::new(q.x + face * 1.5 - 0.5, q.y - 0.5, 1.0, 1.0), INK)
                    .tag("lamb", hk);
            }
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
    // In autumn they are geese going south: more of them, grey and brown.
    let autumn = w.season() == crate::weather::Season::Autumn;
    let count = 3 + hash(h, 3) % 5 + if autumn { 4 } else { 0 };
    let (wing, body) = if autumn {
        (STONE3, SAND1)
    } else {
        (WHITE, SNOW2)
    };
    let flap = (w.tick / 12).is_multiple_of(2);
    for b in 0..count {
        let row = b.div_ceil(2);
        let side = if b % 2 == 0 { 1.0 } else { -1.0 };
        let p = fl(w.camera + lead - vec2(row as f32 * 7.0, side * row as f32 * 5.0));
        let (back, spread) = if flap { (2.0, 4.0) } else { (4.0, 2.5) };
        let id = hash(h, 10 + b);
        d.line(p, p + vec2(-back, -spread), wing).tag("bird", id);
        d.line(p, p + vec2(-back, spread), wing).tag("bird", id);
        d.rect(Rect::new(p.x - 1.0, p.y, 2.0, 1.0), body)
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

/// Anglers out at night in a little moored boat near the bank, a lantern on
/// the bow, in the farmland, the town, the marsh and the delta: where each is,
/// which bank it is by (1 the lower), and its id.
fn anglers(w: &World) -> Vec<(Vec2, f32, u32)> {
    let mut out = Vec::new();
    if !w.night() || w.weather() == crate::weather::Weather::Storm {
        return out;
    }
    // Not moored at a landmark: each keeps its own place, clear of them.
    let next = w.landmarks.next;
    let marks: Vec<f32> = (next.saturating_sub(1)..=next + 1)
        .map(|k| crate::landmarks::at(k).1)
        .collect();
    for (x, h) in stretches(w, 700.0, 0xA791) {
        let chance = match w.river.region(x) {
            Region::Farmland | Region::Town => 0.35,
            Region::Marsh | Region::Delta => 0.25,
            _ => 0.0,
        };
        if unit(h) >= chance {
            continue;
        }
        let side = if hash(h, 1).is_multiple_of(2) {
            1.0
        } else {
            -1.0
        };
        let px = x + 100.0 + unit(hash(h, 2)) * 500.0;
        if marks.iter().any(|m| (m - px).abs() < 500.0) {
            continue;
        }
        let py = w.river.center(px) + side * (w.river.half_width(px) - 16.0);
        let p = fl(vec2(px, py));
        if seen(w, p) {
            out.push((p, side, h));
        }
    }
    out
}

/// A night angler's boat: the hull, the angler with a rod out over the water,
/// the line and its float bobbing, and the lantern on the bow.
fn night_anglers(w: &World, d: &mut DrawList) {
    for (p, side, id) in anglers(w) {
        // Moored against the current, bow upstream.
        d.rect(Rect::new(p.x - 9.0, p.y - 3.0, 18.0, 7.0), INK)
            .blend(Blend::Darker)
            .tag("night_angler", id);
        d.rect(Rect::new(p.x - 8.0, p.y - 3.0, 16.0, 6.0), WOOD1)
            .tag("night_angler", id);
        d.rect(Rect::new(p.x - 10.0, p.y - 2.0, 2.0, 4.0), WOOD1)
            .tag("night_angler", id);
        d.rect(Rect::new(p.x - 7.0, p.y - 2.0, 14.0, 4.0), WOOD2)
            .tag("night_angler", id);
        d.rect(Rect::new(p.x - 1.0, p.y - 2.0, 1.0, 4.0), WOOD1)
            .tag("night_angler", id);
        person(
            d,
            p + vec2(3.0, 0.0),
            hash(id, 5),
            None,
            -side,
            "night_angler",
            id,
        );
        // The rod's line out toward the middle of the river, and its float.
        let tip = p + vec2(4.0, -side * 10.0);
        d.line(p + vec2(4.0, 0.0), tip, WOOD0)
            .tag("night_angler", id);
        let bob = trig::sin(w.tick as f32 * 0.06 + (id % 50) as f32) * 0.6;
        let float = fl(tip + vec2(10.0, -side * 6.0 + bob));
        d.line(tip, float, Color::rgba(220, 220, 210, 120))
            .tag("night_angler_line", id);
        d.rect(Rect::new(float.x, float.y, 1.0, 1.0), ROOF2)
            .tag("night_angler_line", id);
    }
}

/// Bonfires on the banks on autumn evenings, of leaves and old wood, with
/// folk sat round them: where each fire is, and its id.
fn bonfires(w: &World) -> Vec<(Vec2, u32)> {
    use crate::weather::{Season, Weather};
    let mut out = Vec::new();
    let hour = w.clock().1;
    if w.season() != Season::Autumn
        || matches!(w.weather(), Weather::Rain | Weather::Storm)
        || !(17.5..23.5).contains(&hour)
    {
        return out;
    }
    for (x, h) in stretches(w, 800.0, 0xB0F1) {
        let region = w.river.region(x + 400.0);
        if !matches!(region, Region::Farmland | Region::Pines) || unit(h) >= 0.45 {
            continue;
        }
        let side = if hash(h, 1).is_multiple_of(2) {
            1.0
        } else {
            -1.0
        };
        let px = x + 120.0 + unit(hash(h, 2)) * 560.0;
        let bank = w.river.center(px) + side * w.river.half_width(px);
        let p = fl(vec2(px, bank + side * 26.0));
        if seen(w, p) {
            out.push((p, h));
        }
    }
    out
}

/// The fires' stones and wood, the folk round them, and their smoke.
fn bonfire_folk(w: &World, d: &mut DrawList) {
    let t = w.tick as f32;
    for (p, h) in bonfires(w) {
        // A scorched patch, then a ring of stones round the hearth, each with
        // a shadow under it and its top caught by the light.
        d.ellipse(p + vec2(0.0, 1.0), 9.0, 6.0, INK)
            .blend(Blend::Darker)
            .tag("bonfire", h);
        d.ellipse(p, 5.0, 3.0, STONE0).tag("bonfire", h);
        for k in 0..8u32 {
            let a = k as f32 * (core::f32::consts::TAU / 8.0) + 0.2;
            let s = fl(p + vec2(trig::cos(a) * 6.5, trig::sin(a) * 4.5));
            d.rect(Rect::new(s.x - 1.0, s.y, 3.0, 1.0), STONE0)
                .tag("bonfire", h);
            d.rect(Rect::new(s.x - 1.0, s.y - 1.0, 3.0, 1.0), STONE2)
                .tag("bonfire", h);
            d.rect(Rect::new(s.x, s.y - 1.0, 1.0, 1.0), STONE3)
                .tag("bonfire", h);
        }
        // Logs leant in to a point, their ends sticking out of the fire.
        for (a, b) in [
            (vec2(-5.0, 1.0), vec2(-1.0, 0.0)),
            (vec2(4.0, 2.0), vec2(1.0, 0.0)),
            (vec2(-2.0, -3.0), vec2(0.0, -1.0)),
            (vec2(2.0, -3.0), vec2(1.0, -1.0)),
        ] {
            d.line(p + a, p + b, WOOD1).tag("bonfire", h);
            d.rect(Rect::new(p.x + a.x, p.y + a.y, 1.0, 1.0), WOOD3)
                .tag("bonfire", h);
        }
        // Two or three folk sat round, facing in.
        let count = 2 + hash(h, 3) % 2;
        for k in 0..count {
            let a = 0.6 + k as f32 * 2.2;
            let at = fl(p + vec2(trig::cos(a) * 13.0, trig::sin(a) * 8.0 - 2.0));
            person(
                d,
                at,
                hash(h, 10 + k),
                None,
                0.0,
                "bonfire_folk",
                hash(h, 10 + k),
            );
        }
        // Smoke going up and drifting downstream.
        for k in 0..4u32 {
            let s = ((w.tick + u64::from(k) * 30) % 120) as f32 / 120.0;
            let sp = p + vec2(
                s * 16.0 + trig::sin(t * 0.03 + k as f32) * 2.0,
                -10.0 - s * 22.0,
            );
            d.circle(
                fl(sp),
                1.5 + s * 3.0,
                Color::rgba(170, 170, 176, (110.0 * (1.0 - s)) as u8),
            )
            .tag("bonfire_smoke", h.wrapping_mul(4).wrapping_add(k));
        }
    }
}

/// The flames, bright over the dark.
fn bonfire_flames(w: &World, d: &mut DrawList) {
    const EMBER: Color = Color::rgb(150, 44, 22);
    const LICK: Color = Color::rgb(255, 250, 220);
    for (p, h) in bonfires(w) {
        let beat = (w.tick / 5) as u32;
        // The embers glowing in the hearth, a coal or two flaring.
        d.ellipse(p + vec2(0.0, 0.5), 3.5, 2.0, EMBER)
            .tag("bonfire_flame", h.wrapping_mul(4));
        for k in 0..3u32 {
            let e = hash3(h, k + 9, beat / 2);
            let at = fl(p + vec2((e % 7) as f32 - 3.0, (hash(e, 1) % 3) as f32 - 1.0));
            d.rect(Rect::new(at.x, at.y, 1.0, 1.0), FIRE1)
                .tag("bonfire", h);
        }
        // The flame: five columns, tallest in the middle, red at the edges,
        // orange inside and a yellow heart, leaning as the air takes it.
        let lean = (hash3(h, 7, beat / 3) % 3) as f32 - 1.0;
        for k in 0..5u32 {
            let dx = k as f32 - 2.0;
            let f = hash3(h, k, beat);
            let tall = 11.0 - dx.abs() * 3.0 - (f % 3) as f32;
            if tall < 1.0 {
                continue;
            }
            let x = p.x + dx;
            let base = p.y + 1.0;
            let top = base - tall;
            let tagged = h.wrapping_mul(4).wrapping_add(k % 4);
            // The upper half leans; the foot stays in the fire.
            let half = (tall / 2.0).floor();
            d.rect(Rect::new(x, top + half, 1.0, tall - half), FIRE0)
                .tag("bonfire_flame", tagged);
            if half > 0.0 {
                d.rect(Rect::new(x + lean, top, 1.0, half), FIRE0)
                    .tag("bonfire_flame", tagged);
            }
            if dx.abs() < 2.0 && half > 1.0 {
                d.rect(Rect::new(x, top + half, 1.0, tall - half - 1.0), FIRE1)
                    .tag("bonfire_flame", tagged);
                d.rect(Rect::new(x + lean, top + 1.0, 1.0, half - 1.0), FIRE1)
                    .tag("bonfire_flame", tagged);
            }
            if k == 2 && half > 2.0 {
                d.rect(Rect::new(x, top + half, 1.0, tall - half - 1.0), FIRE2)
                    .tag("bonfire_flame", tagged);
                d.rect(Rect::new(x + lean, top + 2.0, 1.0, half - 2.0), LICK)
                    .tag("bonfire_flame", tagged);
            }
        }
        // Sparks going up on the heat and drifting downstream, winking out.
        for k in 0..3u32 {
            let life = 70u64;
            let age = (w.tick + u64::from(hash(h, 40 + k)) % life) % life;
            let s = age as f32 / life as f32;
            if s > 0.75 {
                continue;
            }
            let round = ((w.tick + u64::from(hash(h, 40 + k)) % life) / life) as u32;
            let wob = (hash3(h, k, round) % 5) as f32 - 2.0;
            let sp = fl(p + vec2(wob + s * (6.0 + wob * 2.0), -6.0 - s * 26.0));
            let c = if s < 0.35 { FIRE2 } else { FIRE1 };
            d.rect(Rect::new(sp.x, sp.y, 1.0, 1.0), c)
                .tag("bonfire_spark", h.wrapping_mul(4).wrapping_add(k));
        }
    }
}

/// The fireflies' light, inside the dark.
pub fn lights(w: &World, d: &mut DrawList) {
    for (p, id) in bonfires(w) {
        // The light leaps with the flames.
        let flick = (hash3(id, 5, (w.tick / 5) as u32) % 3) as f32;
        d.light(p, 42.0 + flick * 3.0, Color::rgb(255, 150, 70))
            .bands(4)
            .dither()
            .tag("bonfire_light", id);
        d.light(p, 16.0 + flick, Color::rgb(255, 200, 120))
            .bands(2)
            .tag("bonfire_light", id);
    }
    for (p, _, id) in anglers(w) {
        d.light(p + vec2(-8.0, 0.0), 20.0, Color::rgb(255, 190, 100))
            .bands(4)
            .dither()
            .tag("night_angler_light", id);
    }
    for (p, lit, id) in fireflies(w) {
        if lit {
            d.light(p, 7.0, Color::rgb(150, 200, 90))
                .bands(3)
                .dither()
                .tag("firefly_light", id);
        }
    }
}

/// What glows over the dark: lit fireflies, and the moon's path on the water
/// on a clear night, which stays where the eye is as the boat moves.
pub fn glow(w: &World, d: &mut DrawList) {
    star_glints(w, d);
    bonfire_flames(w, d);
    for (p, _, id) in anglers(w) {
        d.rect(
            Rect::new(p.x - 9.0, p.y - 1.0, 2.0, 2.0),
            Color::rgb(255, 230, 150),
        )
        .tag("night_angler_lantern", id);
    }
    for (p, lit, id) in fireflies(w) {
        if lit {
            d.rect(Rect::new(p.x, p.y, 1.0, 1.0), Color::rgb(230, 255, 150))
                .tag("firefly", id);
        }
    }
    if !w.night() || w.weather() != crate::weather::Weather::Clear {
        return;
    }
    shooting_star(w, d);
    aurora(w, d);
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

/// One person on the bank, seen from above like the crew: `wave` raises an arm,
/// `rod` holds a line out over the water toward `water` (1 below, -1 above).
/// Someone on the bank flying a kite out over the water, in open farmland and
/// town on fine days outside winter: the kite rides the wind with its tail
/// swinging.
fn kites(w: &World, d: &mut DrawList) {
    use crate::weather::{Season, Weather};
    let hour = w.clock().1;
    if !(9.0..18.0).contains(&hour)
        || !matches!(w.weather(), Weather::Clear | Weather::Cloudy)
        || w.season() == Season::Winter
    {
        return;
    }
    const COLORS: [Color; 4] = [
        Color::rgb(214, 60, 52),
        Color::rgb(240, 196, 60),
        Color::rgb(70, 130, 200),
        Color::rgb(90, 170, 90),
    ];
    let t = w.tick as f32;
    for (x, h) in stretches(w, 500.0, 0x417E) {
        let region = w.river.region(x + 250.0);
        if !matches!(region, Region::Farmland | Region::Town) || unit(h) >= 0.35 {
            continue;
        }
        let side = if hash(h, 1).is_multiple_of(2) {
            1.0
        } else {
            -1.0
        };
        let gx = x + 80.0 + unit(hash(h, 2)) * 340.0;
        let gy = w.river.center(gx) + side * (w.river.half_width(gx) + 14.0);
        let p = fl(vec2(gx, gy));
        let id = hash(h, 3);
        // The wind tugs: the kite drifts and dips a little all the time.
        let phase = unit(hash(h, 4)) * core::f32::consts::TAU;
        let kite = fl(p + vec2(
            -26.0 + 6.0 * trig::sin(t * 0.013 + phase),
            -side * (40.0 + 5.0 * trig::sin(t * 0.021 + phase)),
        ));
        if !seen(w, p) && !seen(w, kite) {
            continue;
        }
        person(d, p, hash(h, 5), None, -side, "kite_flyer", id);
        d.line(p + vec2(4.0, 0.0), kite, Color::rgba(240, 240, 230, 160))
            .tag("kite", id);
        let c = COLORS[(hash(h, 6) % 4) as usize];
        let c2 = COLORS[((hash(h, 6) + 1) % 4) as usize];
        // A diamond: a wide middle and narrower rows above and below.
        d.rect(Rect::new(kite.x - 1.0, kite.y - 4.0, 2.0, 2.0), c)
            .tag("kite", id);
        d.rect(Rect::new(kite.x - 3.0, kite.y - 2.0, 6.0, 2.0), c)
            .tag("kite", id);
        d.rect(Rect::new(kite.x - 2.0, kite.y, 4.0, 2.0), c2)
            .tag("kite", id);
        d.rect(Rect::new(kite.x - 1.0, kite.y + 2.0, 2.0, 2.0), c2)
            .tag("kite", id);
        for k in 1..=5u32 {
            let kf = k as f32;
            let swing = 2.0 * trig::sin(t * 0.08 + phase + kf * 0.9);
            let q = fl(kite + vec2(swing - kf * 1.5, side * (kf * 3.0 + 3.0)));
            d.rect(
                Rect::new(q.x, q.y, 1.0, 1.0),
                if k % 2 == 0 { c } else { WHITE },
            )
            .tag("kite", id);
        }
    }
}

pub(crate) fn person(
    d: &mut DrawList,
    p: Vec2,
    look: u32,
    wave: Option<bool>,
    _water: f32,
    tag: &'static str,
    id: u32,
) {
    use crate::figure_draw::{Pose, figure, shadow};
    let skin = crate::boat_draw::SKIN[(look % 4) as usize];
    shadow(d, p, tag, id);
    let pose = Pose {
        right: wave.is_none(),
        ..Pose::STAND
    };
    figure(d, p, look, pose, tag, id);
    if let Some(up) = wave {
        let tip = if up { vec2(7.0, -5.0) } else { vec2(8.0, -2.0) };
        d.line(p + vec2(4.0, 1.0), p + tip, skin).tag(tag, id);
    }
}

/// Folk on the banks by day: anglers sitting with a line in the water, people
/// by the farms and the town who wave as the boat goes by, and in the town
/// children who run along the bank beside it for a while.
fn folk(w: &World, d: &mut DrawList) {
    let hour = w.clock().1;
    if !(7.0..19.5).contains(&hour)
        || matches!(
            w.weather(),
            crate::weather::Weather::Rain | crate::weather::Weather::Storm
        )
    {
        return;
    }
    let boat_x = w.boat.center().x;
    let winter = w.season() == crate::weather::Season::Winter;
    for (x, h) in stretches(w, 420.0, 0xF01C) {
        let region = w.river.region(x + 210.0);
        let chance = match region {
            Region::Town => 0.7,
            Region::Farmland => 0.5,
            Region::Pines | Region::Marsh => 0.3,
            _ => 0.15,
        } * if winter { 0.5 } else { 1.0 };
        if unit(h) >= chance {
            continue;
        }
        let side = if hash(h, 1).is_multiple_of(2) {
            1.0
        } else {
            -1.0
        };
        let gx = x + 60.0 + unit(hash(h, 2)) * 300.0;
        let bank = |px: f32| w.river.center(px) + side * (w.river.half_width(px) + 9.0);
        let near = (boat_x - gx).abs() < 140.0;
        let kind = match region {
            Region::Town => hash(h, 3) % 3,
            Region::Farmland => hash(h, 3) % 2,
            _ => 0,
        };
        match kind {
            // An angler, sitting still with a line out.
            0 => {
                let p = fl(vec2(gx, bank(gx)));
                if !seen(w, p) {
                    continue;
                }
                let id = hash(h, 4);
                person(d, p, hash(h, 5), None, -side, "angler", id);
                let tip = p + vec2(6.0, -side * 14.0);
                d.line(p + vec2(3.0, -side * 1.0), tip, WOOD4)
                    .tag("angler", id);
                let bob = trig::sin(w.tick as f32 * 0.05 + unit(id) * 6.0);
                d.rect(
                    Rect::new(tip.x, tip.y - side * (4.0 + bob), 1.0, 1.0),
                    ROOF3,
                )
                .tag("angler", id);
            }
            // One or two who wave as the boat comes by.
            1 => {
                let n = 1 + hash(h, 6) % 2;
                for k in 0..n {
                    let px = gx + k as f32 * 10.0;
                    let p = fl(vec2(px, bank(px) + side * k as f32 * 2.0));
                    if !seen(w, p) {
                        continue;
                    }
                    let id = hash(h, 10 + k);
                    let wave = near.then_some((w.tick / 12 + u64::from(k)).is_multiple_of(2));
                    person(d, p, hash(h, 20 + k), wave, -side, "waver", id);
                }
            }
            // Children: they run beside the boat along a stretch of bank, then
            // stop at its end and wave.
            _ => {
                let n = 2 + hash(h, 6) % 2;
                let run = 160.0;
                let lead = (boat_x + 20.0).clamp(gx, gx + run);
                for k in 0..n {
                    let px = lead - k as f32 * 11.0;
                    let running = boat_x + 20.0 > gx && boat_x + 20.0 < gx + run;
                    let hop = if running && (w.tick / 6 + u64::from(k)).is_multiple_of(2) {
                        1.0
                    } else {
                        0.0
                    };
                    let p = fl(vec2(px, bank(px) + side * (k % 2) as f32 * 4.0 - hop));
                    if !seen(w, p) {
                        continue;
                    }
                    let id = hash(h, 30 + k);
                    let wave = near.then_some((w.tick / 10 + u64::from(k)).is_multiple_of(2));
                    person(d, p, hash(h, 40 + k), wave, -side, "child", id);
                }
            }
        }
    }
}

/// Steps in each window of a clear night that may bring a shooting star, and
/// how long one lasts.
const STAR_EVERY: u64 = 600;
const STAR_LIFE: u64 = 40;

/// Now and then on a clear night a shooting star streaks across the sky.
fn shooting_star(w: &World, d: &mut DrawList) {
    let n = (w.tick / STAR_EVERY) as u32;
    let h = hash(w.river.seed ^ 0x57A2, n);
    if unit(h) >= 0.4 {
        return;
    }
    let start_at = u64::from(hash(h, 1)) % (STAR_EVERY - STAR_LIFE);
    let age = (w.tick % STAR_EVERY).wrapping_sub(start_at);
    if age >= STAR_LIFE {
        return;
    }
    let from = vec2(
        120.0 + unit(hash(h, 2)) * (VIEW.x - 160.0),
        10.0 + unit(hash(h, 3)) * 110.0,
    );
    let dir = vec2(-0.9, 0.45);
    let k = age as f32;
    let fade = 1.0 - k / STAR_LIFE as f32;
    let head = w.camera + from + dir * (k * 6.0);
    for t in 0..14u32 {
        let a = fl(head - dir * (t as f32 * 2.0));
        let glow = (1.0 - t as f32 / 14.0) * fade;
        let c = Color::rgba(255, 250, 220, (255.0 * glow) as u8);
        d.rect(Rect::new(a.x, a.y, 2.0, 1.0), c)
            .tag("shooting_star", n);
    }
    let p = fl(head);
    d.rect(Rect::new(p.x - 1.0, p.y - 1.0, 2.0, 2.0), WHITE)
        .tag("shooting_star", n);
}

/// Northern lights on a clear winter night: curtains of green, pink at
/// their tops, rippling slowly along the top of the view.
fn aurora(w: &World, d: &mut DrawList) {
    let strength = w.aurora();
    if strength <= 0.0 {
        return;
    }
    let t = w.tick as f32;
    let step = 4.0;
    let columns = (VIEW.x / step) as u32;
    for k in 0..columns {
        let x = k as f32 * step;
        // The curtain's foot waves slowly; its height and brightness move too.
        let foot = 95.0
            + 22.0 * trig::sin(x * 0.012 + t * 0.0015)
            + 9.0 * trig::sin(x * 0.031 - t * 0.0023);
        let tall = 44.0 + 46.0 * (0.5 + 0.5 * trig::sin(x * 0.019 + t * 0.001));
        let bright = 0.25
            + 0.5 * (0.5 + 0.5 * trig::sin(x * 0.047 + t * 0.004))
            + 0.25 * (0.5 + 0.5 * trig::sin(x * 0.13 - t * 0.006));
        let a = |base: f32| (base * strength * bright) as u8;
        let at = w.camera + vec2(x, foot);
        let lower = tall * 0.35;
        d.rect(
            Rect::new(at.x, (at.y - lower).floor(), step, lower.floor()),
            Color::rgba(70, 235, 150, a(115.0)),
        )
        .blend(Blend::Add)
        .tag("aurora", k);
        let upper = tall * 0.45;
        d.rect(
            Rect::new(at.x, (at.y - lower - upper).floor(), step, upper.floor()),
            Color::rgba(60, 190, 160, a(62.0)),
        )
        .blend(Blend::Add)
        .tag("aurora", k);
        let crown = tall * 0.2;
        d.rect(
            Rect::new(
                at.x,
                (at.y - lower - upper - crown).floor(),
                step,
                crown.floor(),
            ),
            Color::rgba(190, 80, 200, a(44.0)),
        )
        .blend(Blend::Add)
        .tag("aurora", k);
    }
}

/// A regatta: five little sailboats overtaking in a staggered line along the
/// side of the river away from the boat, each with its wake and its sail.
fn regatta(w: &World, d: &mut DrawList) {
    let Some((n, k)) = w.regatta() else {
        return;
    };
    let h = hash(w.river.seed ^ 0x5A11, n);
    let boat = w.boat.center();
    let mid = w.river.center(boat.x);
    // The side of the river the boat is not on, near the bank.
    let near_top = boat.y > mid;
    const SAILS: [Color; 5] = [ROOF2, WATER4, FIRE1, LEAF4, CLOTH2];
    for i in 0..5u32 {
        let hi = hash(h, 10 + i);
        // Staggered, the leader ahead; each a little faster or slower.
        let lead = 1.0 + (unit(hi) - 0.5) * 0.12;
        let sx = -60.0 + k * lead * (VIEW.x + 160.0) - i as f32 * 26.0;
        let x = w.camera.x + sx;
        let (top, bottom) = (w.river.top(x), w.river.bottom(x));
        let lane = 0.08 + 0.13 * unit(hash(hi, 1));
        let across = if near_top { lane } else { 1.0 - lane };
        let y = top + (bottom - top) * across;
        let p = fl(vec2(x, y));
        // The wake behind.
        for t in 1..4 {
            let dx = t as f32 * 5.0;
            d.rect(
                Rect::new(p.x - 6.0 - dx, p.y - 1.0 - t as f32, 3.0, 1.0),
                FOAM,
            )
            .tag("regatta_wake", i);
            d.rect(
                Rect::new(p.x - 6.0 - dx, p.y + 1.0 + t as f32, 3.0, 1.0),
                FOAM,
            )
            .tag("regatta_wake", i);
        }
        // The hull from above, pointed at the bow.
        d.rect(Rect::new(p.x - 5.0, p.y - 2.0, 9.0, 4.0), WHITE)
            .tag("regatta", i);
        d.rect(Rect::new(p.x + 4.0, p.y - 1.0, 2.0, 2.0), WHITE)
            .tag("regatta", i);
        d.rect(Rect::new(p.x - 4.0, p.y - 1.0, 7.0, 2.0), WOOD2)
            .tag("regatta", i);
        // The sail out to one side on its boom, filling as it goes.
        let sail = SAILS[((hash(hi, 2) + i) % 5) as usize];
        let side = if near_top { 1.0 } else { -1.0 };
        for row in 0..4 {
            let len = 7.0 - row as f32 * 1.5;
            d.rect(
                Rect::new(
                    p.x - 1.0 - len * 0.5,
                    p.y + side * (2.0 + row as f32),
                    len,
                    1.0,
                ),
                sail,
            )
            .tag("regatta", i);
        }
    }
}

/// Steps an otter takes to swim along, dive and come up again.
const OTTER_CYCLE: u64 = 260;

/// Otters by the banks of the woods, the marsh and the delta: a head
/// swimming along, a back rolling over as it dives, rings where it went down.
fn otters(w: &World, d: &mut DrawList) {
    for (x, h) in stretches(w, 520.0, 0x077E) {
        let chance = match w.river.region(x) {
            Region::Pines | Region::Marsh => 0.45,
            Region::Delta => 0.3,
            _ => 0.0,
        };
        if unit(h) >= chance {
            continue;
        }
        let side = if hash(h, 3).is_multiple_of(2) {
            1.0
        } else {
            -1.0
        };
        let count = 1 + hash(h, 4) % 3;
        for k in 0..count {
            let id = hash(h, 20 + k);
            let offset = u64::from(hash(id, 1)) % OTTER_CYCLE;
            let phase = (w.tick + offset) % OTTER_CYCLE;
            let lap = (w.tick + offset) / OTTER_CYCLE;
            // Each time up it is a little further along, against the stream.
            let along = (lap % 6) as f32 * 9.0 - phase as f32 * 0.05;
            let px = x + 120.0 + unit(hash(id, 2)) * 260.0 + along;
            let half = w.river.half_width(px);
            let py = w.river.center(px) + side * (half - 14.0 - unit(hash(id, 3)) * 12.0);
            let p = fl(vec2(px, py));
            if !seen(w, p) {
                continue;
            }
            match phase {
                0..170 => {
                    // Swimming: a V of wake behind a brown head.
                    d.line(p + vec2(2.0, -2.0), p + vec2(7.0, -4.0), FOAM)
                        .tag("otter", id);
                    d.line(p + vec2(2.0, 2.0), p + vec2(7.0, 4.0), FOAM)
                        .tag("otter", id);
                    d.circle(p, 2.5, WOOD1).tag("otter", id);
                    d.rect(Rect::new(p.x - 2.0, p.y - 1.0, 1.0, 1.0), INK)
                        .tag("otter", id);
                }
                170..200 => {
                    // Rolling over: the back, then the tail, going under.
                    let k = (phase - 170) as f32 / 30.0;
                    let r = Rect::new(p.x - 3.0 + k * 4.0, p.y - 1.5, 7.0 - k * 4.0, 3.0);
                    d.rect(r, WOOD2).tag("otter", id);
                    d.rect(Rect::new(r.right(), p.y - 0.5, 3.0, 1.0), WOOD1)
                        .tag("otter", id);
                }
                _ => {
                    // Rings on the water where it went down.
                    let k = (phase - 200) as f32;
                    let r = 2.0 + k * 0.12;
                    let fade = (1.0 - k / 60.0).clamp(0.0, 1.0);
                    let c = Color::rgba(168, 208, 204, (150.0 * fade) as u8);
                    let ring = Rect::new(p.x - r + 4.0, p.y - r * 0.6, r * 2.0, r * 1.2);
                    // Its corners cut, or it reads as a box on the water.
                    let (x, y) = (ring.x.floor(), ring.y.floor());
                    let (wide, tall) = (ring.w.floor().max(4.0), ring.h.floor().max(3.0));
                    let cut = if tall >= 6.0 { 2.0 } else { 1.0 };
                    for (rx, ry, rw, rh) in [
                        (cut, 0.0, wide - cut * 2.0, 1.0),
                        (cut, tall - 1.0, wide - cut * 2.0, 1.0),
                        (0.0, cut, 1.0, tall - cut * 2.0),
                        (wide - 1.0, cut, 1.0, tall - cut * 2.0),
                    ] {
                        d.rect(Rect::new(x + rx, y + ry, rw, rh), c)
                            .tag("otter_rings", id);
                    }
                    if cut > 1.0 {
                        for (cx, cy) in [
                            (1.0, 1.0),
                            (wide - 2.0, 1.0),
                            (1.0, tall - 2.0),
                            (wide - 2.0, tall - 2.0),
                        ] {
                            d.rect(Rect::new(x + cx, y + cy, 1.0, 1.0), c)
                                .tag("otter_rings", id);
                        }
                    }
                }
            }
        }
    }
}

/// Steps a kingfisher sits between dives, and how long a dive takes.
const KINGFISHER_CYCLE: u64 = 420;
const DIVE: u64 = 50;

/// Kingfishers on branches over the water in the woods and the marsh, that
/// drop into the river now and then and fly back up to their perch.
fn kingfishers(w: &World, d: &mut DrawList) {
    if w.night() {
        return;
    }
    for (x, h) in stretches(w, 700.0, 0xF15E) {
        let chance = match w.river.region(x) {
            Region::Pines | Region::Marsh | Region::Highland => 0.4,
            _ => 0.0,
        };
        if unit(h) >= chance {
            continue;
        }
        let bx = x + 100.0 + unit(hash(h, 1)) * 400.0;
        let top = hash(h, 2).is_multiple_of(2);
        let bank = if top {
            w.river.top(bx)
        } else {
            w.river.bottom(bx)
        };
        let reach = if top { 1.0 } else { -1.0 };
        // The branch: from the bank out over the water.
        let root = vec2(bx - 10.0, bank - reach * 6.0);
        let tip = vec2(bx + 6.0, bank + reach * 10.0);
        if !seen(w, tip) {
            continue;
        }
        d.line(fl(root), fl(tip), WOOD0).tag("branch", h);
        d.line(
            fl(root + vec2(6.0, reach * 6.0)),
            fl(root + vec2(9.0, reach * 2.0)),
            WOOD0,
        )
        .tag("branch", h);
        let perch = fl(tip - vec2(4.0, reach * 2.5) - vec2(0.0, 2.0));
        let phase = (w.tick + u64::from(hash(h, 3))) % KINGFISHER_CYCLE;
        let dive_at = KINGFISHER_CYCLE - DIVE;
        let water = perch + vec2(10.0, reach * 16.0);
        let p = if phase < dive_at {
            perch
        } else {
            let k = (phase - dive_at) as f32 / DIVE as f32;
            // Down to the water by half way, then back up.
            let out = 1.0 - (k * 2.0 - 1.0).abs();
            fl(perch + (water - perch) * out)
        };
        if phase >= dive_at && (phase - dive_at) * 2 / DIVE == 1 && (phase - dive_at) < DIVE / 2 + 6
        {
            d.circle(water, 3.0, FOAM).tag("kingfisher_splash", h);
        }
        d.rect(Rect::new(p.x - 2.0, p.y - 1.0, 4.0, 2.0), WATER4)
            .tag("kingfisher", h);
        d.rect(Rect::new(p.x - 2.0, p.y + 1.0, 3.0, 1.0), FIRE1)
            .tag("kingfisher", h);
        d.rect(Rect::new(p.x + 1.0, p.y - 2.0, 2.0, 1.0), FOAM)
            .tag("kingfisher", h);
        d.rect(Rect::new(p.x + 3.0, p.y - 1.0, 2.0, 1.0), INK)
            .tag("kingfisher", h);
    }
}
