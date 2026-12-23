//! Drawing the land, the water and what is on them. Everything here is worked
//! out from the river's seed and the camera, so none of it is kept in the state.

use engine::prelude::*;

use crate::weather::Season;

use crate::boat::Room;
use crate::build::{self, Tool};
use crate::colors::*;
use crate::flotsam::{Item, Kind};
use crate::nature_draw;
use crate::river::{REACH, Region, River, hash, hash3, index_of, unit};
use crate::stores::Good;
use crate::{VIEW_H, VIEW_W, World};

/// A point snapped to the pixel the engine draws it on: each part rounded,
/// a half going up, as the engine rounds a rect's corner. Rounding the same
/// way as the deck keeps what stands on it from shifting a pixel against it.
pub fn fl(p: Vec2) -> Vec2 {
    vec2(snap(p.x), snap(p.y))
}

/// A coordinate rounded as the engine rounds it, a half going up.
pub fn snap(v: f32) -> f32 {
    (v + 0.5).floor()
}

/// The width of a strip of water, in pixels.
const STRIP: f32 = 2.0;

/// The land's colors in a region, dark to light: the main tone is repeated so it
/// covers most of the ground.
fn land_colors(region: Region, season: Season) -> [Color; 5] {
    if season == Season::Winter {
        return match region {
            Region::Marsh => [MARSH1, SNOW0, SNOW1, SNOW1, SNOW2],
            Region::Delta => [SAND2, SNOW0, SNOW1, SNOW1, SNOW2],
            _ => [SNOW0, SNOW1, SNOW1, SNOW2, SNOW2],
        };
    }
    if season == Season::Autumn {
        return match region {
            Region::Highland | Region::Pines => [GRASS0, GRASS1, GRASS1, FIELD0, GRASS2],
            Region::Farmland | Region::Town => [GRASS1, GRASS2, GRASS2, GRASS2, FIELD1],
            Region::Marsh => [MARSH0, MARSH1, FIELD0, MARSH2, MARSH3],
            Region::Delta => [SAND1, SAND2, SAND2, SAND2, SAND3],
        };
    }
    match region {
        Region::Highland => [GRASS0, GRASS1, GRASS1, GRASS1, GRASS2],
        Region::Pines => [GRASS0, GRASS0, GRASS1, GRASS1, GRASS1],
        Region::Farmland => [GRASS1, GRASS2, GRASS2, GRASS2, GRASS3],
        Region::Town => [GRASS1, GRASS2, GRASS2, GRASS2, GRASS3],
        Region::Marsh => [MARSH0, MARSH1, MARSH1, MARSH2, MARSH2],
        Region::Delta => [SAND1, SAND2, SAND2, SAND2, SAND3],
    }
}

/// The world, in the order it stacks: land, water, rocks, the boat, trees, lights.
pub fn world(w: &World, d: &mut DrawList) {
    let cam = w.camera;
    d.clear(GRASS1);
    d.camera(cam);
    let houses = crate::country_draw::town_houses(w);
    land(w, d, &houses);
    water(w, d);
    ripples(w, d);
    rain_rings(w, d);
    nature_draw::rocks(w, d);
    shore(w, d);
    finds(w, d);
    crate::landmarks_draw::low(w, d);
    crate::towns_draw::town(w, d);
    crate::wildlife::low(w, d);
    anchor_rope(w, d);
    crate::moor::draw_low(w, d);
    crate::fares_draw::quays(w, d);
    flotsam(w, d);
    crate::ice::draw(
        &w.ice,
        Rect::new(cam.x - 20.0, cam.y - 20.0, VIEW_W + 40.0, VIEW_H + 40.0),
        d,
    );
    crate::traffic::draw(w, d);
    crate::boat_draw::boat(w, d);
    crate::fish::draw(w, d);
    crate::gull::draw(w, d);
    crate::wedding::draw(w, d);
    nature_draw::trees(w, d, &houses);
    crate::moor::draw_high(w, d);
    crate::landmarks_draw::high(w, d);
    crate::wildlife::high(w, d);
    lights(w, d, &houses);
    crate::landmarks_draw::beam(w, d);
    crate::landmarks_draw::fireworks(w, d);
    crate::towns_draw::show(w, d);
    for &(r, h) in &houses {
        crate::country_draw::house_glow(w, d, r, hash(h, 6));
    }
    crate::towns_draw::glow(w, d);
    crate::wildlife::glow(w, d);
    crate::boat_draw::lit_windows(w, d);
    crate::boat_draw::fairy_lights(w, d);
    crate::midwinter::lights(w, d);
    weather(w, d);
    // The crew's asks over the dark and the rain, so they are seen.
    crate::growth_draw::over(w, d);
    crate::wishes::draw(w, d);
    crate::friends::draw(w, d);
    crate::tales::draw(w, d);
    crate::asks::draw(w, d);
    d.camera(cam);
    hooks(w, d);
    crate::towns_draw::pops(w, d);
    if w.build.open {
        build_overlay(w, d);
    }
    if let (Some(now), Some(marker)) = (
        w.lessons.now(crate::lessons::LESSONS),
        w.lessons.marker(crate::lessons::LESSONS, w),
    ) && !w.watching()
    {
        let view = Rect::new(cam.x, cam.y, VIEW_W, crate::VIEW_H);
        marker.draw(view, now.age, &crate::lessons::STYLE, d);
    }
}

/// Rain, storm and fog over the whole view, in screen space.
fn weather(w: &World, d: &mut DrawList) {
    use crate::weather::Weather;
    let kind = w.weather();
    d.camera(Vec2::ZERO);
    let (vw, vh) = (crate::VIEW_W, crate::VIEW_H);
    match kind {
        Weather::Clear => {}
        Weather::Cloudy => {
            d.rect(Rect::new(0.0, 0.0, vw, vh), Color::rgba(200, 204, 214, 70))
                .blend(Blend::Multiply)
                .tag("sky", 0);
        }
        Weather::Rain | Weather::Storm => {
            let storm = kind == Weather::Storm;
            let shade = if storm {
                Color::rgba(150, 156, 176, 130)
            } else {
                Color::rgba(190, 196, 210, 90)
            };
            d.rect(Rect::new(0.0, 0.0, vw, vh), shade)
                .blend(Blend::Multiply)
                .tag("sky", 0);
            let t = w.tick as f32;
            if w.season() == Season::Winter {
                snow(d, t, storm);
                return;
            }
            let n = if storm { 140 } else { 70 };
            let fall = if storm { 9.0 } else { 6.0 };
            let lean = if storm { -4.0 } else { -1.5 };
            for i in 0..n {
                let h = crate::river::hash(i, 77);
                let x0 = crate::river::unit(h) * (vw + 40.0);
                let y0 = crate::river::unit(crate::river::hash(h, 3)) * vh;
                let speed = fall * (0.8 + 0.4 * crate::river::unit(crate::river::hash(h, 5)));
                let y = (y0 + t * speed) % (vh + 20.0) - 10.0;
                let x = (x0 + t * speed * lean / fall).rem_euclid(vw + 40.0) - 20.0;
                let a = fl(vec2(x, y));
                d.line(
                    a,
                    a + vec2(lean * 0.6, 5.0),
                    Color::rgba(200, 214, 236, 150),
                )
                .tag("rain", i);
            }
            // Now and then lightning: a flash, a flicker, and it fades.
            if let Some(age) = w.lightning_age() {
                let a = match age {
                    0..=1 => 150.0,
                    2..=3 => 40.0,
                    4..=5 => 110.0,
                    _ => 110.0 * (12 - age) as f32 / 6.0,
                };
                d.rect(
                    Rect::new(0.0, 0.0, vw, vh),
                    Color::rgba(235, 240, 255, a as u8),
                )
                .blend(Blend::Add)
                .tag("flash", 0);
            }
        }
        Weather::Fog => {
            // Banks of it, thick and thin, drifting by in two layers.
            let t = w.tick as f32;
            let pale = |a: u8| Color::rgba(218, 224, 228, a);
            for (k, (drift, cell, thick)) in
                [(0.05, 96, 1.0), (0.11, 56, 0.7)].into_iter().enumerate()
            {
                let at = vec2((w.camera.x * 0.6 - t * drift).floor(), 0.0);
                let shades: Vec<Color> = [52.0, 62.0, 72.0, 82.0, 92.0, 104.0, 118.0]
                    .iter()
                    .map(|a| pale((a * thick) as u8))
                    .collect();
                d.camera(at);
                d.noise(Rect::new(at.x, at.y, vw, vh), &shades, cell, 313 + k as u32)
                    .octaves(2)
                    .tag("fog", k as u32);
            }
            d.camera(Vec2::ZERO);
        }
    }
}

/// The last few happenings, bottom left, fading as they age.
pub fn log(w: &World, d: &mut DrawList) {
    if w.build.open {
        return;
    }
    d.camera(Vec2::ZERO);
    // Long lines wrap so they stay clear of the crew panel or the build button.
    let right = if w.watching() { 218.0 } else { 104.0 };
    let most = ((crate::VIEW_W - right - 10.0) / 8.0) as usize;
    let mut rows: Vec<(String, u64, bool)> = Vec::new();
    for (k, line) in w.log.iter().rev().take(3).enumerate() {
        let parts = wrap(&line.text, most);
        // A line that would be cut short is left out, not shown in part.
        if !rows.is_empty() && rows.len() + parts.len() > 3 {
            break;
        }
        for part in parts.into_iter().rev() {
            rows.push((part, line.tick, k == 0));
        }
    }
    for (k, (text, tick, newest)) in rows.into_iter().take(3).enumerate() {
        let age = w.tick.saturating_sub(tick);
        if age > 60 * 40 {
            continue;
        }
        let color = if age < 60 * 10 && newest {
            WHITE
        } else {
            STONE3
        };
        let y = crate::VIEW_H - 14.0 - 11.0 * k as f32;
        let wide = 8.0 * text.len() as f32 + 6.0;
        d.rect(Rect::new(2.0, y - 2.0, wide, 11.0), PANEL)
            .tag("log", k as u32);
        d.text(vec2(5.0, y), text, color).tag("log", k as u32);
    }
}

/// How many letters and notes from bottles the log has to page through.
pub(crate) fn to_read(w: &World) -> usize {
    w.friends.letters.len() + (w.notes as usize).min(crate::flotsam::NOTES.len())
}

