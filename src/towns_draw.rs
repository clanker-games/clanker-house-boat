//! Drawing the towns: the quay and its houses on the bank, its lamps after
//! dark, the coins rising from the boat, and the town's page of the book with
//! what it pays and what its chandler sells.

use engine::prelude::*;

use crate::colors::*;
use crate::country_draw::{house, house_glow, house_light};
use crate::draw::{BOOK, fl, good_color, good_icon};
use crate::nature_draw::wander;
use crate::river::hash;
use crate::stores::Good;
use crate::towns::{self, Fitting, Look, Town, Ware};
use crate::{Event, VIEW_H, VIEW_W, World};

/// The towns near enough the camera to draw.
fn near(w: &World) -> Vec<Town> {
    towns::grounds(w.river.seed, w.camera.x - 40.0, w.camera.x + VIEW_W + 40.0)
}

/// The bank the town stands on at x, and the way out of the water onto its
/// land (-1 up, +1 down).
fn bank(w: &World, t: &Town, x: f32) -> (f32, f32) {
    if t.top {
        (w.river.top(x), -1.0)
    } else {
        (w.river.bottom(x), 1.0)
    }
}

/// A point on a town's ground: `along` the bank from its place, `away` from
/// the water's edge onto the land.
fn ground(w: &World, t: &Town, along: f32, away: f32) -> Vec2 {
    let x = t.x + along;
    let (b, dir) = bank(w, t, x);
    vec2(x, b + dir * away)
}

/// A rect on a town's ground, its near edge `away` from the water.
fn plot(w: &World, t: &Town, along: f32, away: f32, wide: f32, deep: f32) -> Rect {
    let (_, dir) = bank(w, t, t.x);
    let p = ground(w, t, along, away);
    let y = if dir < 0.0 { p.y - deep } else { p.y };
    Rect::new(p.x.floor(), y.floor(), wide, deep)
}

/// The quay wall's half length.
const QUAY: f32 = 112.0;

