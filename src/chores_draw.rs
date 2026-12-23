//! How chores and pastimes look: the marks on the deck that call for them, and
//! what the crew hold while they are at it.

use engine::prelude::*;

use crate::World;
use crate::boat::{Boat, CELL, Room};
use crate::boat_draw::{SKIN, lift};
use crate::chores::{Chore, Pastime, open_sky, opponent};
use crate::colors::*;
use crate::crew::{Job, Member};
use crate::draw::fl;
use crate::river::hash3;
use crate::weather::{Season, Weather};

/// Dirt a mark on the boards stands for, and the most marks on one cell.
const PER_MARK: u32 = 3;
const MARKS: u32 = 8;

/// Dirt, leaves, snow and wet on the boards of floor `f`, and unmade beds.
pub fn marks(w: &World, d: &mut DrawList, f: u8, off: Vec2) {
    let b = &w.boat;
    let up = vec2(0.0, -lift(f)) + off;
    let season = w.season();
    for c in b.cells.iter().filter(|c| c.floor == f) {
        if c.dirt == 0 && c.wet == 0 {
            continue;
        }
        let r = b.cell_rect(c.col, c.row);
        let at = |x: f32, y: f32, w: f32, h: f32| Rect::new(r.x + up.x + x, r.y + up.y + y, w, h);
        let id = (c.col * 131 + c.row * 17 + i32::from(f)) as u32;
        if matches!(c.room, Room::Bed | Room::Bunk) {
            // The blanket thrown back in a heap, till someone makes the bed.
            let abed = w
                .aboard()
                .any(|m| m.job == Job::Sleep && m.path.is_empty() && m.cell() == c.spot());
            if c.dirt > 0 && !abed {
                d.rect(at(6.0, 3.0, 8.0, 10.0), CLOTH1).tag("unmade", id);
                d.rect(at(9.0, 5.0, 5.0, 8.0), CLOTH0).tag("unmade", id);
                d.rect(at(8.0, 8.0, 4.0, 5.0), CLOTH0).tag("unmade", id);
                d.rect(at(9.0, 6.0, 4.0, 1.0), CLOTH2).tag("unmade", id);
                d.rect(at(9.0, 10.0, 3.0, 1.0), CLOTH1).tag("unmade", id);
            }
            continue;
        }
        if !matches!(c.room, Room::Deck | Room::Fishing) {
            continue;
        }
        if c.wet > 0 {
            // Boards dark from the mop, with a glint on them, drying plank by plank.
            let left = u32::from(c.wet) * 4 / u32::from(crate::chores::WET);
            for k in 0..=left.min(3) {
                let plank = [2, 0, 3, 1][k as usize] as f32;
                d.rect(at(0.0, plank * 4.0, CELL, 3.0), INK)
                    .blend(Blend::Darker)
                    .tag("mopped", id);
                let x = 2.0 + ((c.col + k as i32 * 5) % 10).abs() as f32;
                d.rect(at(x, plank * 4.0 + 1.0, 3.0, 1.0), WATER4)
                    .tag("mopped", id);
            }
        }
        // Under the mop or the broom the marks go one by one.
        let left = w
            .crew
            .iter()
            .find_map(|m| match m.job {
                Job::Chore(k @ (Chore::Scrub | Chore::Sweep))
                    if m.path.is_empty() && m.target == c.spot() =>
                {
                    Some(1.0 - m.work as f32 / k.steps() as f32)
                }
                _ => None,
            })
            .unwrap_or(1.0);
        let n = (u32::from(c.dirt) / PER_MARK).min(MARKS) as f32 * left;
        let open = open_sky(b, c.spot());
        for k in 0..n.ceil() as u32 {
            let h = hash3(id, k, 0xD127);
            let (x, y) = ((h % 13) as f32 + 1.0, ((h >> 8) % 13) as f32 + 1.0);
            let odd = (h >> 16).is_multiple_of(2);
            match season {
                Season::Winter if open => {
                    d.rect(at(x - 1.0, y, 4.0, 2.0), SNOW1).tag("dirt", id);
                    d.rect(at(x, y - 1.0, 2.0, 2.0), SNOW2).tag("dirt", id);
                }
                Season::Autumn if open => {
                    let color = [FIRE0, FIELD2, ROOF2, FIRE1][((h >> 20) % 4) as usize];
                    let (lw, lh) = if odd { (2.0, 1.0) } else { (1.0, 2.0) };
                    d.rect(at(x, y, lw, lh), color).tag("dirt", id);
                }
                _ => {
                    // The print of a boot, or a smudge.
                    let (mw, mh) = if odd { (3.0, 2.0) } else { (2.0, 1.0) };
                    d.rect(at(x, y, mw, mh), WOOD0).tag("dirt", id);
                }
            }
        }
    }
}

