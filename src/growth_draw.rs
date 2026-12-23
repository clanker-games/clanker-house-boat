//! How the crew's growing shows: a word and a spark over someone who has just
//! got better at something, a heart over new friends, the bubbles of a talk,
//! and the crew's page of the book.

use engine::prelude::*;

use crate::colors::*;
use crate::crew::Member;
use crate::draw::{BOOK, PANEL, fl};
use crate::figure_draw::{Pose, figure};
use crate::growth::{self, Close, POP, Skill, TOP};
use crate::river::hash3;
use crate::{VIEW_H, VIEW_W, World};

/// A small heart, five pixels wide, from its top left corner.
pub(crate) fn heart(d: &mut DrawList, at: Vec2, c: Color, tag: &'static str, id: u32) {
    for (x, y, w) in [
        (0.0, 0.0, 2.0),
        (3.0, 0.0, 2.0),
        (0.0, 1.0, 5.0),
        (1.0, 2.0, 3.0),
        (2.0, 3.0, 1.0),
    ] {
        d.rect(Rect::new(at.x + x, at.y + y, w, 1.0), c)
            .tag(tag, id);
    }
}

/// Over the crew, in the world: what they have just learned, and their talk.
pub fn over(w: &World, d: &mut DrawList) {
    if w.build.open {
        return;
    }
    d.camera(w.camera);
    let shown = w.shown_floor();
    for m in w.aboard().filter(|m| m.floor <= shown) {
        if let Some(o) = crate::chores::listener(m, w.aboard()) {
            talk(w, d, m, o);
        }
    }
    for p in &w.growth.pops {
        let Some(m) = w.member(p.who).filter(|m| m.floor <= shown) else {
            continue;
        };
        let t = p.age as f32 / POP as f32;
        let at = fl(m.world(&w.boat) + vec2(0.0, -16.0 - t * 10.0));
        let fade = ((1.0 - t) * 3.0).min(1.0);
        let a = (255.0 * fade) as u8;
        let see = |c: Color| Color::rgba(c.r, c.g, c.b, a);
        match p.skill {
            Some(s) => {
                let line = format!("{} {}", s.short(), m.skills.level(s));
                let wide = 8.0 * line.len() as f32;
                let x = (at.x - wide * 0.5).floor();
                d.rect(
                    Rect::new(x - 2.0, at.y - 2.0, wide + 3.0, 11.0),
                    Color::rgba(PANEL.r, PANEL.g, PANEL.b, (200.0 * fade) as u8),
                )
                .tag("grew", p.who);
                d.text(vec2(x, at.y), line, see(FIRE2)).tag("grew", p.who);
                // Sparks flying up and out.
                for k in 0..6u32 {
                    let h = hash3(p.who, k, 0x5AB);
                    let out = (h % 24) as f32 - 12.0;
                    let up = 4.0 + ((h >> 8) % 12) as f32;
                    let q = fl(m.world(&w.boat) + vec2(out * t * 1.6, -6.0 - up * t * 2.0));
                    d.rect(
                        Rect::new(q.x, q.y, 1.0, 1.0),
                        see(if k % 2 == 0 { FIRE2 } else { WHITE }),
                    )
                    .tag("grew_spark", p.who);
                }
            }
            None => heart(d, at + vec2(-2.0, 0.0), see(ROOF2), "friends", p.who),
        }
    }
}