/// Every town on screen: the stone quay along the bank, two jetties, stalls,
/// its name on a board, houses behind, and the townsfolk.
pub fn town(w: &World, d: &mut DrawList) {
    for t in near(w) {
        let id = t.n;
        let (_, dir) = bank(w, &t, t.x);
        // Trodden earth behind the quay, where the town does its business.
        let mut x = t.x - QUAY - 6.0;
        while x < t.x + QUAY + 6.0 {
            let (b, _) = bank(w, &t, x);
            let end = ((x - t.x).abs() - QUAY + 14.0).max(0.0) * 0.5;
            let deep = (8.0 + 9.0 * wander(id ^ 0xEA, x, 17.0) - end).floor();
            if deep > 0.0 {
                let y = if dir < 0.0 { b - 9.0 - deep } else { b + 9.0 };
                d.noise(
                    Rect::new(x, y, 2.0, deep),
                    &[SAND0, SAND1, SAND1, SAND1, SAND2],
                    6,
                    id,
                )
                .octaves(2)
                .tag("town_yard", id);
            }
            x += 2.0;
        }
        // Those further up the screen first, so each stands before the next.
        let mut built = houses(w, &t);
        built.sort_by(|a, b| a.0.bottom().total_cmp(&b.0.bottom()));
        for (r, h) in built {
            house(w, d, r, h);
        }
        let shop = plot(w, &t, -18.0, 26.0, 36.0, 22.0);
        // The chandler's striped awning, on the water side.
        let awn_y = if dir < 0.0 {
            shop.bottom()
        } else {
            shop.y - 5.0
        };
        for s in 0..9 {
            let c = if s % 2 == 0 { WATER2 } else { CLOTH2 };
            d.rect(Rect::new(shop.x + s as f32 * 4.0, awn_y, 4.0, 5.0), c)
                .tag("chandler", id);
        }
        // The quay: dressed stone along the bank.
        let mut x = t.x - QUAY;
        while x < t.x + QUAY {
            let (b, _) = bank(w, &t, x);
            let y0 = if dir < 0.0 { b - 10.0 } else { b };
            d.rect(Rect::new(x.floor(), y0.floor(), 4.0, 10.0), STONE2)
                .tag("quay", id);
            let edge = if dir < 0.0 { y0 + 9.0 } else { y0 };
            d.rect(Rect::new(x.floor(), edge.floor(), 4.0, 1.0), STONE3)
                .tag("quay", id);
            if ((x - t.x + QUAY) as i32) % 16 == 0 {
                d.rect(Rect::new(x.floor(), y0.floor(), 1.0, 10.0), STONE1)
                    .tag("quay", id);
            }
            x += 4.0;
        }
        // Two jetties out into the water, posts at their ends.
        for along in [-74.0, 70.0] {
            let p = ground(w, &t, along, 0.0);
            let len = towns::JETTY;
            let y = if dir < 0.0 { p.y } else { p.y - len };
            let r = Rect::new(p.x.floor() - 6.0, y.floor(), 12.0, len);
            d.rect(Rect::new(r.x + 2.0, r.y + 2.0, r.w, r.h), INK)
                .blend(Blend::Darker)
                .tag("town_jetty", id);
            d.rect(r, WOOD1).tag("town_jetty", id);
            let mut yy = r.y + 1.0;
            while yy < r.bottom() - 1.0 {
                d.rect(Rect::new(r.x + 1.0, yy, r.w - 2.0, 2.0), WOOD3)
                    .tag("town_jetty", id);
                yy += 3.0;
            }
            let tip = if dir < 0.0 {
                r.bottom() - 1.0
            } else {
                r.y + 1.0
            };
            for px in [r.x, r.right() - 1.0] {
                d.circle(vec2(px, tip), 2.0, WOOD0).tag("town_jetty", id);
            }
        }
        // Stalls on the quay with crates of what the town wants.
        for (k, along) in [-104.0f32, 62.0].into_iter().enumerate() {
            let g = t.wants[k];
            let r = plot(w, &t, along, 11.0, 20.0, 9.0);
            let (dark, light) = if k == 0 {
                (ROOF1, ROOF3)
            } else {
                (LEAF2, LEAF4)
            };
            d.rect(Rect::new(r.x + 2.0, r.y + 2.0, r.w, r.h), INK)
                .blend(Blend::Darker)
                .tag("stall", id * 4 + k as u32);
            for s in 0..5 {
                let c = if s % 2 == 0 { dark } else { light };
                d.rect(Rect::new(r.x + s as f32 * 4.0, r.y, 4.0, r.h), c)
                    .tag("stall", id * 4 + k as u32);
            }
            for c in 0..3 {
                let cr = Rect::new(r.right() + 2.0 + c as f32 * 6.0, r.y + 2.0, 5.0, 5.0);
                d.rect(cr, WOOD1).tag("crate", id * 4 + k as u32);
                d.rect(Rect::new(cr.x + 1.0, cr.y + 1.0, 3.0, 3.0), good_color(g))
                    .tag("crate", id * 4 + k as u32);
            }
        }
        // The town's name on a board by the water.
        let name = t.name.to_uppercase();
        let wide = 8.0 * name.len() as f32 + 6.0;
        let board = plot(w, &t, -wide * 0.5, 13.0, wide, 11.0);
        d.rect(Rect::new(board.x + 2.0, board.y + 2.0, wide, 11.0), INK)
            .blend(Blend::Darker)
            .tag("town_sign", id);
        d.rect(board, WOOD0).tag("town_sign", id);
        d.rect_outline(board, WOOD2).tag("town_sign", id);
        d.text(vec2(board.x + 3.0, board.y + 2.0), name, FIRE2)
            .tag("town_sign", id);
        // Townsfolk on the quay, waving as the boat comes alongside.
        let close = (w.boat.center().x - t.x).abs() < 260.0;
        for k in 0..5u32 {
            let h = hash(hash(w.river.seed ^ 0x70F, t.n), k);
            let along = -96.0 + k as f32 * 44.0 + (h % 14) as f32;
            let p = fl(ground(w, &t, along, 4.0));
            let wave =
                (close && k % 2 == 0).then_some((w.tick / 12 + u64::from(k)).is_multiple_of(2));
            crate::wildlife::person(d, p, hash(h, 3), wave, -dir, "townsfolk", id * 8 + k);
        }
        // Lamp posts along the quay.
        for (k, along) in lamp_spots().into_iter().enumerate() {
            let p = fl(ground(w, &t, along, 7.0));
            d.rect(Rect::new(p.x, p.y - 6.0, 1.0, 6.0), STONE0)
                .tag("town_lamp", id * 4 + k as u32);
            let lit = if w.night() { FIRE2 } else { STONE1 };
            d.rect(Rect::new(p.x - 1.0, p.y - 8.0, 3.0, 3.0), lit)
                .tag("town_lamp", id * 4 + k as u32);
        }
    }
}