/// The voyage log: how far, who is aboard, what has been passed, and the
/// notes found in bottles, latest first.
pub(crate) fn journal(w: &World, d: &mut DrawList) {
    if !w.journal {
        return;
    }
    d.camera(Vec2::ZERO);
    match w.page {
        crate::BookPage::Fish => return fish_page(w, d),
        crate::BookPage::Map => return crate::map::draw(w, d, |d, p| book_head(w, d, p)),
        crate::BookPage::Town => return crate::towns_draw::page(w, d, |d, p| book_head(w, d, p)),
        crate::BookPage::Fares => {
            return crate::fares_draw::page(w, d, |d, p| book_head(w, d, p));
        }
        crate::BookPage::Crew => {
            return crate::growth_draw::page(w, d, |d, p| book_head(w, d, p));
        }
        crate::BookPage::Cook => {
            return crate::cooking_draw::page(w, d, |d, p| book_head(w, d, p));
        }
        crate::BookPage::Boat => {
            return crate::pairs_draw::page(w, d, |d, p| book_head(w, d, p));
        }
        crate::BookPage::Log => {}
    }
    let wide = 440.0;
    let most = ((wide - 20.0) / 8.0) as usize;
    let mut lines: Vec<(String, Color)> = Vec::new();
    let (day, _) = w.clock();
    let head = format!(
        "Day {day} of the voyage, mile {:.1}, {} hauled aboard.",
        w.mile(),
        w.hauled
    );
    for part in wrap(&head, most) {
        lines.push((part, WHITE));
    }
    let names: Vec<&str> = w.crew.iter().map(|m| m.name()).collect();
    let mut aboard = format!("{} aboard: {}", names.len(), names.join(", "));
    if w.pet.is_some() {
        aboard.push_str(", and Biscuit the dog");
    }
    if w.cat.as_ref().is_some_and(|c| c.land.is_none()) {
        let name = crate::cat::name(w.river.seed);
        aboard.push_str(&format!(", and {name} the cat"));
    }
    aboard.push('.');
    if !w.fares.riders.is_empty() {
        let guests: Vec<String> = w
            .fares
            .riders
            .iter()
            .map(|r| format!("{} for {}", r.m.name(), crate::fares::town_name(w, r.to)))
            .collect();
        aboard.push_str(&format!(" Riding along: {}.", guests.join(", ")));
    }
    for part in wrap(&aboard, most) {
        lines.push((part, WHITE));
    }
    let passed = w.landmarks.next;
    let last = passed
        .checked_sub(1)
        .map(|n| crate::landmarks::at(n).0.name())
        .unwrap_or("nothing yet");
    for part in wrap(&format!("{passed} landmarks passed. Last: {last}."), most) {
        lines.push((part, WHITE));
    }
    if let Some(wed) = &w.wedding {
        let line = format!(
            "{} and {} were wed on deck on day {}.",
            wed.names.0, wed.names.1, wed.day
        );
        for part in wrap(&line, most) {
            lines.push((part, WHITE));
        }
    }
    lines.push((String::new(), WHITE));
    let reached = crate::milestones::reached(w);
    lines.push((
        format!(
            "MILESTONES  {} OF {}",
            reached.len(),
            crate::milestones::ALL.len()
        ),
        FIELD3,
    ));
    // The last few of a long list, so there is room for the letters.
    let few = 8;
    let more = reached.len().saturating_sub(few);
    let mut told = if reached.is_empty() {
        "None yet.".to_string()
    } else if more > 0 {
        format!("{}, and {more} before them.", reached[more..].join(", "))
    } else {
        format!("{}.", reached.join(", "))
    };
    if let Some(next) = crate::milestones::next(w) {
        told.push_str(&format!(" Next: {}.", next.to_lowercase()));
    }
    for part in wrap(&told, most) {
        lines.push((part, WHITE));
    }
    lines.push((String::new(), WHITE));
    let bottles = (w.notes as usize).min(crate::flotsam::NOTES.len());
    let letters = w.friends.letters.len();
    let found = to_read(w);
    lines.push((
        format!(
            "LETTERS  {letters}   NOTES FROM BOTTLES  {bottles} OF {}",
            crate::flotsam::NOTES.len()
        ),
        FIELD3,
    ));
    if found == 0 {
        lines.push((
            "None found yet. Watch the water for green glass.".into(),
            STONE3,
        ));
    }
    let room = 24usize;
    let skip = (w.journal_skip as usize).min(found.saturating_sub(1));
    let mut shown = 0;
    // Letters first, the newest on top, and then the notes.
    let mail = w.friends.letters.iter().rev().map(|l| {
        let from = l.from();
        let line = format!(
            "{from} the {}, day {}: \"{}\"",
            l.trade.name(),
            l.day,
            l.text
        );
        (line, WHITE)
    });
    let notes = crate::flotsam::NOTES[..bottles].iter().rev();
    let notes = notes.map(|n| (n.to_string(), SAND3));
    for (text, color) in mail.chain(notes).skip(skip) {
        let parts = wrap(&text, most);
        if lines.len() + parts.len() > room {
            break;
        }
        for part in parts {
            lines.push((part, color));
        }
        shown += 1;
    }
    // More notes than fit: say how to page through them.
    let more = skip > 0 || skip + shown < found;
    if more {
        lines.push((String::new(), WHITE));
    }
    let tall = 16.0 + 11.0 * lines.len() as f32 + 4.0;
    let left = ((crate::VIEW_W - wide) * 0.5).floor();
    let top = ((crate::VIEW_H - tall) * 0.5).floor();
    d.rect(Rect::new(left, top, wide, tall), BOOK)
        .tag("journal", 0);
    d.rect_outline(Rect::new(left, top, wide, tall), WOOD3)
        .tag("journal", 0);
    book_head(w, d, Rect::new(left, top, wide, tall));
    for (k, (text, color)) in lines.into_iter().enumerate() {
        d.text(vec2(left + 8.0, top + 18.0 + 11.0 * k as f32), text, color)
            .tag("journal", 1 + k as u32);
    }
    if more {
        let hint = format!(
            "UP AND DOWN FOR MORE  {}-{} OF {found}",
            skip + 1,
            skip + shown
        );
        d.text(
            vec2(
                left + wide - 6.0 - 8.0 * hint.len() as f32,
                top + tall - 12.0,
            ),
            hint,
            STONE3,
        )
        .tag("journal_more", 0);
    }
}

/// The tabs of the book's pages along the top of its panel, and how to close it.
fn book_head(w: &World, d: &mut DrawList, panel: Rect) {
    let mut x = panel.x + 6.0;
    for (i, page) in crate::BookPage::ALL.iter().enumerate() {
        let name = match page {
            crate::BookPage::Map => "MAP",
            crate::BookPage::Log => "LOG",
            crate::BookPage::Fish => "FISH",
            crate::BookPage::Town => "TOWN",
            crate::BookPage::Fares => "FARES",
            crate::BookPage::Crew => "CREW",
            crate::BookPage::Cook => "COOK",
            crate::BookPage::Boat => "BOAT",
        };
        let on = *page == w.page;
        // An unseen box round the tab, so a tap or click on it turns there.
        d.rect(
            Rect::new(x - 3.0, panel.y + 1.0, 8.0 * name.len() as f32 + 6.0, 15.0),
            Color::rgba(0, 0, 0, 0),
        )
        .tag("book_tab_hit", i as u32);
        d.text(
            vec2(x, panel.y + 4.0),
            name,
            if on { FIRE1 } else { STONE3 },
        )
        .tag("journal", 0);
        if on {
            d.rect(
                Rect::new(x, panel.y + 13.0, 8.0 * name.len() as f32, 1.0),
                FIRE1,
            )
            .tag("book_tab", i as u32);
        }
        x += 8.0 * (name.len() as f32 + 1.0) + 2.0;
    }
    let close = "{shift} CLOSES";
    d.text(
        vec2(panel.right() - 6.0 - 8.0 * 12.0, panel.y + 4.0),
        close,
        STONE3,
    )
    .tag("journal", 0);
}

/// The fish book: every kind, its count and the biggest caught; the kinds
/// never caught are only a shadow.
fn fish_page(w: &World, d: &mut DrawList) {
    use crate::fish::Kind;
    let wide = 440.0;
    let rows = Kind::FISH.len().div_ceil(2);
    let tall = 22.0 + 24.0 * rows as f32 + 18.0;
    let left = ((crate::VIEW_W - wide) * 0.5).floor();
    let top = ((crate::VIEW_H - tall) * 0.5).floor();
    let panel = Rect::new(left, top, wide, tall);
    d.rect(panel, BOOK).tag("journal", 0);
    d.rect_outline(panel, WOOD3).tag("journal", 0);
    book_head(w, d, panel);
    for (i, &kind) in Kind::FISH.iter().enumerate() {
        let col = (i / rows) as f32;
        let row = (i % rows) as f32;
        let x = left + 6.0 + col * (wide * 0.5 - 6.0);
        let y = top + 22.0 + row * 24.0;
        let page = w.book.page(kind);
        d.rect(Rect::new(x, y, 28.0, 20.0), INK)
            .tag("fish_page", i as u32);
        if page.caught > 0 {
            crate::fish::fish_icon(d, vec2(x + 12.0, y + 10.0), kind, 0);
            d.text(vec2(x + 34.0, y + 2.0), kind.name().to_uppercase(), WHITE)
                .tag("fish_page", i as u32);
            d.text(
                vec2(x + 34.0, y + 11.0),
                format!("{} CAUGHT BEST {:.1} LB", page.caught, page.best),
                SAND3,
            )
            .tag("fish_page", i as u32);
        } else {
            d.text(vec2(x + 10.0, y + 6.0), "?", STONE2)
                .tag("fish_page", i as u32);
            d.text(vec2(x + 34.0, y + 6.0), "NOT CAUGHT YET", STONE2)
                .tag("fish_page", i as u32);
        }
    }
    let foot = format!(
        "{} OF {} KINDS, {} FISH IN ALL. HOLD {{a}} TO CAST.",
        w.book.kinds(),
        Kind::FISH.len(),
        w.book.total()
    );
    d.text(vec2(left + 8.0, top + tall - 13.0), foot, STONE3)
        .tag("fish_page", 99);
}

/// Splits a line into pieces of at most `most` characters, at spaces.
pub(crate) fn wrap(text: &str, most: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut now = String::new();
    for word in text.split(' ') {
        if !now.is_empty() && now.len() + 1 + word.len() > most {
            out.push(core::mem::take(&mut now));
        }
        if !now.is_empty() {
            now.push(' ');
        }
        now.push_str(word);
    }
    if !now.is_empty() {
        out.push(now);
    }
    out
}

/// The ink behind the HUD's words, see-through so it holds over fog and rain.
pub const PANEL: Color = Color::rgba(26, 28, 44, 210);
/// The open book: near solid, so the river does not show through the words.
pub const BOOK: Color = Color::rgba(26, 28, 44, 246);

/// While watching: who is aboard and what each is doing, bottom right.
fn crew_panel(w: &World, d: &mut DrawList) {
    d.camera(Vec2::ZERO);
    // Eight rows at most: past that, seven and a line for the rest.
    let all = w.aboard().count();
    let more = all.saturating_sub(8);
    let shown = if more > 0 { 7 } else { 8 };
    let rows: Vec<_> = w.aboard().take(shown).collect();
    let lines = rows.len() + usize::from(more > 0);
    let says = |m: &crate::crew::Member| format!("{} {}", m.name(), crate::moor::verb(w, m));
    // Wide enough for a long name at a long job.
    let longest = rows.iter().map(|m| says(m).len()).max().unwrap_or(0);
    let wide = (16.0 + 8.0 * longest as f32).max(212.0);
    let tall = 13.0 + 11.0 * lines as f32;
    let top = crate::VIEW_H - tall - 3.0;
    let left = crate::VIEW_W - wide - 3.0;
    board(d, Rect::new(left, top, wide, tall), "crew", 0);
    d.text(vec2(left + 4.0, top + 2.0), "ABOARD", FIELD3)
        .tag("crew", 0);
    // How the voyage stands, on the right of the heading.
    let tally = format!("{} HAULED", w.hauled);
    let x = left + wide - 4.0 - 8.0 * tally.len() as f32;
    d.text(vec2(x, top + 2.0), tally, FIELD3)
        .tag("voyage", w.hauled);
    for (k, m) in rows.iter().enumerate() {
        let y = top + 13.0 + 11.0 * k as f32;
        let mood = m.mood();
        let dot = if mood > 0.6 {
            FIELD3
        } else if mood > 0.3 {
            FIRE2
        } else {
            ROOF3
        };
        d.rect(Rect::new(left + 4.0, y + 2.0, 4.0, 4.0), dot)
            .tag("crew", 1 + k as u32);
        d.text(
            vec2(left + 12.0, y),
            says(m),
            if m.guest { SAND3 } else { WHITE },
        )
        .tag("crew", 1 + k as u32);
    }
    let rest = all - rows.len();
    if rest > 0 {
        let y = top + 13.0 + 11.0 * rows.len() as f32;
        d.text(vec2(left + 12.0, y), format!("and {rest} more"), STONE3)
            .tag("crew", 1 + rows.len() as u32);
    }
}

/// How far one region reaches into the next on a two-pixel row of the land:
/// broad tongues with a rough edge.
fn ragged(river: &River, row: i32) -> f32 {
    let broad = nature_draw::wander(river.seed ^ 0x4A6, row as f32 * 2.0, 26.0) - 0.5;
    let rough = unit(hash3(river.seed, 0x4A7, row as u32)) - 0.5;
    (broad * 44.0 + rough * 7.0).floor()
}

