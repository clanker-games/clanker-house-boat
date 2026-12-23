//! How cooking looks: the pot on the stove and whoever stirs it, bowls that
//! steam, what is on a table, and the page with the larder and the recipes.

use engine::prelude::*;

use crate::colors::*;
use crate::cooking::{self, Dish, Kind};
use crate::crew::{Job, Member};
use crate::draw::{BOOK, fl};
use crate::towns;
use crate::{VIEW_H, VIEW_W, World};

/// A dish's food in the bowl: what it mostly is, and what is in it.
fn colors(d: Dish) -> (Color, Color) {
    match d {
        Dish::Stew => (WOOD2, SAND2),
        Dish::FriedFish => (FIELD1, FIELD3),
        Dish::Porridge => (SAND3, ROOF2),
        Dish::Soup => (LEAF2, LEAF4),
        Dish::Chowder => (CLOTH2, LEAF3),
        Dish::Pie => (WOOD4, ROOF1),
        Dish::FishCakes => (WOOD3, FIELD2),
        Dish::Smoked => (WOOD1, FIRE0),
        Dish::Salad => (LEAF3, ROOF2),
        Dish::Pasties => (FIELD2, WOOD2),
        Dish::JamRoll => (SAND3, ROOF1),
        Dish::RiverFeast => (FIRE1, LEAF3),
    }
}

/// A bowl or a plate of a dish, 9 pixels wide, `at` its top left.
pub fn dish(d: &mut DrawList, at: Vec2, dish: Dish, tag: &'static str, id: u32) {
    let (main, bits) = colors(dish);
    let mut put = |x: f32, y: f32, w: f32, h: f32, c: Color| {
        d.rect(Rect::new(at.x + x, at.y + y, w, h), c).tag(tag, id);
    };
    put(1.0, 2.0, 7.0, 6.0, STONE3);
    put(0.0, 3.0, 9.0, 4.0, STONE3);
    put(2.0, 8.0, 5.0, 1.0, STONE1);
    put(1.0, 7.0, 7.0, 1.0, STONE2);
    put(2.0, 3.0, 5.0, 3.0, main);
    put(1.0, 4.0, 7.0, 1.0, main);
    put(3.0, 3.0, 1.0, 1.0, bits);
    put(5.0, 4.0, 1.0, 1.0, bits);
    put(2.0, 5.0, 1.0, 1.0, bits);
}

/// A small picture of a kind of food, 7 pixels across.
pub fn kind(d: &mut DrawList, at: Vec2, k: Kind, tag: &'static str, id: u32) {
    let mut put = |x: f32, y: f32, w: f32, h: f32, c: Color| {
        d.rect(Rect::new(at.x + x, at.y + y, w, h), c).tag(tag, id);
    };
    match k {
        Kind::Fish => {
            put(1.0, 2.0, 4.0, 3.0, WATER3);
            put(0.0, 3.0, 1.0, 1.0, WATER3);
            put(5.0, 3.0, 1.0, 1.0, WATER3);
            put(6.0, 2.0, 1.0, 3.0, WATER4);
            put(1.0, 3.0, 1.0, 1.0, INK);
        }
        Kind::Fruit => {
            put(1.0, 3.0, 2.0, 2.0, ROOF2);
            put(4.0, 3.0, 2.0, 2.0, ROOF2);
            put(2.0, 5.0, 3.0, 2.0, ROOF1);
            put(3.0, 1.0, 1.0, 2.0, LEAF2);
            put(4.0, 1.0, 2.0, 1.0, LEAF3);
        }
        Kind::Greens => {
            put(3.0, 0.0, 1.0, 7.0, LEAF1);
            put(1.0, 1.0, 2.0, 3.0, LEAF3);
            put(4.0, 1.0, 2.0, 3.0, LEAF3);
            put(2.0, 4.0, 3.0, 1.0, LEAF2);
        }
        Kind::Plain => {
            put(1.0, 2.0, 5.0, 5.0, CLOTH1);
            put(2.0, 1.0, 3.0, 1.0, WOOD2);
            put(2.0, 0.0, 3.0, 1.0, CLOTH2);
            put(2.0, 4.0, 3.0, 1.0, CLOTH0);
        }
    }
}

/// Steam curling up from something hot, `at` where it leaves it.
fn steam(w: &World, d: &mut DrawList, at: Vec2, id: u32) {
    for k in 0..2u32 {
        let t = ((w.tick + u64::from(id) * 23 + u64::from(k) * 45) % 90) as f32 / 90.0;
        let sway = trig::sin(t * 7.0 + k as f32 * 2.0) * 1.5;
        let p = fl(at + vec2(sway + k as f32 * 2.0 - 1.0, -t * 9.0));
        let a = (150.0 * (1.0 - t)) as u8;
        d.rect(Rect::new(p.x, p.y, 1.0, 2.0), Color::rgba(236, 239, 240, a))
            .tag("steam", id);
    }
}