/// The town's houses, two rows back from the quay, and the chandler's in the
/// middle, each with its number.
fn houses(w: &World, t: &Town) -> Vec<(Rect, u32)> {
    let mut out = Vec::new();
    for row in 0..2u32 {
        let mut along = -QUAY + 4.0;
        let mut k = 0u32;
        while along < QUAY - 16.0 {
            let h = hash(hash(w.river.seed ^ 0x707, t.n), row * 32 + k);
            let wide = 18.0 + (h % 14) as f32;
            let deep = 17.0 + ((h >> 8) % 7) as f32;
            let mid = along + wide * 0.5;
            if !(row == 0 && mid.abs() < 22.0) {
                let away = 26.0 + row as f32 * 32.0 + ((h >> 12) % 5) as f32;
                out.push((plot(w, t, along, away, wide, deep), h));
            }
            along += wide + 4.0 + ((h >> 16) % 6) as f32;
            k += 1;
        }
    }
    out.push((plot(w, t, -18.0, 26.0, 36.0, 22.0), 33));
    out
}

/// The lit windows of the towns, over the dark.
pub fn glow(w: &World, d: &mut DrawList) {
    for t in near(w) {
        for (r, h) in houses(w, &t) {
            house_glow(w, d, r, h);
        }
    }
}

fn lamp_spots() -> [f32; 3] {
    [-62.0, 56.0, 108.0]
}

/// The town's lamps and windows after dark.
pub fn lights(w: &World, d: &mut DrawList) {
    for t in near(w) {
        for (k, along) in lamp_spots().into_iter().enumerate() {
            let p = ground(w, &t, along, 7.0) - vec2(0.0, 7.0);
            d.light(p, 40.0, Color::rgb(255, 210, 140))
                .bands(4)
                .dither()
                .tag("town_lamp_light", t.n * 4 + k as u32);
        }
        for (r, h) in houses(w, &t) {
            house_light(w, d, r, h);
        }
        let shop = plot(w, &t, -18.0, 26.0, 36.0, 22.0);
        d.light(shop.center(), 34.0, Color::rgb(255, 190, 120))
            .bands(4)
            .dither()
            .tag("chandler_light", t.n);
    }
}

/// A box of fireworks going up from the deck: rockets climb from the boat,
/// burst in rings over the water and fall fading.
pub fn show(w: &World, d: &mut DrawList) {
    let Some(at) = w.purse.show else {
        return;
    };
    const LIFE: u64 = 90;
    const RISE: u64 = 22;
    let colors = [
        Color::rgb(255, 120, 110),
        Color::rgb(255, 220, 110),
        Color::rgb(120, 220, 255),
        Color::rgb(160, 255, 140),
        Color::rgb(235, 150, 255),
    ];
    let hull = w.boat.hull_rect();
    let age_all = w.tick.saturating_sub(at);
    for k in 0..3u32 {
        let beat = age_all + u64::from(k) * 31;
        let round = (beat / LIFE) as u32;
        let age = beat % LIFE;
        // The last rounds go up only once the show has room to finish them.
        if age_all + LIFE - age > towns::SHOW || beat < LIFE / 2 {
            continue;
        }
        let h = hash(hash(at as u32, k), round);
        let base = vec2(
            hull.x + 8.0 + (h % 1000) as f32 / 1000.0 * (hull.w - 16.0).max(1.0),
            hull.center().y,
        );
        let top = base
            + vec2(
                ((h >> 10) % 40) as f32 - 20.0,
                -60.0 - ((h >> 16) % 50) as f32,
            );
        let color = colors[((h >> 4) % 5) as usize];
        let id = k * 4096 + round;
        if age < RISE {
            let p = base + (top - base) * (age as f32 / RISE as f32);
            d.rect(
                Rect::new(p.x.floor(), p.y.floor(), 1.0, 2.0),
                Color::rgb(255, 240, 200),
            )
            .blend(Blend::Add)
            .tag("deck_firework", id);
            continue;
        }
        let k2 = (age - RISE) as f32 / (LIFE - RISE) as f32;
        let r = 5.0 + 26.0 * (1.0 - (1.0 - k2) * (1.0 - k2));
        let fall = 12.0 * k2 * k2;
        let a = (255.0 * (1.0 - k2 * k2)) as u8;
        let spark = Color::rgba(color.r, color.g, color.b, a);
        let inner = Color::rgba(255, 245, 220, a / 2);
        for s in 0..16u32 {
            let (sn, cs) = trig::sin_cos(s as f32 / 16.0 * core::f32::consts::TAU);
            let p = top + vec2(cs * r, sn * r + fall);
            d.rect(Rect::new(p.x.floor(), p.y.floor(), 2.0, 2.0), spark)
                .tag("deck_firework", id);
            if s % 2 == 0 {
                let q = top + vec2(cs * r * 0.6, sn * r * 0.6 + fall);
                d.rect(Rect::new(q.x.floor(), q.y.floor(), 1.0, 1.0), inner)
                    .blend(Blend::Add)
                    .tag("deck_firework", id);
            }
        }
        if age < RISE + 12 {
            let glow = Color::rgba(color.r, color.g, color.b, 70);
            d.circle(top, 16.0 - (age - RISE) as f32, glow)
                .blend(Blend::Add)
                .tag("deck_firework", id);
        }
    }
}