/// Further than the ragged edge between two regions ever goes to either side.
const RAGGED: f32 = 30.0;

/// The ground of each region the screen shows. Each goes on under the ragged
/// edge of the next, or bare ground would show between them.
fn land(w: &World, d: &mut DrawList, houses: &[(Rect, u32)]) {
    let cam = w.camera;
    let size = crate::river::MILE * crate::river::REGION_MILES;
    let first = index_of((cam.x - RAGGED).max(0.0), size);
    let last = index_of((cam.x + VIEW_W + RAGGED).max(0.0), size);
    for n in first..=last {
        let region = w.river.region(n as f32 * size + 1.0);
        let colors = land_colors(region, w.season());
        let x0 = (n as f32 * size).max(cam.x - 40.0);
        let x1 = ((n + 1) as f32 * size + RAGGED).min(cam.x + VIEW_W + 40.0);
        if n == first {
            d.noise(
                Rect::new(x0, cam.y - 8.0, x1 - x0, VIEW_H + 16.0),
                &colors,
                12,
                w.river.seed,
            )
            .octaves(3)
            .tag("land", n as u32);
        } else {
            // A ragged edge between regions, row by row.
            let mut row = index_of(cam.y, 2.0);
            while (row as f32) * 2.0 < cam.y + VIEW_H + 8.0 {
                let start = x0 + ragged(&w.river, row);
                d.noise(
                    Rect::new(start, row as f32 * 2.0, x1 - start, 2.0),
                    &colors,
                    12,
                    w.river.seed,
                )
                .octaves(3)
                .tag("land", n as u32);
                row += 1;
            }
        }
    }
    nature_draw::ground(w, d, false);
    fields_and_houses(w, d, houses);
}

/// Strips of water across the screen, each from bank to bank.
fn water(w: &World, d: &mut DrawList) {
    let cam = w.camera;
    let river = &w.river;
    let t = w.tick as f32 / 60.0;
    let flood = w.flood();
    let mut islands = Vec::new();
    let mut x = (cam.x / STRIP).floor() * STRIP;
    while x < cam.x + VIEW_W + STRIP {
        let mid = x + STRIP * 0.5;
        let c = river.center(mid);
        let hw = river.half_width(mid);
        let col = (x / STRIP) as i32 as u32;
        let top = c - hw;
        let bottom = c + hw;
        let region = river.region_mixed(mid, top);
        let look = nature_draw::bank_look(region, w.season());
        nature_draw::bank_above(d, river.seed, x, STRIP, top, look, 0);
        nature_draw::bank_below(d, river.seed, x, STRIP, bottom, look, 1);
        nature_draw::depths(d, river, x, STRIP, (top, bottom), flood);
        // Foam where the water meets the bank, broken, and a second line that
        // laps in and out a little way off.
        let h = hash(river.seed ^ 0xF0, col);
        let lap = trig::sin(t * 0.9 + x * 0.045) * 1.6 + 3.0;
        if !h.is_multiple_of(5) {
            d.rect(Rect::new(x, top, STRIP, 1.0), FOAM).tag("foam", 0);
        }
        if !(h >> 4).is_multiple_of(5) {
            d.rect(Rect::new(x, bottom - 1.0, STRIP, 1.0), FOAM)
                .tag("foam", 1);
        }
        if nature_draw::wander(river.seed ^ 0xF1, x, 18.0) > 0.42 {
            d.rect(Rect::new(x, (top + lap).floor(), STRIP, 1.0), WATER4)
                .tag("foam", 0);
        }
        if nature_draw::wander(river.seed ^ 0xF2, x, 18.0) > 0.42 {
            d.rect(
                Rect::new(x, (bottom - 1.0 - lap).floor(), STRIP, 1.0),
                WATER4,
            )
            .tag("foam", 1);
        }
        // An island where the river forks: shallows, land, and its two banks.
        let ih = river.island_half(mid);
        if ih > 0.0 {
            let shallow = (ih * 0.3).min(8.0);
            d.rect(
                Rect::new(x, c - ih - shallow, STRIP, ih * 2.0 + shallow * 2.0),
                WATER3,
            )
            .tag("island", 0);
            if ih > 14.0 {
                islands.push((x, c - ih, c + ih, look));
            } else if ih > 3.0 {
                // The spit at each end: bare sand and stones.
                d.rect(Rect::new(x, c - ih, STRIP, ih * 2.0), look.beach)
                    .tag("island", 1);
                d.rect(Rect::new(x, c + ih - 1.0, STRIP, 1.0), look.dark)
                    .tag("island", 3);
            }
            if ih > 3.0 && !(h >> 8).is_multiple_of(4) {
                d.rect(Rect::new(x, c - ih - 1.0, STRIP, 1.0), FOAM)
                    .tag("island", 4);
                d.rect(Rect::new(x, c + ih, STRIP, 1.0), FOAM)
                    .tag("island", 4);
            }
        }
        x += STRIP;
    }
    for (x, top, bottom, look) in islands {
        let mut land = |r: Rect, region: Region| {
            d.noise(r, &land_colors(region, w.season()), 12, river.seed)
                .octaves(3)
                .tag("island", 2);
        };
        if river.region(x - 26.0) == river.region(x + 26.0) {
            let r = Rect::new(x, top, STRIP, bottom - top);
            land(r, river.region(x));
        } else {
            // Two regions meet here: a ragged edge, as on the banks.
            let mut row = index_of(top, 2.0);
            while (row as f32) * 2.0 < bottom {
                let r = Rect::new(x, row as f32 * 2.0, STRIP, 2.0);
                land(r, river.region(x - ragged(river, row)));
                row += 1;
            }
        }
        nature_draw::bank_below(d, river.seed ^ 0x15, x, STRIP, top, look, 2);
        nature_draw::bank_above(d, river.seed ^ 0x16, x, STRIP, bottom, look, 3);
    }
    nature_draw::ground(w, d, true);
    nature_draw::bed(w, d);
}

/// What waits halfway down each way round an island: logs, a wreck, a farmer
/// by the windfalls, reed cutters, a spring, deep fishing water.
fn finds(w: &World, d: &mut DrawList) {
    use crate::forks::{self, Way};
    let cam = w.camera;
    let near = forks::between(w.river.seed, cam.x - 120.0, cam.x + VIEW_W + 120.0);
    let t = w.tick as f32 / 60.0;
    for f in near {
        let x = forks::find_x(&f);
        if x < cam.x - 120.0 || x > cam.x + VIEW_W + 120.0 {
            continue;
        }
        let found = w.fork_found > f.n;
        let went = w.way_side(&f);
        for side in [-1i8, 1] {
            let id = f.n * 2 + u32::from(side > 0);
            // Only the way the boat went gives up its find.
            let taken = found && went == side;
            let (a, b) = w.river.lane(x, side);
            // The island's own edge, which the boat passes close to; `out` points
            // off the island into the water.
            let inner = if side < 0 { b } else { a };
            let out = if side < 0 { -1.0 } else { 1.0 };
            match f.way(side) {
                Way::Timber => {
                    // A stack on the island, and a raft in the water till it is taken.
                    for i in 0..4 {
                        let y = inner - out * (10.0 + (i / 2) as f32 * 5.0);
                        let lx = x - 14.0 + (i % 2) as f32 * 3.0;
                        d.rect(Rect::new(lx, y - 2.0, 26.0, 4.0), WOOD1)
                            .tag("find", id);
                        d.rect(Rect::new(lx, y - 2.0, 26.0, 1.0), WOOD3)
                            .tag("find", id);
                        d.circle(vec2(lx + 26.0, y), 2.0, WOOD4).tag("find", id);
                    }
                    if !taken {
                        let y = (a + b) * 0.5 - out * 10.0 + trig::sin(t * 1.3);
                        for i in 0..5 {
                            let r = Rect::new(x - 40.0, y - 10.0 + i as f32 * 4.0, 30.0, 3.5);
                            d.rect(r, WOOD2).tag("find", id);
                            d.rect(Rect::new(r.x, r.y, r.w, 1.0), WOOD4).tag("find", id);
                        }
                        d.rect(Rect::new(x - 32.0, y - 10.0, 2.0, 20.0), WOOD0)
                            .tag("find", id);
                        d.rect(Rect::new(x - 16.0, y - 10.0, 2.0, 20.0), WOOD0)
                            .tag("find", id);
                    }
                }
                Way::Wreck => {
                    // A barge's hull showing in the shallows off the island.
                    let y = inner + out * 9.0;
                    let hull = Rect::new(x - 30.0, y - 6.0, 60.0, 12.0);
                    d.rect(hull, Color::rgba(26, 28, 44, 120))
                        .blend(Blend::Darker)
                        .tag("find", id);
                    d.rect(Rect::new(hull.x + 2.0, hull.y + 2.0, 56.0, 2.0), WOOD1)
                        .tag("find", id);
                    for i in 0..5 {
                        d.rect(
                            Rect::new(hull.x + 6.0 + i as f32 * 11.0, hull.y, 2.0, 12.0),
                            WOOD0,
                        )
                        .tag("find", id);
                    }
                    d.line(vec2(x + 8.0, y), vec2(x + 20.0, y - 16.0), WOOD0)
                        .tag("find", id);
                    d.rect(Rect::new(x - 32.0, y - 1.0, 2.0, 2.0), FOAM)
                        .tag("find", id);
                }
                Way::Orchard => {
                    // Fruit trees on the island and the farmer with a sack.
                    for i in 0..3 {
                        let at = vec2(x - 28.0 + i as f32 * 20.0, inner - out * 18.0);
                        d.circle(at + vec2(1.0, 2.0), 7.0, INK)
                            .blend(Blend::Darker)
                            .tag("find", id);
                        d.circle(at, 7.0, LEAF2).tag("find", id);
                        d.circle(at + vec2(-1.0, -1.0), 5.0, LEAF3).tag("find", id);
                        for (k, o) in [vec2(-3.0, -2.0), vec2(2.0, 1.0), vec2(0.0, -4.0)]
                            .into_iter()
                            .enumerate()
                        {
                            let c = if (i + k) % 2 == 0 { ROOF2 } else { FIELD3 };
                            d.circle(at + o, 1.2, c).tag("find", id);
                        }
                    }
                    let farmer = vec2(x + 14.0, inner - out * 7.0);
                    crate::wildlife::person(
                        d,
                        farmer,
                        f.n * 7 + 3,
                        Some(!taken && trig::sin(t * 2.0) > 0.0),
                        0.0,
                        "find",
                        id,
                    );
                    if !taken {
                        d.circle(farmer + vec2(8.0, 2.0), 3.0, SAND2)
                            .tag("find", id);
                    }
                }
                Way::Reeds => {
                    // Reeds along the island's edge, a cutter among them.
                    for i in 0..18 {
                        let rx = x - 40.0 + i as f32 * 4.7;
                        let h = 6.0 + (hash(f.n, i) % 5) as f32;
                        let sway = trig::sin(t * 1.5 + i as f32) * 0.8;
                        let base = vec2(rx, inner - out * 2.0);
                        d.line(base, base + vec2(sway, -h), LEAF3).tag("find", id);
                        d.rect(
                            Rect::new(base.x + sway - 0.5, base.y - h - 2.0, 2.0, 3.0),
                            SAND1,
                        )
                        .tag("find", id);
                    }
                    let cutter = vec2(x + 10.0, inner - out * 3.0);
                    crate::wildlife::person(
                        d,
                        cutter,
                        f.n * 5 + 11,
                        Some(trig::sin(t * 2.0) > 0.0),
                        3.0,
                        "find",
                        id,
                    );
                }
                Way::Spring => {
                    // A ring of stones on the island with bright water in it.
                    let at = vec2(x, inner - out * 14.0);
                    d.circle(at, 9.0, STONE1).tag("find", id);
                    d.circle(at, 7.0, STONE2).tag("find", id);
                    d.circle(at, 5.0, WATER3).tag("find", id);
                    let glint = trig::sin(t * 3.0) * 1.5;
                    d.rect(Rect::new(at.x - 2.0 + glint, at.y - 2.0, 2.0, 1.0), FOAM)
                        .tag("find", id);
                    d.line(at + vec2(0.0, out * 6.0), vec2(at.x + 3.0, inner), WATER4)
                        .tag("find", id);
                }
                Way::Hole => {
                    // Deep water, and fish rising in it.
                    let at = vec2(x, (a + b) * 0.5);
                    d.circle(at, 16.0, Color::rgba(10, 30, 60, 90))
                        .blend(Blend::Darker)
                        .tag("find", id);
                    for i in 0..3 {
                        let ph = (t * 0.7 + i as f32 * 0.33).fract();
                        let p = at + vec2(-8.0 + i as f32 * 8.0, -4.0 + (i % 2) as f32 * 7.0);
                        let r = 1.0 + ph * 6.0;
                        let alpha = ((1.0 - ph) * 140.0) as u8;
                        d.circle(p, r, Color::rgba(200, 230, 240, alpha))
                            .tag("find", id);
                        d.circle(p, (r - 1.0).max(0.0), Color::rgba(26, 72, 112, alpha))
                            .tag("find", id);
                    }
                }
            }
        }
    }
}