/// How far someone settles from the middle of their cell: down to the edge of
/// the deck to put their feet in the water, and in toward the cards.
pub fn seat(m: &Member) -> Vec2 {
    if !m.path.is_empty() {
        return Vec2::ZERO;
    }
    let k = (m.work as f32 / 30.0).min(1.0);
    match m.job {
        Job::Pastime(Pastime::Paddle) => vec2(0.0, (5.0 * k).round()),
        // Over the rim and in.
        Job::Pastime(Pastime::Bath) => {
            let to = vec2(m.target.1 as f32 + 0.5, m.target.2 as f32 + 0.5) - m.at;
            let hop = -4.0 * (1.0 - (2.0 * k - 1.0).abs());
            fl(to * CELL * k + vec2(0.0, hop - 2.0 * k))
        }
        _ => Vec2::ZERO,
    }
}

/// Whether someone is stretched out for a nap, drawn as asleep.
pub fn dozing(m: &Member) -> bool {
    m.job == Job::Pastime(Pastime::Nap)
}

/// What someone at a chore or a pastime holds, drawn over them. `p` is their
/// middle on the screen's whole pixels.
pub fn props(w: &World, d: &mut DrawList, m: &Member, p: Vec2) {
    if !m.path.is_empty() || m.land.is_some() {
        return;
    }
    let id = m.id;
    let t = m.work as f32;
    let at = |x: f32, y: f32, w: f32, h: f32| Rect::new(p.x + x, p.y + y, w, h);
    // Toward the cell the chore is about, when they stand beside it.
    let to = |b: &Boat| {
        let c = b.cell_rect(m.target.1, m.target.2).center() - b.pos - m.at * CELL;
        vec2(sign(c.x), sign(c.y))
    };
    match m.job {
        Job::Chore(Chore::Scrub) => {
            let s = (trig::sin(t * 0.09) * 4.0).round();
            // The pail, its water, and suds off the mop.
            d.rect(at(-10.0, 0.0, 5.0, 5.0), STONE1).tag("pail", id);
            d.rect(at(-9.0, 0.0, 3.0, 2.0), WATER4).tag("pail", id);
            for k in 0..4u32 {
                let h = hash3(id, k, (m.work / 24) & 0xFFFF);
                d.rect(
                    at(
                        s + (h % 9) as f32 - 3.0,
                        5.0 + ((h >> 8) % 4) as f32,
                        1.0,
                        1.0,
                    ),
                    FOAM,
                )
                .tag("suds", id);
            }
            d.line(p + vec2(4.0, -3.0), p + vec2(s + 1.0, 6.0), WOOD4)
                .tag("mop", id);
            d.rect(at(s - 1.0, 5.0, 5.0, 2.0), CLOTH2).tag("mop", id);
            d.rect(at(s - 1.0, 7.0, 1.0, 1.0), CLOTH1).tag("mop", id);
            d.rect(at(s + 2.0, 7.0, 1.0, 1.0), CLOTH1).tag("mop", id);
        }
        Job::Chore(Chore::Sweep) => {
            // Long strokes toward the rail, and what they lift.
            let k = (t / 45.0) % 1.0;
            let s = (k * 8.0 - 4.0).round();
            d.line(p + vec2(3.0, -4.0), p + vec2(s + 1.0, 5.0), WOOD4)
                .tag("broom", id);
            d.rect(at(s - 1.0, 5.0, 5.0, 3.0), FIELD2).tag("broom", id);
            d.rect(at(s - 1.0, 7.0, 5.0, 1.0), FIELD0).tag("broom", id);
            let fly = if w.season() == Season::Winter {
                SNOW2
            } else {
                FIRE1
            };
            for j in 0..3 {
                let x = s + 5.0 + k * 5.0 + j as f32 * 2.0;
                let y = 6.0 - k * (3.0 + j as f32 * 2.0);
                d.rect(at(x.round(), y.round(), 1.0, 1.0), fly)
                    .tag("swept", id);
            }
        }
        Job::Chore(Chore::Bed) => {
            // The blanket shaken out over the bed.
            let dir = to(&w.boat);
            let puff = trig::sin(t * 0.12) * 2.0;
            let c = fl(p + dir * 9.0 + vec2(0.0, puff));
            d.rect(Rect::new(c.x - 5.0, c.y - 3.0, 10.0, 6.0), CLOTH2)
                .tag("blanket", id);
            d.rect(Rect::new(c.x - 5.0, c.y + 1.0, 10.0, 1.0), CLOTH1)
                .tag("blanket", id);
            d.rect(Rect::new(c.x - 2.0, c.y - 3.0, 1.0, 6.0), CLOTH1)
                .tag("blanket", id);
        }
        Job::Chore(Chore::Water) => {
            let dir = to(&w.boat);
            let c = fl(p + dir * 6.0);
            d.rect(Rect::new(c.x - 2.0, c.y - 3.0, 5.0, 4.0), STONE3)
                .tag("can", id);
            d.rect(Rect::new(c.x - 1.0, c.y - 4.0, 3.0, 1.0), STONE1)
                .tag("can", id);
            for k in 0..4u32 {
                let fall = ((m.work + k * 6) % 24) as f32 / 24.0;
                let q = fl(c
                    + dir * (3.0 + fall * 4.0)
                    + vec2((k as f32 - 1.5) * 1.5 * dir.y.abs(), fall * 4.0));
                d.rect(Rect::new(q.x, q.y, 1.0, 1.0), WATER4)
                    .tag("sprinkle", id);
            }
        }
        Job::Chore(Chore::Lantern) => {
            let dir = to(&w.boat);
            let c = p + dir * 9.0;
            let q = fl(c + vec2(trig::cos(t * 0.15), trig::sin(t * 0.15)) * 2.0);
            d.line(p + dir * 3.0, q, SKIN[(m.look % 4) as usize])
                .tag("wipe", id);
            d.rect(Rect::new(q.x - 1.0, q.y - 1.0, 3.0, 3.0), CLOTH2)
                .tag("wipe", id);
            // A gleam as the glass comes clean.
            if (m.work / 16) % 4 == 3 {
                let g = fl(c);
                d.rect(Rect::new(g.x - 1.0, g.y - 4.0, 1.0, 3.0), WHITE)
                    .tag("gleam", id);
                d.rect(Rect::new(g.x - 2.0, g.y - 3.0, 3.0, 1.0), WHITE)
                    .tag("gleam", id);
            }
        }
        Job::Chore(Chore::Eggs) => {
            // A basket, and an egg from the straw now and then.
            let dir = to(&w.boat);
            d.rect(at(-8.0, 1.0, 6.0, 4.0), WOOD3).tag("basket", id);
            d.rect(at(-8.0, 3.0, 6.0, 1.0), WOOD1).tag("basket", id);
            d.rect(at(-7.0, -1.0, 4.0, 1.0), WOOD1).tag("basket", id);
            for k in 0..(m.work / 80).min(2) {
                d.rect(at(-7.0 + 3.0 * k as f32, 0.0, 2.0, 2.0), WHITE)
                    .tag("egg", id);
            }
            let reach = 4.0 + trig::sin(t * 0.08).abs() * 4.0;
            d.line(
                p + dir * 2.0,
                fl(p + dir * reach),
                SKIN[(m.look % 4) as usize],
            )
            .tag("reach", id);
        }
        Job::Chore(Chore::Stove) => {
            let dir = to(&w.boat);
            let s = trig::sin(t * 0.12) * 2.0;
            let q = fl(p + dir * (7.0 + s));
            d.line(p + dir * 2.0, q, STONE3).tag("rake", id);
            d.rect(Rect::new(q.x - 1.0, q.y - 1.0, 3.0, 2.0), STONE3)
                .tag("rake", id);
            d.rect(at(-9.0, 1.0, 4.0, 4.0), STONE1).tag("pail", id);
            d.rect(at(-8.0, 1.0, 2.0, 1.0), STONE3).tag("pail", id);
            // Ash going up.
            for k in 0..3u32 {
                let rise = ((m.work + k * 20) % 60) as f32 / 60.0;
                let a = (150.0 * (1.0 - rise)) as u8;
                let q = fl(p + dir * 7.0 + vec2(k as f32 * 2.0 - 2.0, -rise * 8.0));
                d.rect(Rect::new(q.x, q.y, 2.0, 2.0), Color::rgba(152, 161, 174, a))
                    .tag("ash", id);
            }
        }
        Job::Chore(Chore::Nets) => {
            // The net over their knees, a hand going along it.
            for x in 0..6 {
                d.rect(at(-7.0 + x as f32 * 3.0, 3.0, 1.0, 7.0), CLOTH1)
                    .tag("net", id);
            }
            for y in 0..3 {
                d.rect(at(-7.0, 3.0 + y as f32 * 3.0, 16.0, 1.0), CLOTH1)
                    .tag("net", id);
            }
            let x = -6.0 + ((m.work / 30) % 13) as f32;
            let y = if (m.work / 15).is_multiple_of(2) {
                4.0
            } else {
                6.0
            };
            d.rect(at(x, y, 2.0, 2.0), SKIN[(m.look % 4) as usize])
                .tag("net", id);
        }
        Job::Chore(Chore::Stow) => {
            // A box lifted over onto the stack, and back for the next.
            let dir = to(&w.boat);
            let k = 0.5 - 0.5 * trig::cos(t * std::f32::consts::TAU / 140.0);
            let q = fl(p
                + dir * (3.0 + k * 6.0)
                + vec2(0.0, -trig::sin(k * std::f32::consts::PI) * 4.0));
            d.rect(Rect::new(q.x - 3.0, q.y - 2.0, 6.0, 5.0), WOOD1)
                .tag("box", id);
            d.rect(Rect::new(q.x - 2.0, q.y - 1.0, 4.0, 3.0), WOOD4)
                .tag("box", id);
        }
        Job::Chore(k @ (Chore::HangOut | Chore::TakeIn)) => {
            // The basket at their feet; pieces go up on the line one by one.
            d.rect(at(-10.0, 1.0, 6.0, 4.0), SAND1).tag("basket", id);
            d.rect(at(-9.0, 0.0, 4.0, 2.0), CLOTH2).tag("basket", id);
            let up = if (m.work / 40).is_multiple_of(2) {
                -9.0
            } else {
                -6.0
            };
            let color = [CLOTH2, ROOF2, WATER4][((m.work / 80) % 3) as usize];
            d.rect(at(-3.0, up, 7.0, 4.0), color).tag("cloth", id);
            if k == Chore::HangOut {
                d.rect(at(-8.0, -10.0, 16.0, 1.0), CLOTH1).tag("line", id);
            }
        }
        Job::Pastime(k) => {
            if w.weather() == Weather::Rain && open_sky(&w.boat, m.target) {
                tarp(d, p, id);
            }
            pastime(w, d, m, p, k);
        }
        Job::Cook | Job::Dine => crate::cooking_draw::props(w, d, m, p),
        _ => {}
    }
}