/// The coins rising from the boat after a sale, or a toll paid.
pub fn pops(w: &World, d: &mut DrawList) {
    for (n, p) in w.purse.pops.iter().enumerate() {
        if p.age % 8 > 5 && p.age > 60 {
            continue;
        }
        let at = fl(p.pos);
        let (sign, color) = if p.paid { ('-', SNOW2) } else { ('+', FIRE2) };
        let text = format!("{sign}{}", p.amount);
        d.text(at + vec2(1.0, 1.0), text.clone(), INK)
            .tag("coin_pop", n as u32);
        d.text(at, text.clone(), color).tag("coin_pop", n as u32);
        coin(
            d,
            at + vec2(8.0 * text.len() as f32 + 1.0, 0.0),
            "coin_pop",
            n as u32,
        );
    }
}

/// A coin, 7 pixels across, at its top left.
pub fn coin(d: &mut DrawList, at: Vec2, tag: &'static str, id: u32) {
    d.circle(at + vec2(3.5, 3.5), 3.0, FIELD1).tag(tag, id);
    d.circle(at + vec2(3.0, 3.0), 2.0, FIRE2).tag(tag, id);
    d.rect(Rect::new(at.x + 3.0, at.y + 2.0, 1.0, 3.0), FIELD1)
        .tag(tag, id);
}

/// The coins in the stores bar, after the goods.
pub fn hud(w: &World, d: &mut DrawList, x: f32) {
    coin(d, vec2(x, 14.0), "hud_coins", 0);
    d.text(vec2(x + 10.0, 14.0), format!("{}", w.purse.coins), FIRE2)
        .tag("hud_coins", 0);
}

pub const WIDE: f32 = 440.0;
pub const TALL: f32 = 242.0;

pub fn panel() -> Rect {
    Rect::new(
        ((VIEW_W - WIDE) * 0.5).floor(),
        ((VIEW_H - TALL) * 0.5).floor(),
        WIDE,
        TALL,
    )
}

/// The rows on the town page: the chandler's three looks, the shipwright's
/// two fittings and plans, the cookshop's supper and recipe, and the fireworks.
pub const ROWS: usize = 9;

/// The row of ware `i` on the town page: a tap on it buys.
pub fn row_rect(i: usize) -> Rect {
    let p = panel();
    Rect::new(p.x + 8.0, p.y + 60.0 + i as f32 * 18.0, p.w - 16.0, 17.0)
}

/// The town the page is about: the one at the quay, or the next one.
fn shown(w: &World) -> (Town, bool) {
    match towns::here(w) {
        Some(t) => (t, true),
        None => (towns::ahead(w.river.seed, w.boat.center().x), false),
    }
}