/// Short streaks on the water that come and go and drift with the current.
fn ripples(w: &World, d: &mut DrawList) {
    let cam = w.camera;
    let river = &w.river;
    let (cw, ch) = (28.0, 9.0);
    let flood = w.flood();
    let t = w.tick as f32 / 60.0;
    let c0 = index_of(cam.x - cw, cw);
    let c1 = index_of(cam.x + VIEW_W, cw);
    let r0 = index_of(cam.y, ch);
    let r1 = index_of(cam.y + VIEW_H, ch);
    for cx in c0..=c1 {
        for cy in r0..=r1 {
            let h = hash3(river.seed ^ 0xD5, cx as u32, cy as u32);
            if unit(h) > 0.4 {
                continue;
            }
            let period = 1.6 + unit(hash(h, 1)) * 1.6;
            let phase = (t / period + unit(hash(h, 2))).fract();
            if phase > 0.7 {
                continue;
            }
            let len = 3.0 + (unit(hash(h, 3)) * 6.0).floor();
            let x = cx as f32 * cw
                + unit(hash(h, 4)) * (cw - len)
                + phase * 10.0 * river.current(cx as f32 * cw);
            let y = cy as f32 * ch + (unit(hash(h, 5)) * (ch - 1.0)).floor();
            let edge = river.half_width(x) - 6.0;
            let off = y - river.center(x);
            if off.abs() > edge || off.abs() < river.island_half(x) + 2.0 {
                continue;
            }
            let color = if flood {
                Color::hex(0xa8946c)
            } else if off.abs() > edge * 0.55 || (phase > 0.2 && phase < 0.5) {
                WATER4
            } else {
                WATER3
            };
            d.rect(Rect::new(x.floor(), y, len, 1.0), color)
                .tag("ripple", 0);
        }
    }
}

/// Rings where the rain lands on the water, spreading and fading.
fn rain_rings(w: &World, d: &mut DrawList) {
    use crate::weather::Weather;
    let kind = w.weather();
    if !matches!(kind, Weather::Rain | Weather::Storm) || w.season() == Season::Winter {
        return;
    }
    const LIFE: u64 = 36;
    let cam = w.camera;
    let river = &w.river;
    let (cw, ch) = (24.0, 14.0);
    let share = if kind == Weather::Storm { 0.7 } else { 0.4 };
    let c0 = index_of(cam.x - cw, cw);
    let c1 = index_of(cam.x + VIEW_W, cw);
    let r0 = index_of(cam.y, ch);
    let r1 = index_of(cam.y + VIEW_H, ch);
    for cx in c0..=c1 {
        for cy in r0..=r1 {
            let cell = hash3(river.seed ^ 0x5A1D, cx as u32, cy as u32);
            // Each cell starts a ring at its own moment in every LIFE steps.
            let shifted = w.tick + u64::from(cell % LIFE as u32);
            let round = (shifted / LIFE) as u32;
            let h = hash(cell, round);
            if unit(h) > share {
                continue;
            }
            let k = (shifted % LIFE) as f32 / LIFE as f32;
            let x = cx as f32 * cw + unit(hash(h, 1)) * cw;
            let y = cy as f32 * ch + unit(hash(h, 2)) * ch;
            if river.dry_distance(x, y) > -6.0 {
                continue;
            }
            let rw = 1.0 + (k * 7.0).floor();
            let rh = 1.0 + (k * 3.0).floor();
            let a = (150.0 * (1.0 - k)) as u8;
            d.rect_outline(
                Rect::new((x - rw / 2.0).floor(), (y - rh / 2.0).floor(), rw, rh),
                Color::rgba(176, 204, 228, a),
            )
            .tag("rain_ring", 0);
        }
    }
}

/// Berry bushes and reed beds on the banks' lips; picked ones stand bare.
fn shore(w: &World, d: &mut DrawList) {
    use crate::shore::{Growth, bears, patches_between};
    let cam = w.camera;
    let season = w.season();
    let t = w.tick as f32 / 60.0;
    for p in patches_between(&w.river, cam.x - 12.0, cam.x + VIEW_W + 12.0) {
        let n = p.slot as u32;
        let full = bears(p.growth, season) && !w.shore.is_picked(p.slot);
        // How much is still on it: all of it, none once picked, and while the
        // crew are at it, what they have left.
        let share = match &w.moor {
            Some(m) if m.slot == p.slot => m.left as f32 / m.total.max(1) as f32,
            _ if full => 1.0,
            _ => 0.0,
        };
        let full = share > 0.0;
        let at = p.pos;
        match p.growth {
            Growth::Berries => {
                let frame = match season {
                    Season::Winter => 2,
                    Season::Autumn => 1,
                    _ => 0,
                };
                d.sprite("berry_bush", at + vec2(2.0, 2.0))
                    .frame(frame)
                    .blend(Blend::Darker)
                    .tag("bush_shadow", n);
                d.sprite("berry_bush", at).frame(frame).tag("bush", n);
                if full {
                    let shown = (6.0 * share).ceil() as usize;
                    let berries = [
                        (-4.0, -3.0),
                        (0.0, -4.0),
                        (4.0, -2.0),
                        (-1.0, -1.0),
                        (2.0, 1.0),
                        (-4.0, 1.0),
                    ];
                    for (k, off) in berries.into_iter().enumerate().take(shown) {
                        let c = if k % 2 == 0 { ROOF3 } else { ROOF2 };
                        let b = fl(at) + vec2(off.0, off.1);
                        d.rect(Rect::new(b.x, b.y, 2.0, 2.0), ROOF1).tag("berry", n);
                        d.rect(Rect::new(b.x, b.y, 1.0, 1.0), c).tag("berry", n);
                    }
                }
            }
            Growth::Reeds => {
                let (stem, head) = match season {
                    Season::Winter => (SAND2, SAND1),
                    Season::Autumn => (FIELD2, WOOD1),
                    _ => (LEAF4, WOOD1),
                };
                let standing = (7.0 * share).ceil() as i32;
                for k in 0..7 {
                    let tall = if k < standing { 9.0 } else { 2.0 };
                    let full = k < standing;
                    let x = at.x - 6.0 + k as f32 * 2.0;
                    let sway = if full {
                        (trig::sin(t * 1.3 + k as f32 + at.x * 0.1) * 1.0).round()
                    } else {
                        0.0
                    };
                    let h = tall - (k % 2) as f32;
                    d.line(vec2(x, at.y + 2.0), vec2(x + sway, at.y + 2.0 - h), stem)
                        .tag("shore_reed", n);
                    if full {
                        d.rect(Rect::new(x + sway, at.y + 1.0 - h, 1.0, 3.0), head)
                            .tag("shore_reed", n);
                    }
                }
            }
            Growth::Timber => {
                let chopped = ((1.0 - share) * crate::shore::TREES as f32).round() as u32;
                let pine = matches!(w.river.region(at.x), Region::Pines | Region::Highland);
                for k in 0..crate::shore::TREES {
                    let t = crate::moor::tree_at(at, p.top, k);
                    let tag = n.wrapping_mul(4).wrapping_add(k);
                    if k < chopped {
                        // A stump, the rings showing, and a few chips about it.
                        d.sprite("stump", t).tag("stump", tag);
                        d.rect(Rect::new(t.x + 4.0, t.y + 2.0, 1.0, 1.0), WOOD4)
                            .tag("stump", tag);
                        d.rect(Rect::new(t.x - 5.0, t.y + 1.0, 1.0, 1.0), WOOD4)
                            .tag("stump", tag);
                        continue;
                    }
                    nature_draw::stand_tree(d, t, pine, season, k, tag);
                }
            }
        }
    }
}

/// A tree or bush on land: where, how big, which kind.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tree {
    pub pos: Vec2,
    pub radius: f32,
    pub pine: bool,
    pub tint: u32,
}

/// How thick trees grow in a region, and whether they are pines.
fn tree_kind(region: Region) -> (f32, f32) {
    match region {
        Region::Highland => (0.38, 0.9),
        Region::Pines => (0.55, 0.85),
        Region::Farmland => (0.1, 0.0),
        Region::Town => (0.08, 0.0),
        Region::Marsh => (0.14, 0.0),
        Region::Delta => (0.05, 0.0),
    }
}

/// The trees in a world box, from the seed.
pub fn trees_in(river: &River, area: Rect) -> Vec<Tree> {
    let size = 20.0;
    let mut out = Vec::new();
    let towns = crate::towns::grounds(river.seed, area.x, area.right());
    for cx in index_of(area.x, size)..=index_of(area.right(), size) {
        for cy in index_of(area.y, size)..=index_of(area.bottom(), size) {
            let h = hash3(river.seed ^ 0x7EE, cx as u32, cy as u32);
            let x = cx as f32 * size + unit(hash(h, 1)) * size;
            let y = cy as f32 * size + unit(hash(h, 2)) * size;
            let region = river.region(x);
            let (thick, pine) = tree_kind(region);
            let away = river.dry_distance(x, y);
            // Fewer right at the water, more further back.
            let near = (away / 80.0).clamp(0.3, 1.0);
            if unit(h) > thick * near {
                continue;
            }
            let pine = unit(hash(h, 3)) < pine;
            let radius = if pine {
                5.0 + unit(hash(h, 4)) * 4.5
            } else {
                7.0 + unit(hash(h, 4)) * 5.5
            };
            if away < radius + 6.0 || crate::towns::clears(&towns, river, x, y) {
                continue;
            }
            out.push(Tree {
                pos: vec2(x.floor(), y.floor()),
                radius,
                pine,
                tint: hash(h, 5) % 3,
            });
        }
    }
    out
}

/// Fields in farmland and houses in the town, back from the water, with
/// smoke from the chimneys of those with a fire going.
fn fields_and_houses(w: &World, d: &mut DrawList, houses: &[(Rect, u32)]) {
    crate::country_draw::fields(w, d);
    for &(r, h) in houses {
        crate::country_draw::house(w, d, r, hash(h, 6));
    }
    for &(r, h) in houses {
        if fire_lit(w, h) {
            chimney_smoke(d, vec2(r.x + r.w * 0.7 + 1.5, r.y - 0.5), w.tick, h);
        }
    }
}

/// Whether a town house has its fire going: in the cold mornings and
/// evenings, and most of the day in winter.
fn fire_lit(w: &World, h: u32) -> bool {
    let (_, hour) = w.clock();
    if w.season() == Season::Winter {
        !hash(h, 7).is_multiple_of(4)
    } else {
        let cooking = (5.5..9.5).contains(&hour) || (17.0..22.5).contains(&hour);
        cooking && !hash(h, 7).is_multiple_of(3)
    }
}

