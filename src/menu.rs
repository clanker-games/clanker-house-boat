//! The menu Esc opens (the engine's A201), as the owner picked it on
//! 2026-12-31: the houseboat from the side, cut open, a floor for each row and
//! the lamp lit on the one chosen, and the log's page on the landing beside it.
//! What of the frame under it is words, the bars along the top and the panels
//! and buttons at the lower right, is behind the bar, the landing and the
//! water.

use engine::prelude::*;

use crate::colors::*;
use crate::river::{hash, unit};
use crate::stores::{self, Good};
use crate::{VIEW_H, VIEW_W, World, draw};

/// The cabin: its rooms, from the eaves down to the deck.
const CABIN: Rect = Rect::new(84.0, 82.0, 306.0, 200.0);
/// The height of a floor's beam, and of a floor with room for its whole lamp.
const BEAM: f32 = 4.0;
const TALL: f32 = 32.0;
/// The top of the roof, and of the water.
const RIDGE: f32 = 40.0;
const WATER: f32 = 316.0;

/// The log's page, and its head.
pub const LOG: Rect = Rect::new(424.0, 96.0, 214.0, 178.0);
const LOG_HEAD: f32 = 20.0;
/// The landing it stands on, down to the water.
const LANDING: Rect = Rect::new(416.0, 274.0, 224.0, 44.0);

/// The log's ground, a deeper ink than the river's.
const PAGE: Color = Color::hex(0x1c2438);

/// The log's colors, for the title screen and the controls, and where the
/// floors are.
pub const LOOK: MenuLook = MenuLook {
    font: MenuFont::Pixel,
    back: 0x1c2438,
    row: 0x2a3550,
    chosen: 0x6a3d20,
    edge: 0xbf7d36,
    ink: 0xf2efe6,
    dim: 0xc3cad3,
    warn: 0xffd77a,
    rows: Some(MenuRows { at: (84.0, 82.0), wide: 306.0, pitch: 40.0, gap: 0.0, foot: 282.0 }),
};