fn sign(v: f32) -> f32 {
    if v > 1.0 {
        1.0
    } else if v < -1.0 {
        -1.0
    } else {
        0.0
    }
}

/// A canvas on two poles behind someone sitting out the rain.
fn tarp(d: &mut DrawList, p: Vec2, id: u32) {
    d.rect(Rect::new(p.x - 7.0, p.y - 10.0, 1.0, 13.0), WOOD1)
        .tag("tarp", id);
    d.rect(Rect::new(p.x + 7.0, p.y - 10.0, 1.0, 13.0), WOOD1)
        .tag("tarp", id);
    d.rect(Rect::new(p.x - 8.0, p.y - 13.0, 17.0, 6.0), CLOTH0)
        .tag("tarp", id);
    d.rect(Rect::new(p.x - 8.0, p.y - 13.0, 17.0, 3.0), CLOTH1)
        .tag("tarp", id);
}

fn pastime(w: &World, d: &mut DrawList, m: &Member, p: Vec2, k: Pastime) {
    let id = m.id;
    let t = m.work as f32;
    let at = |x: f32, y: f32, w: f32, h: f32| Rect::new(p.x + x, p.y + y, w, h);
    let skin = SKIN[(m.look % 4) as usize];
    match k {
        Pastime::Bath => {
            if m.work >= 24 {
                let hot = crate::pairs::partner(&w.boat, crate::pairs::Pair::HotBath, m.target);
                crate::comforts::bath(w, d, m.target, hot.is_some(), id);
            }
        }
        Pastime::Read => {
            d.rect(at(-5.0, 2.0, 10.0, 5.0), ROOF1).tag("book", id);
            d.rect(at(-4.0, 2.0, 4.0, 4.0), WHITE).tag("book", id);
            d.rect(at(1.0, 2.0, 3.0, 4.0), WHITE).tag("book", id);
            d.rect(at(-3.0, 3.0, 2.0, 1.0), STONE3).tag("book", id);
            d.rect(at(1.0, 4.0, 2.0, 1.0), STONE3).tag("book", id);
            // A page turned now and then.
            let turn = m.work % 210;
            if turn < 18 {
                let x = 3.0 - turn as f32 / 18.0 * 6.0;
                d.rect(at(x.round(), 1.0, 1.0, 5.0), CLOTH2).tag("page", id);
            }
        }
        Pastime::Whittle => {
            let s = ((m.work / 8) % 5) as f32;
            d.rect(at(-3.0, 3.0, 9.0, 2.0), WOOD4).tag("whittle", id);
            d.rect(at(-1.0 + s, 1.0, 1.0, 3.0), STONE3)
                .tag("whittle", id);
            d.rect(at(-2.0 + s, 1.0, 1.0, 1.0), skin).tag("whittle", id);
            // Shavings pile up at their feet.
            for j in 0..(m.work / 90).min(8) {
                let h = hash3(id, j, 0x5A17);
                d.rect(
                    at((h % 11) as f32 - 5.0, 6.0 + ((h >> 8) % 3) as f32, 1.0, 1.0),
                    CLOTH2,
                )
                .tag("shavings", id);
            }
        }
        Pastime::Cards => cards(w, d, m, p),
        Pastime::Paddle => {
            // Legs over the edge, kicking, and rings on the water.
            let kick = (trig::sin(t * 0.07) * 1.5).round();
            d.rect(at(-3.0, 3.0, 2.0, 5.0 + kick), skin).tag("legs", id);
            d.rect(at(1.0, 3.0, 2.0, 5.0 - kick), skin).tag("legs", id);
            let ring = (t / 80.0) % 1.0;
            let a = (170.0 * (1.0 - ring)) as u8;
            let half = 3.0 + ring * 6.0;
            d.rect(
                at(-half.round(), 10.0, half.round() * 2.0, 1.0),
                Color::rgba(177, 231, 223, a),
            )
            .tag("ripple", id);
        }
        Pastime::Spyglass => {
            let s = (trig::sin(t * 0.02) * 3.0).round();
            d.line(p + vec2(2.0, -1.0), p + vec2(10.0, -1.0 + s), WOOD0)
                .tag("spyglass", id);
            d.line(p + vec2(2.0, 0.0), p + vec2(7.0, s * 0.6), WOOD3)
                .tag("spyglass", id);
            d.rect(at(10.0, -2.0 + s, 2.0, 3.0), FIRE2)
                .tag("spyglass", id);
        }
        // The talk shows over their heads (`growth_draw`).
        Pastime::Nap | Pastime::Chat => {}
        Pastime::Dog => {
            // A hand going back and forth over the dog, and a heart now and then.
            let c = w.boat.cell_rect(m.target.1, m.target.2).center() - w.boat.pos - m.at * CELL;
            let hand = fl(p + c * 0.75 + vec2(trig::sin(t * 0.12) * 2.0, -1.0));
            d.line(p + vec2(sign(c.x) * 3.0, sign(c.y) * 2.0), hand, skin)
                .tag("petting", id);
            let rise = (t % 120.0) / 60.0;
            if rise < 1.0 {
                let a = (255.0 * (1.0 - rise)) as u8;
                let q = fl(p + c + vec2(1.0, -8.0 - rise * 8.0));
                let red = Color::rgba(227, 117, 84, a);
                for (x, y, wd) in [(0.0, 0.0, 2.0), (3.0, 0.0, 2.0), (0.0, 1.0, 5.0)] {
                    d.rect(Rect::new(q.x + x, q.y + y, wd, 1.0), red)
                        .tag("heart", id);
                }
                d.rect(Rect::new(q.x + 1.0, q.y + 2.0, 3.0, 1.0), red)
                    .tag("heart", id);
                d.rect(Rect::new(q.x + 2.0, q.y + 3.0, 1.0, 1.0), red)
                    .tag("heart", id);
            }
        }
    }
}