/// Smoke curling up from a chimney and drifting off.
fn chimney_smoke(d: &mut DrawList, at: Vec2, tick: u64, h: u32) {
    let t = tick as f32 / 60.0 + unit(hash(h, 8)) * 10.0;
    for k in 0..5 {
        let phase = (t * 0.2 + k as f32 * 0.2) % 1.0;
        let p = at
            + vec2(
                -phase * 14.0 + trig::sin(t * 0.9 + k as f32 * 1.7) * 1.5,
                -phase * 22.0,
            );
        let a = (200.0 * (1.0 - phase) * (phase * 6.0).min(1.0)) as u8;
        d.circle(
            vec2(p.x.floor(), p.y.floor()),
            2.0 + phase * 4.0,
            Color::rgba(214, 214, 222, a),
        )
        .tag("chimney_smoke", k);
    }
}

/// The reach number at the middle of the screen, for the HUD.
pub fn reach_on_screen(w: &World) -> i32 {
    index_of(w.camera.x + VIEW_W * 0.5, REACH)
}

/// The color that stands for a good.
pub fn good_color(g: Good) -> Color {
    match g {
        Good::Wood => WOOD3,
        Good::Scrap => STONE3,
        Good::Cloth => CLOTH2,
        Good::Food => FIELD3,
        Good::Water => WATER4,
    }
}

/// A small mark for a good, 7 pixels across, at its top left.
pub fn good_icon(d: &mut DrawList, at: Vec2, g: Good) {
    let c = good_color(g);
    match g {
        Good::Wood => {
            d.rect(Rect::new(at.x, at.y + 2.0, 7.0, 3.0), WOOD2)
                .tag("hud", 0);
            d.rect(Rect::new(at.x, at.y + 2.0, 7.0, 1.0), c)
                .tag("hud", 0);
            d.rect(Rect::new(at.x + 6.0, at.y + 2.0, 1.0, 3.0), WOOD4)
                .tag("hud", 0);
        }
        Good::Scrap => {
            d.rect(Rect::new(at.x, at.y + 3.0, 4.0, 3.0), STONE2)
                .tag("hud", 0);
            d.rect(Rect::new(at.x + 3.0, at.y + 1.0, 4.0, 3.0), c)
                .tag("hud", 0);
        }
        Good::Cloth => {
            d.circle(at + vec2(3.5, 3.5), 3.0, CLOTH1).tag("hud", 0);
            d.rect(Rect::new(at.x + 3.0, at.y + 1.0, 1.0, 5.0), c)
                .tag("hud", 0);
        }
        Good::Food => {
            d.circle(at + vec2(3.5, 3.5), 3.0, c).tag("hud", 0);
            d.rect(Rect::new(at.x + 3.0, at.y, 1.0, 2.0), LEAF3)
                .tag("hud", 0);
        }
        Good::Water => {
            d.circle(at + vec2(3.5, 4.0), 2.5, c).tag("hud", 0);
            d.rect(Rect::new(at.x + 3.0, at.y + 1.0, 1.0, 2.0), c)
                .tag("hud", 0);
        }
    }
}

/// One floating thing, drawn at its place.
pub fn item(d: &mut DrawList, i: &Item, tick: u64) {
    let p = fl(i.pos
        + vec2(
            0.0,
            if (tick / 45 + i.roll as u64).is_multiple_of(2) {
                0.0
            } else {
                1.0
            },
        ));
    let id = i.id;
    match i.kind {
        Kind::Driftwood => {
            let long = 10.0 + (i.roll % 5) as f32;
            let tilt = (i.roll % 3) as f32 - 1.0;
            d.line(
                p - vec2(long * 0.5, tilt * 2.0),
                p + vec2(long * 0.5, tilt * 2.0),
                WOOD1,
            )
            .tag("item", id);
            d.line(
                p - vec2(long * 0.5, tilt * 2.0 + 1.0),
                p + vec2(long * 0.5, tilt * 2.0 - 1.0),
                WOOD2,
            )
            .tag("item", id);
            d.line(
                p - vec2(long * 0.5, tilt * 2.0 - 1.0),
                p + vec2(long * 0.5, tilt * 2.0 + 1.0),
                WOOD0,
            )
            .tag("item", id);
            d.rect(
                Rect::new(p.x + long * 0.5 - 1.0, p.y + tilt * 2.0 - 1.0, 2.0, 2.0),
                WOOD3,
            )
            .tag("item", id);
        }
        Kind::Crate => {
            let r = Rect::new(p.x - 4.0, p.y - 4.0, 9.0, 9.0);
            d.rect(r, WOOD3).tag("item", id);
            d.rect_outline(r, WOOD1).tag("item", id);
            d.line(
                vec2(r.x + 1.0, r.y + 1.0),
                vec2(r.right() - 2.0, r.bottom() - 2.0),
                WOOD1,
            )
            .tag("item", id);
        }
        Kind::Barrel => {
            d.circle(p, 4.5, WOOD1).tag("item", id);
            d.circle(p, 3.5, WOOD3).tag("item", id);
            d.rect(Rect::new(p.x - 4.0, p.y - 0.5, 9.0, 1.0), STONE1)
                .tag("item", id);
        }
        Kind::Bundle => {
            d.circle(p, 4.0, CLOTH0).tag("item", id);
            d.circle(p + vec2(-0.5, -0.5), 3.0, CLOTH1).tag("item", id);
            d.rect(Rect::new(p.x - 0.5, p.y - 4.0, 1.0, 8.0), ROOF1)
                .tag("item", id);
        }
        Kind::Basket => {
            d.circle(p, 4.0, WOOD2).tag("item", id);
            d.circle(p, 3.0, WOOD3).tag("item", id);
            d.circle(p + vec2(-1.0, -1.0), 1.2, FIELD3).tag("item", id);
            d.circle(p + vec2(1.0, 0.5), 1.2, ROOF3).tag("item", id);
        }
        Kind::Castaway => {
            // A plank, and someone on it waving.
            d.rect(Rect::new(p.x - 7.0, p.y, 14.0, 3.0), WOOD2)
                .tag("item", id);
            d.rect(Rect::new(p.x - 7.0, p.y + 2.0, 14.0, 1.0), WOOD0)
                .tag("item", id);
            d.circle(p + vec2(-1.0, -1.0), 3.0, CLOTH1).tag("item", id);
            d.circle(p + vec2(-1.0, -4.0), 2.0, Color::hex(0xd59a6a))
                .tag("item", id);
            let wave = if (tick / 15).is_multiple_of(2) {
                -2.0
            } else {
                0.0
            };
            d.line(
                p + vec2(1.0, -3.0),
                p + vec2(4.0, -7.0 + wave),
                Color::hex(0xd59a6a),
            )
            .tag("item", id);
        }
        Kind::Bottle => {
            // A green glass bottle on its side, corked, with a glint now and then.
            let bob = if (tick / 30).is_multiple_of(2) {
                0.0
            } else {
                1.0
            };
            let q = p + vec2(0.0, bob);
            d.rect(Rect::new(q.x - 5.0, q.y - 2.0, 8.0, 4.0), LEAF3)
                .tag("item", id);
            d.rect(Rect::new(q.x - 4.0, q.y - 2.0, 6.0, 1.0), FOAM)
                .tag("item", id);
            d.rect(Rect::new(q.x + 3.0, q.y - 1.0, 2.0, 2.0), LEAF4)
                .tag("item", id);
            d.rect(Rect::new(q.x + 5.0, q.y - 1.0, 1.0, 2.0), WOOD3)
                .tag("item", id);
            d.rect(Rect::new(q.x - 3.0, q.y, 4.0, 1.0), CLOTH2)
                .tag("item", id);
            if (tick + u64::from(id) * 37) % 150 < 8 {
                d.rect(Rect::new(q.x - 3.0, q.y - 5.0, 1.0, 3.0), WHITE)
                    .tag("item", id);
                d.rect(Rect::new(q.x - 4.0, q.y - 4.0, 3.0, 1.0), WHITE)
                    .tag("item", id);
            }
        }
        Kind::Dog => {
            // A dog's head above the water, paddling, ears flopping.
            let paddle = if (tick / 10).is_multiple_of(2) {
                1.0
            } else {
                -1.0
            };
            d.rect(Rect::new(p.x - 6.0, p.y + 1.0 + paddle, 2.0, 1.0), FOAM)
                .tag("item", id);
            d.rect(Rect::new(p.x - 6.0, p.y - 2.0 - paddle, 2.0, 1.0), FOAM)
                .tag("item", id);
            d.circle(p, 3.5, SAND2).tag("item", id);
            d.circle(p + vec2(2.0, 0.0), 2.0, SAND3).tag("item", id);
            d.rect(Rect::new(p.x + 3.0, p.y - 1.0, 1.0, 1.0), INK)
                .tag("item", id);
            d.rect(Rect::new(p.x - 2.0, p.y - 4.0, 2.0, 3.0), SAND0)
                .tag("item", id);
            d.rect(Rect::new(p.x - 2.0, p.y + 2.0, 2.0, 3.0), SAND0)
                .tag("item", id);
        }
        Kind::Scrap => {
            d.rect(Rect::new(p.x - 3.0, p.y - 2.0, 5.0, 3.0), STONE1)
                .tag("item", id);
            d.rect(Rect::new(p.x, p.y - 1.0, 4.0, 3.0), STONE2)
                .tag("item", id);
            d.rect(Rect::new(p.x + 1.0, p.y - 1.0, 2.0, 1.0), STONE3)
                .tag("item", id);
        }
    }
}

/// The floating things, with their shadows and a ring of foam each.
fn flotsam(w: &World, d: &mut DrawList) {
    let cam = w.camera;
    let view = Rect::new(cam.x - 20.0, cam.y - 20.0, VIEW_W + 40.0, VIEW_H + 40.0);
    let seen: Vec<&Item> = w
        .flotsam
        .items
        .iter()
        .filter(|i| view.contains(i.pos))
        .collect();
    for i in &seen {
        if i.kind == Kind::Driftwood {
            // Its own long shape, not a round one.
            d.rect(
                Rect::new(fl(i.pos).x - 5.0, fl(i.pos).y + 1.0, 13.0, 3.0),
                INK,
            )
            .blend(Blend::Darker)
            .tag("item_shadow", i.id);
            continue;
        }
        d.circle(fl(i.pos) + vec2(1.0, 2.0), i.kind.radius().min(5.0), INK)
            .blend(Blend::Darker)
            .tag("item_shadow", i.id);
    }
    for i in &seen {
        let r = i.kind.radius() + 1.0;
        d.rect(
            Rect::new(i.pos.x.floor() - r - 3.0, i.pos.y.floor() + 1.0, 3.0, 1.0),
            FOAM,
        )
        .tag("item_foam", i.id);
        item(d, i, w.tick);
    }
    // The thing under the pointer, if a hook can reach it.
    if let Some(at) = World::pointer(&w.prev_input, cam) {
        let from = w.boat.center();
        for i in &seen {
            let near = (i.pos - at).length() <= i.kind.radius() + crate::flotsam::TAP_SLOP;
            if near && !i.hooked && (i.pos - from).length() <= w.reach() {
                let r = i.kind.radius() + 4.0;
                d.rect_outline(
                    Rect::new(
                        i.pos.x.floor() - r,
                        i.pos.y.floor() - r,
                        r * 2.0 + 1.0,
                        r * 2.0 + 1.0,
                    ),
                    WHITE,
                )
                .tag("hover", i.id);
                break;
            }
        }
    }
}