/// What a ware's row is called.
fn ware_name(w: &World, ware: Ware) -> String {
    match ware {
        Ware::Look(l) => l.name().to_uppercase(),
        Ware::Fit(f) => {
            let g = w.purse.grade(f);
            if g >= towns::TOP_GRADE {
                f.name(g).to_uppercase()
            } else {
                format!("{} ({} OF 3)", f.name(g + 1).to_uppercase(), g + 1)
            }
        }
        Ware::Supper => format!("SUPPER FOR THE CREW OF {}", w.crew.len().max(1)),
        Ware::Recipe(d) => format!("THE RECIPE FOR {}", d.name().to_uppercase()),
        Ware::Plans(r) => format!("PLANS OF A {}", r.name().to_uppercase()),
        Ware::Fireworks => match w.purse.boxes {
            0 => "A BOX OF FIREWORKS".to_string(),
            n => format!("A BOX OF FIREWORKS ({n} WAITING)"),
        },
    }
}

/// What a ware does, for the foot of the page.
fn ware_does(ware: Ware) -> String {
    match ware {
        Ware::Look(_) => "A LOOK FOR THE BOAT".to_string(),
        Ware::Fit(f) => f.does().to_uppercase(),
        Ware::Supper => "FOOD, DRINK AND A REST ALL ROUND".to_string(),
        Ware::Fireworks => "FROM THE DECK, THE NEXT FINE NIGHT".to_string(),
        Ware::Plans(r) => match r {
            crate::boat::Room::Coop => "TWO EGGS EVERY MORNING",
            crate::boat::Room::Shelf => "THEY LEARN FROM READING",
            crate::boat::Room::Tub => "A SOAK TO REST THEM",
            _ => "THE DAYS TIRE THEM LESS",
        }
        .to_string(),
        Ware::Recipe(d) => d.perk().map_or("A GOOD FILLER".to_string(), |p| {
            format!("THEY {}", p.does().to_uppercase())
        }),
    }
}

/// What a ware's row says on its right: its price, or why it is not for sale.
fn tag_of(w: &World, t: &Town, ware: Ware) -> (String, Color) {
    if let Ware::Look(l) = ware
        && w.purse.has(l)
    {
        if l.is_paint() && w.purse.paint() != Some(l) {
            return ("PAINT AGAIN, FREE".to_string(), FIELD3);
        }
        return ("ON THE BOAT".to_string(), STONE3);
    }
    if towns::sold_out(w, t, ware) {
        let why = match ware {
            Ware::Fit(_) => "FULLY FITTED",
            Ware::Supper => "HAD HERE",
            Ware::Recipe(_) => "KNOWN",
            Ware::Plans(_) => "IN THE BAR",
            Ware::Fireworks if w.purse.boxes >= towns::BOXES_MOST => "TWO WAITING",
            _ => "BOUGHT HERE",
        };
        return (why.to_string(), STONE3);
    }
    let price = towns::ware_price(w, ware).unwrap_or(0);
    let color = if w.purse.coins >= price {
        FIRE2
    } else {
        STONE2
    };
    (format!("{price} COINS"), color)
}