/// What the log says: how far, the day, who is aboard, and the wood and the
/// food against the room for them.
pub fn log(w: &World) -> [(&'static str, String); 5] {
    let caps = stores::caps(&w.boat);
    let good = |g: Good| format!("{}/{}", w.stores.get(g), caps.get(g));
    [
        ("MILE", format!("{:.1}", w.mile())),
        ("DAY", w.clock().0.to_string()),
        ("CREW", w.crew.len().to_string()),
        ("WOOD", good(Good::Wood)),
        ("FOOD", good(Good::Food)),
    ]
}

fn block(d: &mut DrawList, x: f32, y: f32, w: f32, h: f32, color: Color) {
    if w > 0.0 && h > 0.0 {
        d.rect(Rect::new(x, y, w, h), color);
    }
}

/// A shape with level edges at `top` and `foot`, each its left, its right and
/// its y, filled a row of pixels at a time.
fn slab(d: &mut DrawList, top: (f32, f32, f32), foot: (f32, f32, f32), color: Color) {
    let high = foot.2 - top.2;
    for row in 0..high as i32 {
        let along = row as f32 / (high - 1.0).max(1.0);
        let left = (top.0 + (foot.0 - top.0) * along).round();
        let right = (top.1 + (foot.1 - top.1) * along).round();
        block(d, left, top.2 + row as f32, right - left, 1.0, color);
    }
}

/// The bar across the top, over the frame's own: empty, with the HUD's rail,
/// and lower while a lesson's line is under it.
fn bar(w: &World, d: &mut DrawList) {
    let lesson = w.lessons.line(crate::lessons::LESSONS).is_some() && !w.watching();
    let foot = if lesson { 36.0 } else { 25.0 };
    block(d, 0.0, 0.0, VIEW_W, foot - 2.0, INK);
    block(d, 0.0, foot - 2.0, VIEW_W, 1.0, WOOD2);
    block(d, 0.0, foot - 1.0, VIEW_W, 1.0, WOOD0);
}

fn water(d: &mut DrawList) {
    block(d, 0.0, WATER, VIEW_W, VIEW_H - WATER, WATER1);
    block(d, 0.0, WATER, VIEW_W, 2.0, FOAM);
    for wave in 0..70 {
        let h = hash(wave, 41);
        let x = (unit(h) * VIEW_W).floor();
        let y = WATER + 5.0 + (unit(hash(h, 3)) * (VIEW_H - WATER - 6.0)).floor();
        let long = 6.0 + (unit(hash(h, 5)) * 20.0).floor();
        block(d, x, y, long, 1.0, if wave % 3 == 0 { WATER3 } else { WATER2 });
    }
}

/// The roof with its chimney and the smoke, and the menu's title on a board.
fn roof(title: &str, d: &mut DrawList) {
    let (left, right, eaves) = (CABIN.x, CABIN.right(), CABIN.y);
    let flue = right - 70.0;
    for (x, y, r) in [(12.0, 8.0, 6.0), (21.0, -2.0, 8.0), (34.0, -10.0, 10.0)] {
        d.circle(vec2(flue + x, y), r, STONE3.with_alpha(150));
    }
    slab(d, (left + 22.0, right - 22.0, RIDGE), (left - 20.0, right + 20.0, eaves), INK);
    slab(d, (left + 23.0, right - 23.0, RIDGE + 2.0), (left - 15.0, right + 15.0, eaves - 1.0), ROOF1);
    for course in 0..5 {
        let down = course as f32 * 8.0;
        block(d, left + 18.0 - down, 48.0 + down, right - left - 36.0 + down * 2.0, 1.0, ROOF0);
    }
    for tile in 0..60 {
        let h = hash(tile, 17);
        let row = (unit(hash(h, 3)) * 33.0).floor();
        let (from, to) = (left + 14.0 - row * 0.8, right - 20.0 + row * 0.8);
        let x = (from + unit(h) * (to - from)).floor();
        block(d, x, 44.0 + row, 6.0, 1.0, ROOF2);
    }
    block(d, flue, 18.0, 22.0, 34.0, INK);
    block(d, flue + 2.0, 20.0, 18.0, 32.0, STONE2);
    block(d, flue + 2.0, 20.0, 5.0, 32.0, STONE3);
    block(d, flue - 2.0, 16.0, 26.0, 5.0, INK);
    block(d, flue - 1.0, 17.0, 24.0, 3.0, STONE1);

    let scale = if title.len() > 10 { 1 } else { 2 };
    let wide = (title.len() as f32 * 8.0 - 1.0) * scale as f32;
    let sign = Rect::new(left + 44.0, 50.0, wide + 18.0, 26.0);
    block(d, sign.x, sign.y, sign.w, sign.h, INK);
    block(d, sign.x + 2.0, sign.y + 2.0, sign.w - 4.0, sign.h - 4.0, WOOD3);
    block(d, sign.x + 2.0, sign.y + 2.0, sign.w - 4.0, 1.0, WOOD4);
    let y = if scale == 2 { sign.y + 6.0 } else { sign.y + 10.0 };
    d.text_scaled(vec2(sign.x + 9.0, y), title, scale, INK);
}

/// A room's planks between the cabin's two walls, and the beam under it.
fn room(d: &mut DrawList, y: f32, h: f32, lit: bool) {
    let (x, w) = (CABIN.x, CABIN.w);
    let (plank, seam) = if lit { (WOOD3, WOOD2) } else { (WOOD1, WOOD0) };
    block(d, x - 4.0, y, w + 8.0, h, INK);
    block(d, x, y, w, h - BEAM, plank);
    let mut at = 0.0;
    while at < w {
        block(d, x + at, y, 1.0, h - BEAM, seam);
        at += 14.0;
    }
    block(d, x - 4.0, y + h - BEAM, w + 8.0, BEAM, WOOD2);
    block(d, x - 4.0, y + h - BEAM, w + 8.0, 1.0, WOOD3);
}

/// A row's floor: its lamp, its words, what it is set to and its window.
fn floor(d: &mut DrawList, row: &MenuRow) {
    let [x, y, w, h] = row.at;
    let on = row.chosen;
    room(d, y, h, on);
    let high = h - BEAM;
    let cord = if h >= TALL { 5.0 } else { 3.0 };
    if on {
        block(d, x, y, w, high, FIRE2.with_alpha(56));
        slab(d, (x + 18.0, x + 23.0, y + cord), (x, x + 92.0, y + high), FIRE2.with_alpha(80));
    }
    block(d, x + 19.0, y, 2.0, cord, INK);
    let bulb = if h >= TALL { 4.0 } else { 3.0 };
    d.circle(vec2(x + 20.0, y + cord + bulb), bulb, if on { CLOTH2 } else { STONE1 });

    // The words, their capitals in the middle of the room.
    let top = y + ((high - 14.0) / 2.0).floor();
    let mut words = |at: f32, text: &str| {
        if !on {
            d.text_scaled(vec2(at + 2.0, top + 2.0), text, 2, WOOD0);
        }
        d.text_scaled(vec2(at, top), text, 2, if on { INK } else { WHITE });
    };
    words(x + 38.0, &row.words);
    if let Some(value) = &row.value {
        let value = format!("<{value}>");
        words(x + w - 42.0 - value.len() as f32 * 16.0, &value);
    }

    let tall = (high - 14.0).clamp(14.0, 22.0);
    let (left, top) = (x + w - 36.0, y + ((high - tall) / 2.0).floor() - if h >= TALL { 1.0 } else { 0.0 });
    block(d, left, top, 26.0, tall, INK);
    block(d, left + 2.0, top + 2.0, 22.0, tall - 4.0, if on { CLOTH2 } else { WATER1 });
    block(d, left + 12.0, top + 2.0, 2.0, tall - 4.0, INK);
    block(d, left + 2.0, top + (tall / 2.0).floor() - 1.0, 22.0, 2.0, INK);
}

/// A barrel on its end, its foot at `foot`.
fn barrel(d: &mut DrawList, x: f32, foot: f32) {
    block(d, x + 1.0, foot - 16.0, 11.0, 16.0, INK);
    block(d, x, foot - 13.0, 13.0, 10.0, INK);
    block(d, x + 2.0, foot - 15.0, 9.0, 14.0, WOOD2);
    block(d, x + 1.0, foot - 12.0, 11.0, 8.0, WOOD2);
    block(d, x + 3.0, foot - 15.0, 2.0, 14.0, WOOD3);
    for hoop in [12.0, 5.0] {
        block(d, x + 1.0, foot - hoop, 11.0, 1.0, STONE1);
    }
}

/// A crate, its foot at `foot`.
fn chest(d: &mut DrawList, x: f32, foot: f32) {
    block(d, x, foot - 13.0, 18.0, 13.0, INK);
    block(d, x + 1.0, foot - 12.0, 16.0, 11.0, WOOD2);
    block(d, x + 1.0, foot - 12.0, 16.0, 1.0, WOOD3);
    for board in [8.0, 5.0] {
        block(d, x + 1.0, foot - board, 16.0, 1.0, WOOD0);
    }
    for post in [2.0, 13.0] {
        block(d, x + post, foot - 11.0, 3.0, 10.0, WOOD3);
    }
}

/// The floors under the last row's, dark and with stores in them, down to the
/// deck.
fn hold(d: &mut DrawList, from: f32) {
    let (mut y, mut deck) = (from, 0);
    while CABIN.bottom() - y >= 8.0 {
        let h = (CABIN.bottom() - y).min(40.0);
        room(d, y, h, false);
        let foot = y + h - BEAM;
        if h >= 24.0 {
            let shift = CABIN.x + (deck % 2) as f32 * 47.0;
            barrel(d, shift + 24.0, foot);
            barrel(d, shift + 39.0, foot);
            chest(d, shift + 58.0, foot);
            chest(d, shift + 184.0, foot);
            barrel(d, shift + 205.0, foot);
        }
        y += h;
        deck += 1;
    }
    // Rows closer together than a floor's height can end a little short.
    block(d, CABIN.x - 4.0, y, CABIN.w + 8.0, CABIN.bottom() - y, WOOD0);
}

/// The hull under the cabin, the foam along it, and who sits on the deck.
fn hull(w: &World, d: &mut DrawList) {
    let (left, right, deck) = (CABIN.x, CABIN.right(), CABIN.bottom());
    slab(d, (left - 34.0, right + 34.0, deck), (left - 12.0, right + 12.0, deck + 38.0), INK);
    slab(d, (left - 30.0, right + 30.0, deck + 2.0), (left - 10.0, right + 10.0, deck + 36.0), WOOD1);
    for strake in 0..3 {
        let down = strake as f32;
        let (from, to) = (left - 24.0 + down * 6.0, right + 24.0 - down * 6.0);
        block(d, from, deck + 11.0 + down * 9.0, to - from, 1.0, WOOD0);
    }
    block(d, left - 30.0, deck + 2.0, right - left + 60.0, 3.0, WOOD3);
    block(d, left - 24.0, deck + 34.0, right - left + 48.0, 2.0, FOAM);
    for wave in 0..18 {
        let k = wave as f32;
        block(d, left - 30.0 + k * 20.0, deck + 37.0 + (k % 2.0) * 2.0, 12.0, 1.0, FOAM);
    }
    barrel(d, left - 25.0, deck + 1.0);
    // The boat's cat, once it has come aboard.
    if w.cat.as_ref().is_some_and(|cat| cat.land.is_none()) {
        d.sprite("cat", vec2(right + 13.0, deck - 3.0)).frame(crate::cat::SITS);
    }
}

/// The landing the log stands on.
fn landing(d: &mut DrawList) {
    let Rect { x, y, w, h } = LANDING;
    block(d, x, y, w, h, INK);
    block(d, x + 1.0, y + 1.0, w - 1.0, 3.0, WOOD3);
    block(d, x + 1.0, y + 4.0, w - 1.0, 2.0, WOOD2);
    block(d, x + 5.0, y + 8.0, w - 5.0, h - 8.0, STONE0);
    for post in 0..5 {
        let left = x + 8.0 + post as f32 * 52.0;
        block(d, left, y + 6.0, 9.0, h - 4.0, INK);
        block(d, left + 1.0, y + 6.0, 7.0, h - 5.0, WOOD1);
        block(d, left + 1.0, y + 6.0, 2.0, h - 5.0, WOOD2);
        block(d, left - 4.0, y + h - 1.0, 17.0, 1.0, FOAM);
    }
    block(d, x + 5.0, y + 20.0, w - 5.0, 5.0, INK);
    block(d, x + 5.0, y + 21.0, w - 5.0, 3.0, WOOD1);
}

/// The log's page, and at its foot what the menu says.
fn page(w: &World, menu: &MenuView, d: &mut DrawList) {
    let Rect { x, y, w: wide, h } = LOG;
    block(d, x, y, wide, h, INK);
    block(d, x + 2.0, y + 2.0, wide - 4.0, h - 4.0, PAGE);
    block(d, x + 2.0, y + 2.0, wide - 4.0, LOG_HEAD, WATER1);
    d.text(vec2(x + 10.0, y + 9.0), "THE LOG", FIRE2);
    for (line, (name, value)) in log(w).into_iter().enumerate() {
        let top = y + 32.0 + line as f32 * 26.0;
        d.text(vec2(x + 10.0, top + 4.0), name, STONE3);
        if let Some(good) = [Good::Wood, Good::Food].into_iter().find(|g| g.name().to_uppercase() == name) {
            draw::good_icon(d, vec2(x + 46.0, top + 4.0), good);
        }
        d.text_scaled(vec2(x + wide - 8.0 - value.len() as f32 * 16.0, top), value, 2, WHITE);
    }
    let Some((note, warns)) = &menu.note else { return };
    let band = Rect::new(x + 2.0, y + h - 18.0, wide - 4.0, 16.0);
    let (ground, ink) = if *warns { (FIRE2, INK) } else { (WATER1, WHITE) };
    d.rect(band, ground);
    let left = x + ((wide - note.len() as f32 * 8.0) / 2.0).floor();
    d.text(vec2(left, band.y + 5.0), note.to_uppercase(), ink);
}

pub fn draw(w: &World, menu: &MenuView, d: &mut DrawList) {
    bar(w, d);
    water(d);
    landing(d);
    page(w, menu, d);
    roof(&menu.title.to_uppercase(), d);
    for row in &menu.rows {
        floor(d, row);
    }
    hold(d, menu.rows.last().map_or(CABIN.y, |row| row.at[1] + row.at[3]));
    hull(w, d);
}