/// The hook lines and the "+3" popups.
fn hooks(w: &World, d: &mut DrawList) {
    for (n, h) in w.flotsam.hooks.iter().enumerate() {
        if let Some((from, head)) = w.flotsam.hook_line(&w.boat, h, &w.tuning.flotsam) {
            d.line(fl(from), fl(head), CLOTH2)
                .tag("hook_line", n as u32);
            d.rect(
                Rect::new(snap(head.x) - 1.0, snap(head.y) - 1.0, 3.0, 3.0),
                STONE3,
            )
            .tag("hook", n as u32);
        }
    }
    for (n, p) in w.flotsam.popups.iter().enumerate() {
        if p.age % 8 > 5 && p.age > 60 {
            continue;
        }
        let at = fl(p.pos);
        let text = format!("+{}", p.amount);
        d.text(at + vec2(1.0, 1.0), text.clone(), INK)
            .tag("popup", n as u32);
        d.text(at, text, WHITE).tag("popup", n as u32);
        good_icon(
            d,
            at + vec2(8.0 * if p.amount >= 10 { 3.0 } else { 2.0 } + 1.0, 0.0),
            p.good,
        );
    }
}

/// The room each good takes in the stores bar: its mark and up to seven
/// characters, as `160/160`, so the coins and the next landmark fit after them.
const STORE_W: f32 = 70.0;

/// A button or a card of the HUD: a dark board with a wooden frame, lit along
/// the top, its corners cut.
pub fn board(d: &mut DrawList, r: Rect, tag: &'static str, id: u32) {
    d.rect(Rect::new(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0), PANEL)
        .tag(tag, id);
    for (x, y, w, h, c) in [
        (1.0, 0.0, r.w - 2.0, 1.0, WOOD3),
        (0.0, 1.0, 1.0, r.h - 2.0, WOOD2),
        (r.w - 1.0, 1.0, 1.0, r.h - 2.0, WOOD1),
        (1.0, r.h - 1.0, r.w - 2.0, 1.0, WOOD1),
        (1.0, 1.0, 1.0, 1.0, WOOD4),
    ] {
        d.rect(Rect::new(r.x + x, r.y + y, w, h), c).tag(tag, id);
    }
}

/// The bars across the top: where the boat is, the clock, who has the helm,
/// and the stores against their caps.
pub fn hud(w: &World, d: &mut DrawList) {
    d.camera(Vec2::ZERO);
    // Waking from a night slept through: the dark lifts.
    if w.woke > 0 {
        let a = 255.0 * w.woke as f32 / crate::WAKE_STEPS as f32;
        d.rect(
            Rect::new(0.0, 0.0, crate::VIEW_W, crate::VIEW_H),
            Color::rgba(26, 28, 44, a as u8),
        )
        .tag("wake", 0);
    }
    title(w, d);
    let region = w.river.region(w.boat.center().x);
    let mile = format!("MILE {:.1}  {}", w.mile(), region.name().to_uppercase());
    d.rect(Rect::new(0.0, 0.0, crate::VIEW_W, 12.0), PANEL)
        .tag("hud", 0);
    d.text(vec2(4.0, 2.0), mile, WHITE).tag("hud", 0);
    let (day, hour) = w.clock();
    let clock = format!(
        "DAY {day} {}  {:02}:{:02}",
        w.season().name(),
        hour as u32,
        ((hour % 1.0) * 60.0) as u32 / 10 * 10
    );
    d.text(vec2(crate::VIEW_W * 0.5 + 8.0, 2.0), clock, WHITE)
        .tag("hud", 1);
    let helm = if w.moor.is_some() {
        "MOORED"
    } else if w.anchor.down {
        "ANCHORED"
    } else if w.helm_is_auto() {
        "HELM AUTO"
    } else {
        "HELM YOU"
    };
    let helm_color = if w.moor.is_some() || w.anchor.down {
        FIRE2
    } else if w.helm_is_auto() {
        FIELD3
    } else {
        WHITE
    };
    d.text(
        vec2(crate::VIEW_W - 8.0 * helm.len() as f32 - 4.0, 2.0),
        helm,
        helm_color,
    )
    .tag("hud", 2);

    // While the screen is for watching, the lesson waits for a touch.
    if let Some(hints) = w
        .lessons
        .line(crate::lessons::LESSONS)
        .filter(|_| !w.watching())
    {
        crate::lessons::BAR.draw(&crate::lessons::BAR.fit(hints), d);
    }
    if w.watching() {
        crew_panel(w, d);
    } else {
        build_bar(w, d);
    }
    log(w, d);
    crate::friends::sheet(w, d);
    if !w.watching() {
        crate::fish::hud(w, d);
    }
    journal(w, d);
    crew_card(w, d);
    hover_name(w, d);
    let caps = crate::stores::caps(&w.boat);
    let mut x = 4.0;
    d.rect(Rect::new(0.0, 12.0, crate::VIEW_W, 11.0), PANEL)
        .tag("hud", 3);
    // A rail of wood along the foot of the bar.
    d.rect(Rect::new(0.0, 23.0, crate::VIEW_W, 1.0), WOOD2)
        .tag("hud", 3);
    d.rect(Rect::new(0.0, 24.0, crate::VIEW_W, 1.0), WOOD0)
        .tag("hud", 3);
    for g in Good::ALL {
        good_icon(d, vec2(x, 14.0), g);
        let have = w.stores.get(g);
        let cap = caps.get(g);
        let color = if have >= cap {
            FIRE2
        } else if have == 0 {
            ROOF3
        } else {
            WHITE
        };
        d.text(vec2(x + 10.0, 14.0), format!("{have}/{cap}"), color)
            .tag("hud", 4);
        x += STORE_W;
    }
    crate::towns_draw::hud(w, d, x);
    // The next landmark and how far off it is.
    let (next, miles) = w.landmarks.next_ahead(w.boat.center().x);
    let name = next.name().to_uppercase();
    let name = name.strip_prefix("THE ").unwrap_or(&name);
    let line = format!("NEXT {name} {miles:.1} MI");
    let wide = 8.0 * line.len() as f32 + 6.0;
    d.text(vec2(crate::VIEW_W - wide + 3.0, 14.0), line, FIELD3)
        .tag("hud", 5);
    crate::angling::hud(w, d);
}

/// In build mode: where hull could go, and the piece at the cursor, green if it
/// can be built there and red if not.
fn build_overlay(w: &World, d: &mut DrawList) {
    // Pieces go on the boat as it will be once those marked out are up.
    let planned = w.planned_boat();
    let b = &planned;
    let free = w.free_stores();
    let f = w.build.floor;
    let up = crate::boat_draw::lift(f);
    let tool = w.build.tool();
    if tool == Tool::Hull {
        let mut n = 0;
        for col in 0..crate::boat::GRID_W {
            for row in 0..crate::boat::GRID_H {
                if build::place_ok(b, &w.river, tool, f, col, row).is_ok() {
                    let r = b.cell_rect(col, row);
                    d.rect_outline(
                        Rect::new(r.x + 2.0, r.y + 2.0 - up, r.w - 4.0, r.h - 4.0),
                        FOAM,
                    )
                    .tag("spot", n);
                    n += 1;
                }
            }
        }
    }
    crate::pairs_draw::links(w, d, b);
    // The ways up: an arrow over each stair with no floor over it yet, on the
    // floor it stands on and on the floor it leads to, where that floor starts.
    let bob = [0.0, 1.0, 2.0, 1.0][(w.tick / 8 % 4) as usize];
    let mut n = 0;
    for g in [f + 1, f] {
        if g == 0 || g >= build::floors_shown(b) {
            continue;
        }
        for (col, row) in build::ways_up(b, g) {
            let c = b.cell_rect(col, row).center() - vec2(0.0, up + bob);
            up_arrow(d, c, FIELD3, n);
            n += 1;
        }
    }
    let (col, row) = w.build.cursor;
    let r = b.cell_rect(col, row);
    let r = Rect::new(r.x, r.y - up, r.w, r.h);
    let ok = if tool == Tool::Remove && w.plans.iter().any(|p| p.spot() == (f, col, row)) {
        Ok(())
    } else if tool == Tool::Remove {
        build::can_build(&w.boat, &w.river, &free, tool, f, col, row)
    } else {
        // Short of goods it still goes in line: the crew fetch what it lacks.
        build::place_ok(b, &w.river, tool, f, col, row)
    };
    let short = !free.has(&tool.cost());
    if ok.is_ok() {
        match tool {
            Tool::Room(room) => {
                let cell = crate::boat::BoatCell {
                    fill: 1200,
                    ..crate::boat::BoatCell::new(f, col, row, room)
                };
                crate::boat_draw::room(w, d, r, &cell);
            }
            Tool::Hull => {
                d.rect(r, if f == 0 { WOOD2 } else { WOOD3 })
                    .tag("ghost", 0);
            }
            // A cross over what would go.
            Tool::Remove => cross(d, r, FIRE1, ("ghost", 0)),
        }
    }
    let color = match (ok.is_ok(), tool) {
        (true, Tool::Remove) => FIRE1,
        (true, _) if short => FIRE2,
        (true, _) => FIELD3,
        (false, _) => ROOF3,
    };
    d.rect_outline(Rect::new(r.x - 1.0, r.y - 1.0, r.w + 2.0, r.h + 2.0), color)
        .tag("cursor", 0);
    if (w.tick / 20).is_multiple_of(2) {
        d.rect_outline(r, WHITE).tag("cursor", 1);
    }
}

/// A little arrow pointing up, centred on `c`, with a dark edge so it shows
/// on the planks.
fn up_arrow(d: &mut DrawList, c: Vec2, color: Color, n: u32) {
    let c = fl(c);
    for (off, col) in [(vec2(1.0, 1.0), INK), (Vec2::ZERO, color)] {
        let p = c + off;
        for i in 0..4 {
            let i = i as f32;
            d.rect(Rect::new(p.x - i, p.y - 3.0 + i, 1.0 + 2.0 * i, 1.0), col)
                .tag("way_up", n);
        }
        d.rect(Rect::new(p.x - 1.0, p.y + 1.0, 3.0, 3.0), col)
            .tag("way_up", n);
    }
}