/// The town's page of the book.
pub fn page(w: &World, d: &mut DrawList, head: impl Fn(&mut DrawList, Rect)) {
    let p = panel();
    d.rect(p, BOOK).tag("journal", 0);
    d.rect_outline(p, WOOD3).tag("journal", 0);
    head(d, p);
    let (t, at_quay) = shown(w);
    let title = if at_quay {
        format!("{} QUAY", t.name.to_uppercase())
    } else {
        let miles = ((t.x - w.boat.center().x) / crate::river::MILE).max(0.0);
        format!("NEXT TOWN: {}, {:.1} MI", t.name.to_uppercase(), miles)
    };
    d.text(
        vec2(p.x + 8.0, p.y + 20.0),
        title,
        if at_quay { FIRE2 } else { WHITE },
    )
    .tag("town_title", 0);
    let purse = format!("{} COINS", w.purse.coins);
    let px = p.right() - 8.0 - 8.0 * purse.len() as f32;
    coin(d, vec2(px - 10.0, p.y + 20.0), "town_coins", 0);
    d.text(vec2(px, p.y + 20.0), purse, FIRE2)
        .tag("town_coins", 0);
    // What it pays for one of each good, the goods it wants picked out.
    d.text(vec2(p.x + 8.0, p.y + 34.0), "PAYS FOR ONE", STONE3)
        .tag("town_prices", 0);
    let mut x = p.x + 8.0 + 8.0 * 13.0;
    for g in Good::ALL {
        good_icon(d, vec2(x, p.y + 34.0), g);
        let wanted = t.wants(g);
        d.text(
            vec2(x + 10.0, p.y + 34.0),
            format!("{}", t.pays(g)),
            if wanted { FIRE2 } else { STONE3 },
        )
        .tag(
            "town_price",
            Good::ALL.iter().position(|&o| o == g).unwrap_or(0) as u32,
        );
        x += 52.0;
    }
    let wants = format!(
        "THREE TIMES THE GOING RATE FOR {}.",
        t.wants_words().to_uppercase()
    );
    d.text(vec2(p.x + 8.0, p.y + 46.0), wants, FIELD3)
        .tag("town_wants", 0);
    // The chandler's looks, the shipwright's fittings, the cookshop.
    let wares = t.wares();
    let pick = usize::from(w.purse.pick) % ROWS;
    for (i, &ware) in wares.iter().enumerate() {
        let r = row_rect(i);
        let on = i == pick;
        if on {
            d.rect(r, INK).tag("shop_row", i as u32);
            d.rect_outline(r, if at_quay { FIRE2 } else { WOOD3 })
                .tag("shop_row", i as u32);
        }
        ware_icon(d, vec2(r.x + 6.0, r.y + 2.0), ware, i as u32);
        d.text(
            vec2(r.x + 26.0, r.y + 5.0),
            ware_name(w, ware),
            if on { WHITE } else { STONE3 },
        )
        .tag("shop_row", i as u32);
        let (tag, color) = tag_of(w, &t, ware);
        d.text(
            vec2(r.right() - 6.0 - 8.0 * tag.len() as f32, r.y + 5.0),
            tag,
            color,
        )
        .tag("shop_price", i as u32);
    }
    let does = ware_does(wares[pick]);
    let foot = if at_quay {
        format!("{does}. {{a}} OR A TAP BUYS.")
    } else {
        format!("{does}. SOLD AT THE QUAY.")
    };
    d.text(vec2(p.x + 8.0, p.bottom() - 13.0), foot, STONE3)
        .tag("town_foot", 0);
}