/// Patience laid out before one player, or a game between two: a hand each and
/// a pile that grows between them.
fn cards(w: &World, d: &mut DrawList, m: &Member, p: Vec2) {
    let id = m.id;
    let card = |d: &mut DrawList, x: f32, y: f32, red: bool| {
        d.rect(Rect::new(x, y, 3.0, 4.0), WHITE).tag("cards", id);
        d.rect(
            Rect::new(x + 1.0, y + 1.0, 1.0, 2.0),
            if red { ROOF2 } else { INK },
        )
        .tag("cards", id);
    };
    let Some(o) = opponent(m, w.aboard()).filter(|o| o.path.is_empty()) else {
        let n = 1 + (m.work / 60) % 8;
        for k in 0..n {
            let (x, y) = ((k % 4) as f32 * 4.0 - 8.0, (k / 4) as f32 * 5.0 + 4.0);
            card(d, p.x + x, p.y + y, k % 3 == 1);
        }
        return;
    };
    let dir = if o.target.1 > m.target.1 { 1.0 } else { -1.0 };
    // A hand of cards held toward the other.
    for k in 0..3 {
        d.rect(
            Rect::new(p.x + dir * 4.0 - 1.0, p.y - 2.0 + k as f32 * 2.0, 3.0, 2.0),
            if k % 2 == 0 { WHITE } else { ROOF2 },
        )
        .tag("cards", id);
    }
    // The one on the left draws the pile, a crate for a table under it.
    if dir > 0.0 {
        let c = p + vec2(CELL * 0.5, 0.0);
        d.rect(Rect::new(c.x - 3.0, c.y - 1.0, 6.0, 7.0), WOOD1)
            .tag("table", id);
        d.rect(Rect::new(c.x - 2.0, c.y, 4.0, 5.0), WOOD3)
            .tag("table", id);
        let odd = (w.tick / 90).is_multiple_of(2);
        card(d, c.x - 1.0 - f32::from(u8::from(odd)), c.y, odd);
    }
}