/// The two take turns, a bubble with a little picture over whoever speaks.
fn talk(w: &World, d: &mut DrawList, m: &Member, o: &Member) {
    let turn = (w.tick + u64::from(m.id) * 31) / 100;
    // A breath between one and the next.
    if (w.tick + u64::from(m.id) * 31) % 100 > 82 {
        return;
    }
    let who = if turn.is_multiple_of(2) { m } else { o };
    let p = fl(who.world(&w.boat) + crate::chores_draw::seat(who)) + vec2(-1.0, -20.0);
    let id = m.id;
    let r = Rect::new(p.x, p.y, 13.0, 9.0);
    d.rect(Rect::new(r.x + 1.0, r.y - 1.0, r.w - 2.0, r.h + 2.0), INK)
        .tag("talk", id);
    d.rect(Rect::new(r.x - 1.0, r.y + 1.0, r.w + 2.0, r.h - 2.0), INK)
        .tag("talk", id);
    d.rect(r, INK).tag("talk", id);
    d.rect(Rect::new(r.x + 1.0, r.y, r.w - 2.0, r.h), WHITE)
        .tag("talk", id);
    d.rect(Rect::new(r.x, r.y + 1.0, r.w, r.h - 2.0), WHITE)
        .tag("talk", id);
    d.rect(Rect::new(r.x + 2.0, r.bottom(), 3.0, 1.0), WHITE)
        .tag("talk", id);
    d.rect(Rect::new(r.x + 2.0, r.bottom() + 1.0, 1.0, 1.0), WHITE)
        .tag("talk", id);
    let warm = growth::close(&w.growth.bonds, m.id, o.id);
    let what = hash3(id, turn as u32, 0x7A1C) % if warm >= Close::Friends { 8 } else { 7 };
    let mut put = |x: f32, y: f32, wd: f32, h: f32, c: Color| {
        d.rect(Rect::new(r.x + x, r.y + y, wd, h), c)
            .tag("talk", id);
    };
    match what {
        // A fish.
        0 => {
            put(3.0, 3.0, 6.0, 3.0, WATER2);
            put(9.0, 2.0, 1.0, 5.0, WATER2);
            put(4.0, 4.0, 1.0, 1.0, INK);
        }
        // The sun.
        1 => {
            put(5.0, 2.0, 3.0, 5.0, FIRE1);
            put(4.0, 3.0, 5.0, 3.0, FIRE1);
            put(6.0, 1.0, 1.0, 7.0, FIRE1);
            put(3.0, 4.0, 7.0, 1.0, FIRE1);
        }
        // A tune.
        2 => {
            put(4.0, 5.0, 2.0, 2.0, INK);
            put(5.0, 1.0, 1.0, 4.0, INK);
            put(8.0, 4.0, 2.0, 2.0, INK);
            put(9.0, 1.0, 1.0, 4.0, INK);
            put(5.0, 1.0, 5.0, 1.0, INK);
        }
        // A tree on the bank.
        3 => {
            put(5.0, 1.0, 3.0, 2.0, LEAF2);
            put(4.0, 3.0, 5.0, 2.0, LEAF2);
            put(6.0, 5.0, 1.0, 3.0, WOOD1);
        }
        // Something to eat.
        4 => {
            put(3.0, 5.0, 7.0, 2.0, WOOD2);
            put(4.0, 3.0, 5.0, 2.0, ROOF2);
            put(5.0, 1.0, 1.0, 1.0, STONE3);
            put(7.0, 1.0, 1.0, 1.0, STONE3);
        }
        // A laugh.
        5 => {
            put(4.0, 2.0, 1.0, 2.0, INK);
            put(8.0, 2.0, 1.0, 2.0, INK);
            put(3.0, 5.0, 1.0, 1.0, INK);
            put(4.0, 6.0, 5.0, 1.0, INK);
            put(9.0, 5.0, 1.0, 1.0, INK);
        }
        // Three dots.
        6 => {
            put(3.0, 4.0, 1.0, 1.0, INK);
            put(6.0, 4.0, 1.0, 1.0, INK);
            put(9.0, 4.0, 1.0, 1.0, INK);
        }
        _ => heart(d, vec2(r.x + 4.0, r.y + 2.0), ROOF2, "talk", id),
    }
}

pub const WIDE: f32 = 440.0;
/// The height of each of the crew on the page.
const ROW: f32 = 38.0;
/// The most the page shows at once; up and down for the rest.
const SHOWN: usize = 7;
/// Where the skills start, and how wide each column is.
const LEFT: f32 = 100.0;
const COL: f32 = 48.0;

pub fn panel(w: &World) -> Rect {
    let rows = w.crew.len().clamp(1, SHOWN);
    let tall = 34.0 + ROW * rows as f32 + 16.0;
    Rect::new(
        ((VIEW_W - WIDE) * 0.5).floor(),
        ((VIEW_H - tall) * 0.5 + 8.0).floor(),
        WIDE,
        tall,
    )
}

/// How many of the crew the page has turned past.
fn skip(w: &World) -> usize {
    (w.journal_skip as usize).min(most_skip(w))
}

/// The most it can: until the last of them is at the foot.
pub fn most_skip(w: &World) -> usize {
    w.crew.len().saturating_sub(SHOWN)
}