/// A small picture of a ware for its row, 14 pixels across.
fn ware_icon(d: &mut DrawList, at: Vec2, ware: Ware, id: u32) {
    let tag = "look_icon";
    match ware {
        Ware::Look(l) => look_icon(d, at, l, id),
        Ware::Fit(Fitting::Tackle) => {
            d.line(at + vec2(1.0, 12.0), at + vec2(12.0, 1.0), WOOD3)
                .tag(tag, id);
            d.line(at + vec2(12.0, 1.0), at + vec2(12.0, 9.0), STONE3)
                .tag(tag, id);
            d.rect(Rect::new(at.x + 11.0, at.y + 9.0, 3.0, 3.0), ROOF2)
                .tag(tag, id);
            d.rect(Rect::new(at.x + 3.0, at.y + 8.0, 3.0, 3.0), STONE1)
                .tag(tag, id);
        }
        Ware::Fit(Fitting::Ropes) => {
            d.circle(at + vec2(6.0, 7.0), 5.0, WOOD2).tag(tag, id);
            d.circle(at + vec2(6.0, 7.0), 3.0, CLOTH1).tag(tag, id);
            d.circle(at + vec2(6.0, 7.0), 1.0, WOOD2).tag(tag, id);
            d.line(at + vec2(10.0, 9.0), at + vec2(13.0, 13.0), STONE3)
                .tag(tag, id);
        }
        Ware::Fit(Fitting::Copper) => {
            d.rect(Rect::new(at.x + 1.0, at.y + 3.0, 12.0, 9.0), FIRE0)
                .tag(tag, id);
            d.rect(Rect::new(at.x + 2.0, at.y + 4.0, 10.0, 2.0), FIRE1)
                .tag(tag, id);
            for k in 0..3 {
                d.rect(
                    Rect::new(at.x + 3.0 + k as f32 * 4.0, at.y + 9.0, 1.0, 1.0),
                    WOOD0,
                )
                .tag(tag, id);
            }
        }
        Ware::Fit(Fitting::Canvas) => {
            d.rect(Rect::new(at.x, at.y + 2.0, 14.0, 4.0), CLOTH2)
                .tag(tag, id);
            d.rect(Rect::new(at.x, at.y + 5.0, 14.0, 1.0), CLOTH0)
                .tag(tag, id);
            d.rect(Rect::new(at.x + 6.0, at.y + 7.0, 2.0, 3.0), WATER4)
                .tag(tag, id);
            d.rect(Rect::new(at.x + 3.0, at.y + 10.0, 8.0, 4.0), WOOD2)
                .tag(tag, id);
        }
        Ware::Supper => {
            d.ellipse(at + vec2(7.0, 9.0), 6.0, 3.0, WOOD3).tag(tag, id);
            d.ellipse(at + vec2(7.0, 8.0), 5.0, 2.0, WOOD4).tag(tag, id);
            for k in 0..3 {
                d.rect(
                    Rect::new(at.x + 4.0 + k as f32 * 3.0, at.y + 7.0, 1.0, 1.0),
                    WOOD1,
                )
                .tag(tag, id);
            }
            d.line(at + vec2(5.0, 4.0), at + vec2(6.0, 1.0), STONE3)
                .tag(tag, id);
            d.line(at + vec2(9.0, 4.0), at + vec2(8.0, 1.0), STONE3)
                .tag(tag, id);
        }
        Ware::Plans(r) => {
            // The piece itself, on a blue print.
            d.rect(Rect::new(at.x - 1.0, at.y - 1.0, 16.0, 16.0), WATER1)
                .tag(tag, id);
            let name = match r {
                crate::boat::Room::Coop => "coop",
                crate::boat::Room::Shelf => "shelf",
                crate::boat::Room::Tub => "tub",
                _ => "flowerbox",
            };
            d.sprite(name, at - vec2(1.0, 1.0)).tag(tag, id);
        }
        Ware::Recipe(it) => {
            // A card with the dish on it.
            d.rect(Rect::new(at.x + 1.0, at.y, 12.0, 14.0), CLOTH2)
                .tag(tag, id);
            d.rect(Rect::new(at.x + 1.0, at.y + 13.0, 12.0, 1.0), CLOTH0)
                .tag(tag, id);
            crate::cooking_draw::dish(d, at + vec2(2.0, 0.0), it, tag, id);
            for y in [10.0, 12.0] {
                d.rect(Rect::new(at.x + 3.0, at.y + y, 8.0, 1.0), STONE2)
                    .tag(tag, id);
            }
        }
        Ware::Fireworks => {
            d.line(at + vec2(4.0, 13.0), at + vec2(7.0, 6.0), WOOD2)
                .tag(tag, id);
            d.rect(Rect::new(at.x + 6.0, at.y + 3.0, 3.0, 5.0), ROOF2)
                .tag(tag, id);
            for (dx, dy) in [(2.0, 1.0), (12.0, 2.0), (11.0, 8.0), (1.0, 6.0)] {
                d.rect(Rect::new(at.x + dx, at.y + dy, 1.0, 1.0), FIRE2)
                    .tag(tag, id);
            }
        }
    }
}

