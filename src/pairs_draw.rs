//! How rooms that work together show: a link drawn between them in build
//! mode, what a piece would make where the cursor is, and the boat's page of
//! the book.

use engine::prelude::*;

use crate::boat::Room;
use crate::build::Tool;
use crate::colors::*;
use crate::crew::Spot;
use crate::draw::{BOOK, fl};
use crate::pairs::{self, Pair};
use crate::{VIEW_H, VIEW_W, World};

fn middle(w: &World, s: Spot) -> Vec2 {
    fl(w.boat.cell_rect(s.1, s.2).center() - vec2(0.0, crate::boat_draw::lift(s.0)))
}

/// A link from one piece to the other: a dotted line with a knot at its middle.
fn link(d: &mut DrawList, a: Vec2, b: Vec2, c: Color, id: u32) {
    let n = 6;
    for k in 0..=n {
        let p = fl(a + (b - a) * (k as f32 / n as f32));
        d.rect(Rect::new(p.x - 1.0, p.y - 1.0, 3.0, 3.0), INK)
            .tag("pair_link", id);
    }
    for k in 0..=n {
        let p = fl(a + (b - a) * (k as f32 / n as f32));
        d.rect(Rect::new(p.x, p.y, 1.0, 1.0), c)
            .tag("pair_link", id);
    }
    let m = fl((a + b) * 0.5);
    d.rect(Rect::new(m.x - 2.0, m.y - 2.0, 5.0, 5.0), INK)
        .tag("pair_link", id);
    d.rect(Rect::new(m.x - 1.0, m.y - 1.0, 3.0, 3.0), c)
        .tag("pair_link", id);
}

/// A crescent over a bed that is quiet, or would be.
fn hush(d: &mut DrawList, at: Vec2, c: Color, id: u32) {
    let p = fl(at + vec2(2.0, -8.0));
    d.rect(Rect::new(p.x - 1.0, p.y - 1.0, 7.0, 7.0), INK)
        .tag("pair_link", id);
    for (x, y, w, h) in [
        (1.0, 0.0, 3.0, 1.0),
        (0.0, 1.0, 2.0, 3.0),
        (1.0, 4.0, 3.0, 1.0),
    ] {
        d.rect(Rect::new(p.x + x, p.y + y, w, h), c)
            .tag("pair_link", id);
    }
}

/// In build mode, over the boat as planned: the pairs on this floor, and those
/// the piece in hand would make where the cursor is.
pub fn links(w: &World, d: &mut DrawList, planned: &crate::boat::Boat) {
    let f = w.build.floor;
    for (k, (p, a, b)) in pairs::all(planned).into_iter().enumerate() {
        if a.0 != f {
            continue;
        }
        if p == Pair::QuietBed {
            hush(d, middle(w, a), STONE3, k as u32);
        } else {
            link(d, middle(w, a), middle(w, b), FIELD3, k as u32);
        }
    }
    let Some((s, room)) = in_hand(w, planned) else {
        return;
    };
    let blink = (w.tick / 15).is_multiple_of(2);
    let c = if blink { WHITE } else { FIRE2 };
    for (k, (p, other)) in pairs::would_make(planned, room, s).into_iter().enumerate() {
        if p == Pair::QuietBed {
            hush(d, middle(w, s), c, 200 + k as u32);
        } else {
            link(d, middle(w, s), middle(w, other), c, 200 + k as u32);
        }
    }
}

/// The room in hand and where it would go, if it may.
fn in_hand(w: &World, planned: &crate::boat::Boat) -> Option<(Spot, Room)> {
    let Tool::Room(room) = w.build.tool() else {
        return None;
    };
    let (f, (c, r)) = (w.build.floor, w.build.cursor);
    crate::build::place_ok(planned, &w.river, w.build.tool(), f, c, r)
        .is_ok()
        .then_some(((f, c, r), room))
}

/// Whether the piece in hand would make a pair where it is.
pub fn makes(w: &World, planned: &crate::boat::Boat) -> bool {
    in_hand(w, planned).is_some_and(|(s, room)| !pairs::would_make(planned, room, s).is_empty())
}

/// What the piece in hand would make, or spoil, for the bar's line.
pub fn line(w: &World, planned: &crate::boat::Boat) -> Option<(String, Color)> {
    let (s, room) = in_hand(w, planned)?;
    let makes = pairs::would_make(planned, room, s);
    match makes[..] {
        [] => {}
        [(p, _)] => return Some((format!("a {}: {}", p.name(), p.does()), FIELD3)),
        [(p, _), (q, _), ..] => {
            return Some((format!("a {} and a {}", p.name(), q.name()), FIELD3));
        }
    }
    match pairs::would_wake(planned, room, s).len() {
        0 => {}
        1 => return Some(("too close to a quiet bed: it will be noisy".into(), FIRE1)),
        n => return Some((format!("too close to {n} quiet beds"), FIRE1)),
    }
    // What to look for a place beside.
    wants(room).map(|t| (t.to_string(), STONE3))
}

/// A hint of what a room likes beside it.
fn wants(r: Room) -> Option<&'static str> {
    Some(match r {
        Room::Stove => "two meals a day for four; likes a table by it",
        Room::Table => "the crew eat round it; put it by a stove",
        Room::Planter => "grows food, faster up top or by a barrel",
        Room::Workbench => "leaks fixed faster; likes a woodpile by it",
        Room::Bed => "crew sleep here; best away from the noise",
        Room::Tub => "a good soak; warm beside a stove",
        Room::Shelf => "they learn from it, more by a lantern",
        Room::Flowers => "cheers everyone; the bees like a planter by it",
        _ => return None,
    })
}