/// The crew's page: everyone aboard, how good each is at what, and who their
/// friends are.
pub fn page(w: &World, d: &mut DrawList, head: impl Fn(&mut DrawList, Rect)) {
    let p = panel(w);
    d.rect(p, BOOK).tag("journal", 0);
    d.rect_outline(p, WOOD3).tag("journal", 0);
    head(d, p);
    for (k, s) in Skill::ALL.into_iter().enumerate() {
        let x = p.x + LEFT + COL * k as f32;
        d.text(vec2(x, p.y + 20.0), s.short(), FIELD3)
            .tag("crew_head", k as u32);
    }
    for (row, m) in w.crew.iter().skip(skip(w)).take(SHOWN).enumerate() {
        let y = p.y + 34.0 + ROW * row as f32;
        let id = m.id;
        if row % 2 == 0 {
            d.rect(
                Rect::new(p.x + 2.0, y - 2.0, p.w - 4.0, ROW),
                Color::rgba(255, 255, 255, 8),
            )
            .tag("crew_row", id);
        }
        figure(
            d,
            vec2(p.x + 12.0, y + 9.0),
            m.look,
            Pose::STAND,
            "crew_page",
            id,
        );
        d.text(vec2(p.x + 22.0, y), m.name(), WHITE)
            .tag("crew_page", id);
        let knack = growth::knack(m);
        for (k, s) in Skill::ALL.into_iter().enumerate() {
            let x = p.x + LEFT + COL * k as f32;
            let level = m.skills.level(s);
            for n in 0..TOP {
                let pip = Rect::new(x + 7.0 * f32::from(n), y + 1.0, 5.0, 5.0);
                d.rect(pip, STONE0).tag("crew_pip", id);
                if n < level {
                    let top = level == TOP;
                    d.rect(pip, if top { FIRE2 } else { FIELD3 })
                        .tag("crew_pip", id);
                } else if n == level {
                    let part = (5.0 * m.skills.along(s)).floor();
                    if part > 0.0 {
                        d.rect(Rect::new(pip.x, pip.y, part, 5.0), FIELD1)
                            .tag("crew_pip", id);
                    }
                }
            }
            // A line under what they take to by nature.
            if s == knack {
                d.rect(Rect::new(x, y + 8.0, 33.0, 1.0), FIRE1)
                    .tag("crew_knack", id);
            }
        }
        let title = m
            .skills
            .best()
            .map_or("a hand aboard", |(s, _)| s.title())
            .to_string();
        d.text(vec2(p.x + 22.0, y + 12.0), title, SAND2)
            .tag("crew_page", id);
        let friends = growth::friends(w, m);
        let x = p.x + LEFT + 40.0;
        if !friends.is_empty() {
            // As many as fit, the closest first.
            let room = ((p.right() - 8.0 - x) / 8.0) as usize;
            let mut names = String::new();
            for (k, (o, _)) in friends.iter().enumerate() {
                let left = friends.len() - k;
                let more = format!(" +{left}");
                let next = names.len() + 1 + o.name().len();
                if next + if left > 1 { more.len() } else { 0 } > room {
                    names.push_str(&more);
                    break;
                }
                if k > 0 {
                    names.push(' ');
                }
                names.push_str(o.name());
            }
            let red = if friends[0].1 == Close::Dear {
                ROOF2
            } else {
                ROOF1
            };
            heart(d, vec2(x - 9.0, y + 14.0), red, "crew_page", id);
            d.text(vec2(x, y + 12.0), names, STONE3)
                .tag("crew_friends", id);
        }
        let (line, color) = match w.wishes.of(m.id) {
            Some(wish) => (format!("would love {}", wish.words(w)), BLOOM1),
            None if m.glad > 0 && crate::midwinter::given(w) => {
                ("glad of a present".to_string(), FIRE2)
            }
            None if m.glad > 0 => ("glad: a wish came true".to_string(), FIRE2),
            None => (String::new(), STONE3),
        };
        d.text(vec2(p.x + 22.0, y + 23.0), line, color)
            .tag("crew_wish", id);
    }
    let foot = if w.crew.len() > SHOWN {
        "THE LINE IS WHAT THEY TAKE TO.  UP AND DOWN FOR MORE"
    } else {
        "THE LINE IS WHAT THEY TAKE TO BY NATURE"
    };
    d.text(vec2(p.x + 8.0, p.bottom() - 13.0), foot, STONE3)
        .tag("crew_foot", 0);
}