/// The potful on its stove, over the stove's own picture: a pot with its lid
/// off while there is food in it, or while someone cooks.
pub fn pot(w: &World, d: &mut DrawList, r: Rect, s: crate::crew::Spot) {
    let stirred = w
        .crew
        .iter()
        .any(|m| m.job == Job::Cook && m.path.is_empty() && m.target == s);
    let full = w.kitchen.pot.filter(|p| p.left > 0 && p.stove == s);
    let inside = match (stirred, full) {
        (true, _) => colors(cooking::wanted(w).unwrap_or(Dish::Stew)).0,
        (_, Some(p)) => colors(p.dish).0,
        _ => return,
    };
    let id = u32::from(s.0);
    let mut put = |x: f32, y: f32, wd: f32, h: f32, c: Color| {
        d.rect(Rect::new(r.x + x, r.y + y, wd, h), c).tag("pot", id);
    };
    put(3.0, 2.0, 7.0, 7.0, INK);
    put(2.0, 3.0, 9.0, 5.0, INK);
    put(1.0, 5.0, 11.0, 1.0, STONE1);
    put(3.0, 3.0, 7.0, 5.0, STONE2);
    put(4.0, 3.0, 5.0, 4.0, inside);
    put(3.0, 4.0, 7.0, 2.0, inside);
    put(5.0, 4.0, 1.0, 1.0, FIRE2);
    put(7.0, 5.0, 1.0, 1.0, WHITE);
    steam(w, d, vec2(r.x + 6.0, r.y + 1.0), id + 77);
}

/// What someone cooking or eating holds.
pub fn props(w: &World, d: &mut DrawList, m: &Member, p: Vec2) {
    let id = m.id;
    match m.job {
        Job::Cook if m.path.is_empty() => {
            // A long spoon going round in the pot, and an apron.
            let s = w.boat.cell_rect(m.target.1, m.target.2);
            let lift = crate::boat_draw::lift(m.target.0);
            let t = m.work as f32 * 0.09;
            let in_pot =
                vec2(s.x + 6.0, s.y + 5.0 - lift) + vec2(trig::cos(t) * 2.0, trig::sin(t) * 1.0);
            d.line(p + vec2(1.0, 0.0), fl(in_pot), WOOD4)
                .tag("spoon", id);
            d.rect(Rect::new(p.x - 2.0, p.y + 2.0, 5.0, 4.0), WHITE)
                .tag("apron", id);
        }
        Job::Dine if m.spell > 0 => {
            let Some(pot) = w.kitchen.pot else { return };
            if m.path.is_empty() {
                // Sat down with it, the spoon up and down.
                dish(d, p + vec2(-4.0, 0.0), pot.dish, "bowl", id);
                let up = (m.work / 22).is_multiple_of(2);
                let y = if up { -1.0 } else { 2.0 };
                d.rect(Rect::new(p.x + 4.0, p.y + y, 1.0, 3.0), STONE3)
                    .tag("bowl", id);
                if m.work < cooking::EATS / 2 {
                    steam(w, d, p + vec2(0.0, -1.0), id);
                }
            } else {
                dish(d, p + vec2(1.0, 0.0), pot.dish, "bowl", id);
            }
        }
        _ => {}
    }
}

pub const WIDE: f32 = 440.0;
const ROW: f32 = 17.0;

pub fn panel() -> Rect {
    let tall = 52.0 + ROW * Dish::ALL.len() as f32 + 16.0;
    Rect::new(
        ((VIEW_W - WIDE) * 0.5).floor(),
        ((VIEW_H - tall) * 0.5 + 8.0).floor(),
        WIDE,
        tall,
    )
}

/// The row of dish `i`: a tap on it asks for it.
pub fn row_rect(i: usize) -> Rect {
    let p = panel();
    Rect::new(p.x + 6.0, p.y + 50.0 + ROW * i as f32, p.w - 12.0, ROW)
}