pub const WIDE: f32 = 440.0;
const ROW: f32 = 23.0;

pub fn panel() -> Rect {
    let tall = 36.0 + ROW * Pair::ALL.len() as f32 + 16.0;
    Rect::new(
        ((VIEW_W - WIDE) * 0.5).floor(),
        ((VIEW_H - tall) * 0.5 + 10.0).floor(),
        WIDE,
        tall,
    )
}

/// The two pieces of a pair, small, side by side.
fn icon(d: &mut DrawList, at: Vec2, p: Pair, id: u32) {
    let (a, b) = match p {
        Pair::Galley => (Room::Stove, Room::Table),
        Pair::Larder => (Room::Stove, Room::Pantry),
        Pair::Garden => (Room::Planter, Room::Barrel),
        Pair::Livewell => (Room::Fishing, Room::Barrel),
        Pair::Workshop => (Room::Workbench, Room::Woodpile),
        Pair::CommonRoom => (Room::Table, Room::Lantern),
        Pair::GuestRoom => (Room::Bunk, Room::Lantern),
        Pair::Crosstrees => (Room::Sail, Room::Lookout),
        Pair::QuietBed => (Room::Bed, Room::Deck),
        Pair::HotBath => (Room::Tub, Room::Stove),
        Pair::Nook => (Room::Shelf, Room::Lantern),
        Pair::Bees => (Room::Planter, Room::Flowers),
    };
    for (k, room) in [a, b].into_iter().enumerate() {
        let r = Rect::new(at.x + 17.0 * k as f32, at.y, 16.0, 16.0);
        d.rect(r, WOOD2).tag("pair_icon", id);
        let name = match room {
            Room::Stove => ("stove", 0),
            Room::Table => ("table", 0),
            Room::Pantry => ("pantry", 0),
            Room::Planter => ("planter", 3),
            Room::Barrel => ("barrel", 1),
            Room::Fishing => ("fishing", 0),
            Room::Workbench => ("workbench", 0),
            Room::Woodpile => ("woodpile", 0),
            Room::Lantern => ("lantern", 0),
            Room::Bunk => ("bunk", 0),
            Room::Lookout => ("lookout", 0),
            Room::Bed => ("bed", 0),
            Room::Tub => ("tub", 0),
            Room::Shelf => ("shelf", 0),
            Room::Flowers => ("flowerbox", 0),
            _ => ("", 0),
        };
        if !name.0.is_empty() {
            d.sprite(name.0, vec2(r.x, r.y))
                .frame(name.1)
                .tag("pair_icon", id);
        } else if room == Room::Sail {
            d.rect(Rect::new(r.x + 5.0, r.y + 1.0, 1.0, 14.0), WOOD0)
                .tag("pair_icon", id);
            for i in 0..6 {
                d.rect(
                    Rect::new(r.x + 6.0, r.y + 2.0 + 2.0 * i as f32, 6.0, 2.0),
                    if i % 3 == 1 { ROOF2 } else { CLOTH2 },
                )
                .tag("pair_icon", id);
            }
        } else {
            d.text(vec2(r.x + 4.0, r.y + 3.0), "z", WHITE)
                .tag("pair_icon", id);
        }
    }
}

/// The boat's page: every way rooms work together, and how many of each the
/// boat has.
pub fn page(w: &World, d: &mut DrawList, head: impl Fn(&mut DrawList, Rect)) {
    let p = panel();
    d.rect(p, BOOK).tag("journal", 0);
    d.rect_outline(p, WOOD3).tag("journal", 0);
    head(d, p);
    let has = Pair::ALL
        .iter()
        .filter(|&&k| pairs::count(&w.boat, k) > 0)
        .count();
    d.text(
        vec2(p.x + 8.0, p.y + 20.0),
        format!("ROOMS THAT WORK TOGETHER  {has} OF {}", Pair::ALL.len()),
        FIELD3,
    )
    .tag("pairs_head", 0);
    for (i, k) in Pair::ALL.into_iter().enumerate() {
        let y = p.y + 34.0 + ROW * i as f32;
        let id = i as u32;
        let n = pairs::count(&w.boat, k);
        icon(d, vec2(p.x + 8.0, y + 1.0), k, id);
        let what = k.takes();
        d.text(
            vec2(p.x + 48.0, y),
            format!("{}{}", what[..1].to_uppercase(), &what[1..]),
            if n > 0 { WHITE } else { STONE3 },
        )
        .tag("pairs_row", id);
        d.text(
            vec2(p.x + 48.0, y + 11.0),
            k.does(),
            if n > 0 { FIELD3 } else { STONE3 },
        )
        .tag("pairs_row", id);
        let right = match n {
            0 => "none yet".to_string(),
            1 => k.name().to_uppercase(),
            n => format!("{} x{n}", k.name().to_uppercase()),
        };
        d.text(
            vec2(p.right() - 8.0 - 8.0 * right.len() as f32, y + 6.0),
            right,
            if n > 0 { FIRE2 } else { STONE2 },
        )
        .tag("pairs_count", id);
    }
    d.text(
        vec2(p.x + 8.0, p.bottom() - 13.0),
        "SIDE BY SIDE: TOUCHING ON ONE FLOOR, CORNERS TOO",
        STONE3,
    )
    .tag("pairs_foot", 0);
}