/// A small picture of a look for its row, 14 pixels across.
fn look_icon(d: &mut DrawList, at: Vec2, l: Look, id: u32) {
    let tag = "look_icon";
    match l {
        Look::Bell => {
            d.rect(Rect::new(at.x + 6.0, at.y, 2.0, 2.0), FIELD1)
                .tag(tag, id);
            d.rect(Rect::new(at.x + 4.0, at.y + 2.0, 6.0, 6.0), FIELD2)
                .tag(tag, id);
            d.rect(Rect::new(at.x + 3.0, at.y + 8.0, 8.0, 2.0), FIELD1)
                .tag(tag, id);
            d.rect(Rect::new(at.x + 5.0, at.y + 3.0, 1.0, 3.0), FIRE2)
                .tag(tag, id);
        }
        Look::Vane => {
            d.rect(Rect::new(at.x + 7.0, at.y + 2.0, 1.0, 10.0), STONE0)
                .tag(tag, id);
            d.rect(Rect::new(at.x + 1.0, at.y + 3.0, 12.0, 1.0), STONE0)
                .tag(tag, id);
            d.rect(Rect::new(at.x + 10.0, at.y + 2.0, 3.0, 3.0), FIELD2)
                .tag(tag, id);
            d.rect(Rect::new(at.x + 1.0, at.y + 1.0, 1.0, 5.0), FIELD2)
                .tag(tag, id);
        }
        Look::Lanterns => {
            for k in 0..3 {
                let c = [ROOF3, FIRE2, CLOTH2][k];
                d.rect(Rect::new(at.x + k as f32 * 5.0, at.y + 3.0, 4.0, 5.0), c)
                    .tag(tag, id);
            }
            d.rect(Rect::new(at.x, at.y + 2.0, 14.0, 1.0), WOOD1)
                .tag(tag, id);
        }
        Look::Swan => {
            d.ellipse(at + vec2(5.0, 8.0), 5.0, 3.0, WHITE).tag(tag, id);
            d.line(at + vec2(8.0, 7.0), at + vec2(9.0, 2.0), WHITE)
                .tag(tag, id);
            d.rect(Rect::new(at.x + 9.0, at.y + 1.0, 2.0, 2.0), WHITE)
                .tag(tag, id);
            d.rect(Rect::new(at.x + 11.0, at.y + 2.0, 2.0, 1.0), FIRE1)
                .tag(tag, id);
        }
        _ => {
            let (dark, light) = crate::boat_draw::paint_colors(l);
            d.rect(Rect::new(at.x + 2.0, at.y + 4.0, 10.0, 8.0), dark)
                .tag(tag, id);
            d.rect(Rect::new(at.x + 3.0, at.y + 5.0, 8.0, 3.0), light)
                .tag(tag, id);
            d.rect(Rect::new(at.x + 6.0, at.y, 2.0, 4.0), WOOD1)
                .tag(tag, id);
        }
    }
}

/// Up and down, {a} and taps on the town page. Returns whether it used the press.
pub fn shop_input(w: &mut World, input: &Input, pressed: &Input, events: &mut Vec<Event>) -> bool {
    let (t, at_quay) = shown(w);
    let rows = ROWS as u8;
    if pressed.up {
        w.purse.pick = (w.purse.pick % rows + rows - 1) % rows;
        return true;
    }
    if pressed.down {
        w.purse.pick = (w.purse.pick % rows + 1) % rows;
        return true;
    }
    let tapped = if pressed.mouse_left {
        World::screen_pointer(input).and_then(|p| (0..ROWS).find(|&i| row_rect(i).contains(p)))
    } else {
        None
    };
    if let Some(i) = tapped {
        w.purse.pick = i as u8;
    }
    if tapped.is_none() && !pressed.a {
        return false;
    }
    if !at_quay {
        // Only a press of {a} or a tap on a row lands here: neither shuts the book.
        return true;
    }
    let ware = t.wares()[usize::from(w.purse.pick) % ROWS];
    let price = towns::ware_price(w, ware).unwrap_or(0);
    match towns::buy_ware(w, ware, events) {
        Ok(()) => {}
        Err(towns::NoSale::Short) => w.say(format!(
            "That is {price} coins; there are {} in the purse.",
            w.purse.coins
        )),
        Err(towns::NoSale::Owned) => w.say(match ware {
            Ware::Look(l) => format!("The {} is on the boat already.", l.name()),
            Ware::Fit(f) => format!("The boat has the best of the shipwright's {}.", fit_word(f)),
            Ware::Supper => "The crew have had their supper from this town.".to_string(),
            Ware::Fireworks if w.purse.boxes >= towns::BOXES_MOST => {
                "Two boxes of fireworks wait already.".to_string()
            }
            Ware::Fireworks => "This town's fireworks are bought.".to_string(),
            Ware::Recipe(d) => format!("The crew know how to make {} already.", d.name()),
            Ware::Plans(r) => format!(
                "The plans of a {} are aboard already.",
                r.name().to_lowercase()
            ),
        }),
        Err(_) => {}
    }
    true
}

fn fit_word(f: Fitting) -> &'static str {
    match f {
        Fitting::Tackle => "tackle",
        Fitting::Ropes => "hook ropes",
        Fitting::Copper => "copper",
        Fitting::Canvas => "rain catchers",
    }
}