/// The cooking page: the larder, the pot, and every dish with what goes in it
/// and what it does.
pub fn page(w: &World, d: &mut DrawList, head: impl Fn(&mut DrawList, Rect)) {
    let p = panel();
    d.rect(p, BOOK).tag("journal", 0);
    d.rect_outline(p, WOOD3).tag("journal", 0);
    head(d, p);
    let mut x = p.x + 8.0;
    for (i, k) in Kind::ALL.into_iter().enumerate() {
        kind(d, vec2(x, p.y + 20.0), k, "larder", i as u32);
        let line = format!("{} {}", w.kitchen.of(k), k.name());
        d.text(vec2(x + 10.0, p.y + 20.0), line.clone(), SNOW1)
            .tag("larder", i as u32);
        x += 10.0 + 8.0 * line.len() as f32 + 12.0;
    }
    let bowls = cooking::bowls(w);
    let aboard = w.aboard().count() as u32;
    let now = match w.kitchen.pot {
        _ if bowls == 0 => "No stove, so nobody cooks.".to_string(),
        Some(pot) if pot.left > 0 => {
            format!("On the stove: {}, {} left.", pot.dish.name(), pot.left)
        }
        _ if bowls < aboard => {
            format!("The stoves cook for {bowls} of the {aboard} aboard.")
        }
        _ => format!("A meal takes {bowls} food and feeds everyone."),
    };
    d.text(vec2(p.x + 8.0, p.y + 34.0), now, FIELD3)
        .tag("cook_now", 0);
    let pick = usize::from(w.kitchen.pick) % Dish::ALL.len();
    let town = towns::here(w).unwrap_or_else(|| towns::ahead(w.river.seed, w.boat.center().x));
    for (i, &it) in Dish::ALL.iter().enumerate() {
        let r = row_rect(i);
        let id = i as u32;
        let on = i == pick;
        if on {
            d.rect(r, INK).tag("cook_row", id);
            d.rect_outline(r, FIRE2).tag("cook_row", id);
        }
        let knows = w.kitchen.knows(it);
        let y = r.y + 5.0;
        if !knows {
            d.text(vec2(r.x + 14.0, y), it.name(), STONE2)
                .tag("cook_name", id);
            let at = if town.recipe == it {
                format!("{} has the recipe, {}", town.name, it.price())
            } else {
                "not learned yet".to_string()
            };
            let color = if town.recipe == it { FIRE2 } else { STONE2 };
            d.text(vec2(r.x + 168.0, y), at, color).tag("cook_does", id);
            continue;
        }
        dish(d, vec2(r.x + 2.0, r.y + 4.0), it, "cook_dish", id);
        d.text(
            vec2(r.x + 14.0, y),
            it.name(),
            if on { WHITE } else { SNOW1 },
        )
        .tag("cook_name", id);
        let mut x = r.x + 134.0;
        let can = cooking::can_cook(w, it, bowls);
        for (k, n) in Kind::ALL.into_iter().zip(it.parts()) {
            for _ in 0..n {
                kind(d, vec2(x, y), k, "cook_part", id);
                x += 9.0;
            }
        }
        let does = it.perk().map_or("fills them, no more", |p| p.does());
        let asked = w.kitchen.asked == Some(it);
        d.text(
            vec2(r.x + 168.0, y),
            does,
            if can { FIELD3 } else { STONE3 },
        )
        .tag("cook_does", id);
        let right = if asked && can {
            "NEXT".to_string()
        } else if asked {
            "WHEN WE CAN".to_string()
        } else {
            match w.kitchen.made(it) {
                0 => String::new(),
                n => format!("x{n}"),
            }
        };
        let rx = r.right() - 4.0 - 8.0 * right.len() as f32;
        if asked && !can {
            d.rect(
                Rect::new(
                    rx - 3.0,
                    r.y + 1.0,
                    200.0f32.min(r.right() - rx + 2.0),
                    ROW - 2.0,
                ),
                INK,
            )
            .tag("cook_asked", id);
        }
        d.text(vec2(rx, y), right, if asked { FIRE2 } else { STONE3 })
            .tag("cook_asked", id);
    }
    d.text(
        vec2(p.x + 8.0, p.bottom() - 13.0),
        "{a} OR A TAP ASKS FOR A DISH; ELSE THE COOK CHOOSES",
        STONE3,
    )
    .tag("cook_foot", 0);
}

/// Up and down, {a} and taps on the page. Returns whether it used the press.
pub fn page_input(w: &mut World, input: &Input, pressed: &Input) -> bool {
    let n = Dish::ALL.len() as u8;
    if pressed.up {
        w.kitchen.pick = (w.kitchen.pick % n + n - 1) % n;
        return true;
    }
    if pressed.down {
        w.kitchen.pick = (w.kitchen.pick % n + 1) % n;
        return true;
    }
    let tapped = pressed
        .mouse_left
        .then(|| World::screen_pointer(input))
        .flatten()
        .and_then(|p| (0..Dish::ALL.len()).find(|&i| row_rect(i).contains(p)));
    if let Some(i) = tapped {
        w.kitchen.pick = i as u8;
    }
    if tapped.is_none() && !pressed.a {
        return false;
    }
    let it = Dish::ALL[usize::from(w.kitchen.pick % n)];
    if !w.kitchen.knows(it) {
        w.say(format!(
            "Nobody aboard knows how to make {} yet.",
            it.name()
        ));
        return true;
    }
    if w.kitchen.asked == Some(it) {
        w.kitchen.asked = None;
        w.say("The cook chooses again.");
    } else {
        w.kitchen.asked = Some(it);
        w.say(format!(
            "The next meal will be {}, if we have what it takes.",
            it.name()
        ));
    }
    true
}