/// A cross from corner to corner of `r`, two pixels thick.
fn cross(d: &mut DrawList, r: Rect, color: Color, tag: (&'static str, u32)) {
    let (a, b) = (
        vec2(r.x + 3.0, r.y + 3.0),
        vec2(r.right() - 4.0, r.bottom() - 4.0),
    );
    let (c, e) = (
        vec2(r.right() - 4.0, r.y + 3.0),
        vec2(r.x + 3.0, r.bottom() - 4.0),
    );
    for off in [Vec2::ZERO, vec2(1.0, 0.0)] {
        d.line(a + off, b + off, color).tag(tag.0, tag.1);
        d.line(c + off, e + off, color).tag(tag.0, tag.1);
    }
}

/// A cost as icons and numbers, from `at`; returns the x it ended at.
fn cost_line(
    d: &mut DrawList,
    at: Vec2,
    cost: &crate::stores::Stores,
    stores: &crate::stores::Stores,
) -> f32 {
    let mut x = at.x;
    for g in Good::ALL {
        let n = cost.get(g);
        if n == 0 {
            continue;
        }
        good_icon(d, vec2(x, at.y), g);
        let color = if stores.get(g) >= n { WHITE } else { ROOF3 };
        d.text(vec2(x + 9.0, at.y), format!("{n}"), color)
            .tag("hud", 6);
        x += 9.0 + 8.0 * format!("{n}").len() as f32 + 5.0;
    }
    x
}

/// The build bar and its line of help, or the button that opens it.
pub fn build_bar(w: &World, d: &mut DrawList) {
    d.camera(Vec2::ZERO);
    if !w.build.open {
        let r = build::button_rect();
        board(d, r, "hud", 7);
        d.text(vec2(r.x + 4.0, r.y + 5.0), "BUILD {start}", WHITE)
            .tag("hud", 7);
        // The crew have asked for something: a mark on the button.
        if !w.asks.is_empty() {
            let blink = (w.tick / 30).is_multiple_of(2);
            let m = Rect::new(r.right() - 5.0, r.y - 3.0, 6.0, 6.0);
            d.rect(m, INK).tag("ask_mark", 0);
            d.rect(
                Rect::new(m.x + 1.0, m.y + 1.0, 4.0, 4.0),
                if blink { FIRE2 } else { FIRE1 },
            )
            .tag("ask_mark", 0);
        }
        let r = crate::journal_rect();
        let color = if w.journal { FIRE2 } else { WHITE };
        board(d, r, "hud", 9);
        d.text(vec2(r.x + 4.0, r.y + 5.0), "BOOK {shift}", color)
            .tag("hud", 9);
        let r = crate::rod_rect();
        let color = if w.fishing() { FIRE2 } else { WHITE };
        board(d, r, "hud", 10);
        d.text(vec2(r.x + 4.0, r.y + 5.0), "ROD    {a}", color)
            .tag("hud", 10);
        if w.can_sleep() {
            let r = crate::sleep_rect();
            board(d, r, "sleep_button", 0);
            d.text(vec2(r.x + 4.0, r.y + 5.0), "SLEEP  {sleep}", FIRE2)
                .tag("sleep_button", 0);
        }
        let r = crate::anchor_rect();
        let (words, color) = if let Some(m) = &w.moor {
            ("LEAVE  {b}", if m.leaving { STONE2 } else { FIRE2 })
        } else if crate::moor::can_tie(w) {
            ("MOOR   {b}", FIELD3)
        } else if w.anchor.down {
            ("WEIGH  {b}", FIRE2)
        } else if w.anchor.rest > 0 {
            ("ANCHOR {b}", STONE2)
        } else {
            ("ANCHOR {b}", WHITE)
        };
        board(d, r, "hud", 8);
        d.text(vec2(r.x + 4.0, r.y + 5.0), words, color)
            .tag("hud", 8);
        // While down, a bar of how long it still holds.
        if w.anchor.down {
            let left = 1.0 - w.anchor.held as f32 / w.tuning.boat.anchor_hold.max(1) as f32;
            d.rect(
                Rect::new(r.x + 1.0, r.bottom() - 2.0, (r.w - 2.0) * left, 1.0),
                FIRE1,
            )
            .tag("hud", 8);
        }
        return;
    }
    let f = w.build.floor;
    let header = build::header_rect();
    // What the stores can still pay for, and the boat as planned.
    let free = w.free_stores();
    let planned = w.planned_boat();
    d.rect(build::panel_rect(), PANEL).tag("hud", 8);
    d.rect(header, PANEL).tag("hud", 8);
    for (i, &tool) in build::BAR.iter().enumerate() {
        let r = build::slot_rect(i);
        let picked = i == w.build.tool;
        let can = free.has(&tool.cost());
        // A piece with no place on the floor shown is dimmed.
        let here = build::floor_reason(&planned, &w.river, tool, f).is_none();
        d.rect(r, if picked { WOOD1 } else { INK })
            .tag("slot", i as u32);
        d.rect_outline(
            r,
            if picked {
                WHITE
            } else if can && here {
                WOOD2
            } else {
                STONE0
            },
        )
        .tag("slot", i as u32);
        let cell_r = Rect::new((r.x + 2.0).floor(), r.y + 5.0, 16.0, 16.0);
        let known = !matches!(tool, Tool::Room(room) if !crate::comforts::known(w, room));
        match tool {
            Tool::Hull => {
                let cell = crate::boat::BoatCell::new(f, 3, 1, Room::Deck);
                crate::boat_draw::deck(d, cell_r, &cell, f.min(1));
            }
            Tool::Room(room) => {
                // A sail is taller than its cell: drawn small, it fits.
                let cell_r = if room == Room::Sail {
                    Rect::new(cell_r.x, r.y + 13.0, 16.0, 6.0)
                } else {
                    cell_r
                };
                let cell = crate::boat::BoatCell {
                    fill: 1200,
                    ..crate::boat::BoatCell::new(f, 0, 0, room)
                };
                if room == Room::Cabin {
                    crate::boat_draw::roof(d, &w.boat, &cell, cell_r);
                } else {
                    d.rect(cell_r, WOOD2).tag("slot", i as u32);
                    if room == Room::Fishing {
                        // Its rod would reach over the slot below.
                        d.sprite("fishing", vec2(cell_r.x, cell_r.y))
                            .tag("slot", i as u32);
                        d.line(
                            vec2(cell_r.x + 8.0, cell_r.y + 8.0),
                            vec2(cell_r.x + 15.0, cell_r.y + 14.0),
                            WOOD4,
                        )
                        .tag("slot", i as u32);
                    } else if room == Room::Lookout {
                        // Nor its flag over the one above.
                        d.sprite("lookout", vec2(cell_r.x, cell_r.y))
                            .tag("slot", i as u32);
                    } else {
                        crate::boat_draw::room(w, d, cell_r, &cell);
                    }
                }
            }
            Tool::Remove => {
                d.rect(cell_r, WOOD0).tag("slot", i as u32);
                cross(d, cell_r, ROOF3, ("slot", i as u32));
            }
        }
        let key = match i {
            0..=8 => format!("{}", i + 1),
            9 => "0".to_string(),
            _ => String::new(),
        };
        for (k, g) in (Good::ALL.into_iter())
            .filter(|&g| tool.cost().get(g) > 0)
            .enumerate()
        {
            let n = tool.cost().get(g);
            let at = vec2(
                r.x.floor() + 19.0 + 16.0 * (k / 2) as f32,
                r.y + 4.0 + 11.0 * (k % 2) as f32,
            );
            good_icon(d, at, g);
            let color = if free.get(g) >= n { WHITE } else { ROOF3 };
            d.text(at + vec2(8.0, 0.0), format!("{n}"), color)
                .tag("slot", i as u32);
        }
        if !key.is_empty() {
            let at = vec2(r.x + 1.0, r.y + 1.0);
            d.rect(Rect::new(at.x, at.y, 7.0, 8.0), INK)
                .tag("slot", i as u32);
            d.text(at + vec2(1.0, 0.0), key, STONE3)
                .tag("slot", i as u32);
        }
        if !here || !known {
            d.rect(
                Rect::new(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0),
                Color::rgba(26, 28, 44, 150),
            )
            .tag("slot_off", i as u32);
        }
        if !known {
            d.text(vec2(r.x + 7.0, r.y + 9.0), "?", STONE3)
                .tag("slot_plans", i as u32);
        }
        // Asked for by the crew: a mark in its corner.
        if crate::asks::for_tool(w, tool).is_some() {
            d.rect(Rect::new(r.right() - 6.0, r.y + 1.0, 5.0, 5.0), FIRE2)
                .tag("slot_ask", i as u32);
        }
    }
    // The picked tool: its name, its cost, what it is for, or why it was refused.
    let tool = w.build.tool();
    let (y, below) = (header.y + 3.0, vec2(header.x + 4.0, header.y + 15.0));
    let name = tool.name(f).to_uppercase();
    d.text(vec2(below.x, y), name.clone(), WHITE).tag("hud", 9);
    cost_line(
        d,
        vec2(below.x + 8.0 * name.len() as f32 + 8.0, y),
        &tool.cost(),
        &free,
    );
    let (col, row) = w.build.cursor;
    let nowhere = build::floor_reason(&planned, &w.river, tool, f);
    let gives = (tool == Tool::Remove && build::can_clear(&w.boat, f, col, row).is_ok())
        .then(|| build::clear_gives(&w.boat, f, col, row))
        .flatten();
    let (line, color) = match (w.build.refused, nowhere, gives) {
        (Some((why, _)), _, _) => (why.text().to_string(), ROOF3),
        (None, _, _) if matches!(tool, Tool::Room(r) if !crate::comforts::known(w, r)) => {
            let at = match tool {
                Tool::Room(r) => plans_at(w, r),
                _ => None,
            };
            (
                match at {
                    Some(town) => format!("a shipwright has the plans: {town} next"),
                    None => build::Refusal::Plans.text().to_string(),
                },
                FIRE1,
            )
        }
        // Nowhere on this floor: say so before the player tries.
        (None, Some(why), _) => (why.text().to_string(), FIRE1),
        (None, None, Some(back)) => {
            let what = w.boat.cell(f, col, row).map_or("", |c| c.room.name());
            let what = if what == "Deck" { "Bare deck" } else { what };
            if back == crate::stores::Stores::default() {
                (format!("{what}: nothing comes back"), STONE3)
            } else {
                let words = format!("{what} gives back");
                d.text(below, words.clone(), STONE3).tag("hud", 10);
                cost_line(
                    d,
                    below + vec2(8.0 * words.len() as f32 + 8.0, 0.0),
                    &back,
                    &back,
                );
                (String::new(), STONE3)
            }
        }
        (None, None, None) => match crate::asks::for_tool(w, tool)
            .filter(|a| a.why == crate::asks::Why::Guest || !crate::pairs_draw::makes(w, &planned))
        {
            Some(a) => (
                a.short(w.member(a.who).map_or("someone", |m| m.name())),
                FIRE2,
            ),
            None if tool != Tool::Remove && !free.has(&tool.cost()) => (
                "waits in line: the crew fetch what it lacks".to_string(),
                FIRE1,
            ),
            None => {
                let wished = w.wishes.open.iter().find(
                    |o| matches!((o.wish, tool), (crate::wishes::Wish::Piece(a), Tool::Room(b)) if a == b),
                );
                let who = wished.and_then(|o| w.member(o.who));
                match who.filter(|_| !crate::pairs_draw::makes(w, &planned)) {
                    Some(m) => (format!("{} would love one aboard", m.name()), BLOOM1),
                    None => crate::pairs_draw::line(w, &planned)
                        .unwrap_or_else(|| (tool.about(f).to_string(), STONE3)),
                }
            }
        },
    };
    d.text(below, line, color).tag("hud", 10);
    // The button that shuts build mode, for the mouse.
    let r = build::done_rect();
    d.rect(r, INK).tag("build_done", 0);
    d.rect_outline(r, WOOD3).tag("build_done", 0);
    d.text(vec2(r.x + 2.0, r.y + 2.0), "DONE {start}", WHITE)
        .tag("build_done", 0);
    // The floors, the deck at the bottom: the one shown, those built, and the
    // next one up, which is still to build.
    for fl in 0..build::floors_shown(&planned) {
        let r = build::floor_rect(fl);
        let shown = fl == f;
        let built = planned.cells.iter().any(|c| c.floor == fl);
        // A floor with stairs up to it and nothing laid yet calls for a look.
        let calls = !shown
            && !built
            && !build::ways_up(&planned, fl).is_empty()
            && (w.tick / 20).is_multiple_of(2);
        d.rect(r, if shown { WOOD1 } else { PANEL })
            .tag("floor_tab", u32::from(fl));
        d.rect_outline(
            r,
            if shown || calls {
                WHITE
            } else if built {
                WOOD3
            } else {
                STONE1
            },
        )
        .tag("floor_tab", u32::from(fl));
        let mut name = build::floor_name(fl);
        if !built {
            name.push_str(" +");
        }
        d.text(
            vec2(r.x + 3.0, r.y + 4.0),
            name,
            if shown {
                WHITE
            } else if built {
                CLOTH2
            } else if calls {
                FIELD3
            } else {
                STONE3
            },
        )
        .tag("floor_tab", u32::from(fl));
    }
    build::HINTS.draw(&build::hints(&w.build), d);
}

/// The light of the hour: dark at night, with lanterns, stoves, lit windows and
/// the houses of the town glowing.
fn lights(w: &World, d: &mut DrawList, houses: &[(Rect, u32)]) {
    let (_, hour) = w.clock();
    let amb = crate::weather::ambient(hour, w.weather());
    if amb == Color::WHITE {
        return;
    }
    let warm = Color::rgb(255, 196, 120);
    // Lamps show less as the sky brightens: full at night, faint at dawn and
    // at the start of dusk, where full lamps would wash the boat orange.
    let night_lum = 56.0;
    let lum = 0.3 * amb.r as f32 + 0.59 * amb.g as f32 + 0.11 * amb.b as f32;
    let dark = ((255.0 - lum) / (255.0 - night_lum)).clamp(0.0, 1.0);
    let k = dark;
    let scaled = |r: f32, g: f32, b: f32| Color::rgb((r * k) as u8, (g * k) as u8, (b * k) as u8);
    d.lights_soft(amb, scaled(255.0, 230.0, 190.0), scaled(96.0, 96.0, 96.0));
    let b = &w.boat;
    // A little light round the boat, so it never goes quite black.
    d.light(b.center(), 46.0, Color::rgb(70, 64, 60))
        .bands(4)
        .dither()
        .tag("boat_glow", 0);
    for (n, c) in b.cells.iter().enumerate() {
        let p = b.cell_rect(c.col, c.row).center() - vec2(0.0, crate::boat_draw::lift(c.floor));
        match c.room {
            Room::Lantern => {
                d.light(p, 54.0, warm)
                    .bands(5)
                    .dither()
                    .tag("lantern_light", n as u32);
            }
            Room::Stove => {
                d.light(p, 30.0, Color::rgb(255, 150, 80))
                    .bands(4)
                    .dither()
                    .tag("stove_light", n as u32);
            }
            Room::Cabin if (c.col + c.row) % 2 == 0 => {
                d.light(p + vec2(0.0, 8.0), 20.0, warm)
                    .bands(4)
                    .dither()
                    .tag("window_light", n as u32);
            }
            _ => {}
        }
    }
    for &(r, h) in houses {
        crate::country_draw::house_light(w, d, r, hash(h, 6));
    }
    crate::landmarks_draw::lights(w, d);
    crate::towns_draw::lights(w, d);
    crate::boat_draw::lantern_lights(w, d);
    crate::midwinter::glow(w, d);
    crate::wildlife::lights(w, d);
    crate::traffic::lights(w, d);
}

/// The anchor's rope, from the stern to where it bit, while it is down.
fn anchor_rope(w: &World, d: &mut DrawList) {
    if !w.anchor.down {
        return;
    }
    let hull = w.boat.hull_rect();
    let from = fl(vec2(hull.x + 2.0, hull.center().y));
    let sway = trig::sin(w.tick as f32 * 0.02) * 4.0;
    let to = fl(vec2(hull.x - 46.0, hull.center().y + sway));
    d.line(from + vec2(1.0, 1.0), to + vec2(1.0, 1.0), INK)
        .blend(Blend::Darker)
        .tag("anchor_rope", 0);
    d.line(from, to, WOOD4).tag("anchor_rope", 0);
    // Rings where the rope goes into the water.
    let r = 3.0 + ((w.tick / 10) % 4) as f32;
    d.line(to - vec2(r, 0.0), to - vec2(r * 0.4, r * 0.6), FOAM)
        .tag("anchor_ring", 0);
    d.line(to - vec2(r, 0.0), to - vec2(r * 0.4, -r * 0.6), FOAM)
        .tag("anchor_ring", 1);
}

/// Snow falling in place of rain in winter: slow flakes that drift, thick in a
/// storm.
fn snow(d: &mut DrawList, t: f32, storm: bool) {
    let (vw, vh) = (crate::VIEW_W, crate::VIEW_H);
    let n = if storm { 220 } else { 110 };
    let lean = if storm { -1.6 } else { -0.3 };
    for i in 0..n {
        let h = hash(i, 91);
        let x0 = unit(h) * (vw + 40.0);
        let y0 = unit(hash(h, 3)) * vh;
        let speed = 0.6 + 0.6 * unit(hash(h, 5));
        let y = (y0 + t * speed) % (vh + 20.0) - 10.0;
        let sway = trig::sin(t * 0.03 + i as f32) * 3.0;
        let x = (x0 + t * lean + sway).rem_euclid(vw + 40.0) - 20.0;
        let size = if hash(h, 7).is_multiple_of(3) {
            2.0
        } else {
            1.0
        };
        d.rect(Rect::new(x.floor(), y.floor(), size, size), SNOW2)
            .tag("snow", i);
    }
}

/// The crew member under the pointer, if any: on a floor that shows, within a
/// few pixels of where they are drawn.
pub fn crew_under(w: &World, at: Vec2) -> Option<&crate::crew::Member> {
    let shown = w.shown_floor();
    w.aboard()
        .filter(|m| m.floor <= shown)
        .map(|m| (m, (m.world(&w.boat) - at).length()))
        .filter(|(_, d)| *d <= 6.0)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(m, _)| m)
}

/// Pointing at one of the crew shows a card by them: their name, what they are
/// doing, and how fed, watered and rested they are.
fn crew_card(w: &World, d: &mut DrawList) {
    if w.build.open {
        return;
    }
    let Some(at) = World::pointer(&w.prev_input, w.camera) else {
        return;
    };
    let Some(m) = crew_under(w, at) else {
        return;
    };
    let p = fl(m.world(&w.boat) - w.camera);
    d.rect_outline(Rect::new(p.x - 7.0, p.y - 7.0, 15.0, 15.0), WHITE)
        .tag("crew_card", m.id);
    let title = format!("{} {}", m.name().to_uppercase(), crate::moor::verb(w, m));
    // Who they were wed to on deck, if they were.
    let spouse = w.wedding.as_ref().and_then(|wed| {
        if wed.names.0 == m.name() {
            Some(wed.names.1.clone())
        } else if wed.names.1 == m.name() {
            Some(wed.names.0.clone())
        } else {
            None
        }
    });
    let mut extra: Vec<(String, Color)> = Vec::new();
    if let Some(r) = w.fares.riders.iter().find(|r| r.m.id == m.id) {
        let to = crate::fares::town_name(w, r.to);
        extra.push((r.trade.a().to_uppercase(), SAND3));
        extra.push((format!("BOUND FOR {}", to.to_uppercase()), STONE3));
    } else if m.joined > 0 {
        let days = w.clock().0.saturating_sub(m.joined);
        let line = match days {
            0 => "JOINED TODAY".to_string(),
            1 => "ABOARD 1 DAY".to_string(),
            n => format!("ABOARD {n} DAYS"),
        };
        extra.push((line, STONE3));
    }
    if let Some(name) = &spouse {
        extra.push((format!("WED TO {}", name.to_uppercase()), FIRE1));
    }
    if let Some((s, level)) = m.skills.best() {
        let words = crate::growth::words(level);
        extra.push((format!("{words} {}", s.name()).to_uppercase(), FIELD3));
    }
    if let Some((p, until)) = m.fed
        && w.tick < until
    {
        extra.push((format!("WELL FED: {}", p.name().to_uppercase()), FIRE2));
    }
    let friends = crate::growth::friends(w, m);
    if spouse.is_none()
        && let Some((o, _)) = friends.first()
    {
        extra.push((format!("FRIENDS WITH {}", o.name().to_uppercase()), STONE3));
    }
    if let Some(wish) = w.wishes.of(m.id) {
        extra.push((
            format!("WOULD LOVE {}", wish.words(w).to_uppercase()),
            BLOOM1,
        ));
    }
    if m.glad > 0 {
        let why = crate::midwinter::why_glad(w, m);
        extra.push((why.to_uppercase(), FIRE2));
    }
    if crate::birthday::today(w, m) {
        extra.push(("BIRTHDAY TODAY".to_string(), FIRE1));
    }
    let longest = extra
        .iter()
        .map(|(l, _)| l.len())
        .fold(title.len(), usize::max);
    let wide = (8.0 * longest as f32 + 8.0).max(96.0);
    let tall = 46.0 + 10.0 * extra.len() as f32;
    let x = (p.x + 10.0).min(crate::VIEW_W - wide - 2.0);
    let y = if p.y + 10.0 + tall > crate::VIEW_H - 2.0 {
        p.y - 10.0 - tall
    } else {
        p.y + 10.0
    };
    board(d, Rect::new(x, y, wide, tall), "crew_card", m.id);
    d.text(vec2(x + 4.0, y + 3.0), title, WHITE)
        .tag("crew_card", m.id);
    for (k, (name, v, color)) in [
        ("FOOD", m.food, FIRE2),
        ("WATER", m.water, WATER4),
        ("REST", m.rest, FIELD3),
    ]
    .into_iter()
    .enumerate()
    {
        let row = y + 14.0 + 10.0 * k as f32;
        d.text(vec2(x + 4.0, row), name, SNOW1)
            .tag("crew_card", m.id);
        let bar = Rect::new(x + 48.0, row + 1.0, 40.0, 5.0);
        d.rect(bar, INK).tag("crew_card", m.id);
        let fill = (v.clamp(0.0, 1.0) * 40.0).round();
        if fill > 0.0 {
            d.rect(Rect::new(bar.x, bar.y, fill, bar.h), color)
                .tag("crew_card", m.id);
        }
    }
    for (i, (line, color)) in extra.into_iter().enumerate() {
        d.text(vec2(x + 4.0, y + 44.0 + 10.0 * i as f32), line, color)
            .tag("crew_card", m.id);
    }
}

/// Steps the name of the game shows at the start of a voyage, fading over the
/// last of them.
pub const TITLE: u64 = 330;

/// The name of the game over the river as a voyage begins.
fn title(w: &World, d: &mut DrawList) {
    // Not over build mode: the bar's words want the room.
    if w.tick >= TITLE || w.build.open {
        return;
    }
    let left = TITLE - w.tick;
    let a = (left.min(90) as f32 / 90.0 * 255.0) as u8;
    let fade = |c: Color| Color::rgba(c.r, c.g, c.b, a);
    let name = "HOUSE BOAT";
    let x = (crate::VIEW_W - 8.0 * 3.0 * name.len() as f32) * 0.5;
    d.text_scaled(vec2(x + 2.0, 52.0), name, 3, Color::rgba(0, 0, 0, a / 2))
        .tag("title", 0);
    d.text_scaled(vec2(x, 50.0), name, 3, fade(WHITE))
        .tag("title", 0);
    let line = "THE RIVER ONLY GOES ONE WAY";
    let x = (crate::VIEW_W - 8.0 * line.len() as f32) * 0.5;
    d.text(vec2(x + 1.0, 83.0), line, Color::rgba(0, 0, 0, a / 2))
        .tag("title", 1);
    d.text(vec2(x, 82.0), line, fade(FIRE1)).tag("title", 1);
}

/// The name of the floating thing under the pointer, over it, when a hook can
/// reach it: drawn with the HUD so night and rain leave it readable.
fn hover_name(w: &World, d: &mut DrawList) {
    if w.build.open {
        return;
    }
    let Some(at) = World::pointer(&w.prev_input, w.camera) else {
        return;
    };
    let from = w.boat.center();
    let Some(i) = w.flotsam.items.iter().find(|i| {
        (i.pos - at).length() <= i.kind.radius() + crate::flotsam::TAP_SLOP
            && !i.hooked
            && (i.pos - from).length() <= w.reach()
    }) else {
        return;
    };
    let name = i.kind.name().to_uppercase();
    let wide = 8.0 * name.len() as f32;
    let p = fl(i.pos - w.camera);
    let top = vec2(
        (p.x - wide * 0.5).clamp(2.0, crate::VIEW_W - wide - 2.0),
        (p.y - i.kind.radius() - 16.0).max(26.0),
    );
    d.rect(Rect::new(top.x - 2.0, top.y - 1.0, wide + 3.0, 10.0), PANEL)
        .tag("hover_name", i.id);
    d.text(top, name, WHITE).tag("hover_name", i.id);
}

/// The next town that sells the plans of `r`.
fn plans_at(w: &World, r: Room) -> Option<&'static str> {
    let first = crate::towns::ahead(w.river.seed, w.boat.center().x).n;
    (0..8)
        .filter_map(|k| crate::towns::of(w.river.seed, first + 2 * k))
        .find(|t| t.plans == r)
        .map(|t| t.name)
}
