//! How passengers and parcels look: waiting on the quays, on the crates, in
//! someone's arms, on their way home; and their page of the book.

use engine::prelude::*;

use crate::boat_draw::lift;
use crate::colors::*;
use crate::draw::{BOOK, fl};
use crate::fares::{self, Gone, Load, Offer, Parcel, Place, Rider, Trade, WAVES, What};
use crate::figure_draw::{Pose, figure, shadow};
use crate::river::MILE;
use crate::towns::{self, Town};
use crate::{VIEW_H, VIEW_W, World};

/// The color of a trade's hat, so a passenger is told from the crew.
fn hat(t: Trade) -> (Color, Color) {
    match t {
        Trade::Fiddler => (ROOF1, ROOF2),
        Trade::Cook => (SNOW1, WHITE),
        Trade::Angler => (LEAF1, LEAF3),
        Trade::Carpenter => (WOOD1, WOOD3),
        Trade::Gardener => (FIELD2, FIELD3),
        Trade::Doctor => (STONE0, STONE2),
        Trade::Painter => (WATER2, WATER4),
        Trade::Sailor => (WATER0, SNOW2),
        Trade::Teacher => (ROOF0, STONE1),
        Trade::Merchant => (FIRE0, FIRE1),
    }
}

/// A passenger's hat, and by day out of the rain only.
pub fn wear(d: &mut DrawList, p: Vec2, t: Trade, id: u32) {
    let (dark, light) = hat(t);
    let mut put = |x: f32, y: f32, w: f32, h: f32, c: Color| {
        d.rect(Rect::new(p.x + x, p.y + y, w, h), c)
            .tag("guest_hat", id);
    };
    match t {
        // A cook's tall cap, a sailor's flat one, and brims for the rest.
        Trade::Cook => {
            put(-2.0, -4.0, 5.0, 1.0, dark);
            put(-3.0, -7.0, 7.0, 3.0, light);
        }
        Trade::Sailor => {
            put(-3.0, -5.0, 7.0, 2.0, light);
            put(-3.0, -4.0, 7.0, 1.0, dark);
        }
        _ => {
            put(-4.0, -4.0, 9.0, 1.0, dark);
            put(-2.0, -6.0, 5.0, 2.0, light);
            put(-2.0, -5.0, 5.0, 1.0, dark);
        }
    }
}

/// The bag a passenger travels with, at `at` by its middle.
fn bag(d: &mut DrawList, at: Vec2, look: u32, id: u32) {
    let (dark, light) = [(WOOD0, WOOD2), (ROOF0, ROOF1), (WATER0, WATER2)][(look % 3) as usize];
    d.rect(Rect::new(at.x - 3.0, at.y - 2.0, 6.0, 5.0), dark)
        .tag("guest_bag", id);
    d.rect(Rect::new(at.x - 3.0, at.y - 2.0, 6.0, 1.0), light)
        .tag("guest_bag", id);
    d.rect(Rect::new(at.x - 1.0, at.y - 3.0, 2.0, 1.0), dark)
        .tag("guest_bag", id);
    d.rect(Rect::new(at.x, at.y, 1.0, 1.0), FIRE2)
        .tag("guest_bag", id);
}

/// What a passenger carries as they come and go, drawn with the crew.
pub fn luggage(d: &mut DrawList, r: &Rider, p: Vec2) {
    if r.stage != fares::Stage::Aboard {
        bag(d, p + vec2(6.0, 4.0), r.m.look, r.m.id);
    }
}

/// A parcel, `at` its middle, the bees about their hive and the hens restless.
pub fn parcel(d: &mut DrawList, at: Vec2, kind: Parcel, tick: u64, tag: &'static str, id: u32) {
    let frame = Parcel::ALL.iter().position(|&k| k == kind).unwrap_or(0) as u32;
    let hop = f32::from(u8::from(kind == Parcel::Hens && (tick / 9) % 23 == 3));
    d.sprite("parcel", at - vec2(0.0, hop))
        .frame(frame)
        .tag(tag, id);
    if kind == Parcel::Bees {
        for k in 0..3u32 {
            let t = tick as f32 * 0.07 + k as f32 * 2.1 + id as f32;
            let b = fl(at + vec2(trig::sin(t) * 8.0, trig::cos(t * 1.37) * 5.0 - 3.0));
            d.rect(Rect::new(b.x, b.y, 1.0, 1.0), FIRE2).tag("bee", id);
        }
    }
}

/// The parcels standing on the crates of floor `f`.
pub fn on_floor(w: &World, d: &mut DrawList, f: u8, off: Vec2) {
    for l in &w.fares.loads {
        if l.place != Place::Crate || l.spot.0 != f {
            continue;
        }
        let r = w.boat.cell_rect(l.spot.1, l.spot.2);
        let at = fl(r.center() + vec2(0.0, -lift(f) - 3.0) + off);
        d.rect(Rect::new(at.x - 4.0, at.y + 5.0, 11.0, 2.0), INK)
            .blend(Blend::Darker)
            .tag("parcel_shadow", l.offer);
        if l.kind == Parcel::Goat {
            goat(w, d, l, at, off);
        } else {
            parcel(d, at, l.kind, w.tick, "parcel", l.offer);
        }
    }
}

/// A goat has its hay on the crate and strays about the deck by day; at night
/// and in the wet it lies down beside it.
fn goat(w: &World, d: &mut DrawList, l: &Load, hay: Vec2, off: Vec2) {
    let f = l.spot.0;
    let id = l.offer;
    for (x, y, wd, h, c) in [
        (-5.0, 0.0, 10.0, 5.0, FIELD2),
        (-4.0, -2.0, 8.0, 2.0, FIELD3),
        (-6.0, 3.0, 2.0, 1.0, FIELD3),
        (3.0, 1.0, 1.0, 3.0, FIELD1),
        (-2.0, 2.0, 3.0, 1.0, FIELD1),
    ] {
        d.rect(Rect::new(hay.x + x, hay.y + y, wd, h), c)
            .tag("hay", id);
    }
    let yard = crate::comforts::yard(&w.boat, l.spot);
    if yard.is_empty() {
        parcel(d, hay - vec2(0.0, 6.0), l.kind, w.tick, "goat", id);
        return;
    }
    let (p, right, frame) = if w.night() || w.weather().wet() {
        let (x, y) = yard[id as usize % yard.len()];
        let p = w.boat.cell_rect(x, y).center() - vec2(0.0, lift(f));
        (p, id.is_multiple_of(2), 3)
    } else {
        let (p, going, right, into) = crate::comforts::stray(w, f, &yard, id);
        let frame = if going {
            (w.tick / 8 % 2) as u32
        } else {
            2 * u32::from((into / 40) % 4 < 2)
        };
        (p, right, frame)
    };
    let p = fl(p + off);
    d.rect(Rect::new(p.x - 5.0, p.y + 3.0, 11.0, 2.0), INK)
        .blend(Blend::Darker)
        .tag("goat_shadow", id);
    d.sprite("goat", p)
        .frame(frame)
        .flip_x(!right)
        .tag("goat", id);
}

/// The towns near the camera whose quays may show.
fn near(w: &World) -> Vec<Town> {
    towns::grounds(w.river.seed, w.camera.x - 40.0, w.camera.x + VIEW_W + 40.0)
}

/// Those waiting on the quays for a ride, the parcels beside them, and those
/// set down on their way home.
pub fn quays(w: &World, d: &mut DrawList) {
    for t in near(w) {
        // They look out for the boat, and wave as it comes in with room.
        let close = (w.boat.center().x - t.x).abs() < 300.0;
        let room = fares::free_bunks(w) > 0 && !w.fares.no_riders;
        for o in fares::waiting(w, t.n) {
            let p = fl(fares::stand(w, &t, o.along));
            waits(w, d, &o, p, close && room);
        }
        for l in &w.fares.loads {
            if l.place == Place::Quay && l.from == t.n {
                let o = fares::offers(w.river.seed, t.n)
                    .into_iter()
                    .find(|o| o.id == l.offer);
                if let Some(o) = o {
                    waits(w, d, &o, fl(fares::stand(w, &t, o.along)), false);
                }
            }
        }
    }
    for (k, g) in w.fares.gone.iter().enumerate() {
        home(w, d, g, k as u32);
    }
}

fn waits(w: &World, d: &mut DrawList, o: &Offer, p: Vec2, wave: bool) {
    match o.what {
        What::Rider { trade, look, .. } => {
            let up = (w.tick / 14 + u64::from(o.id)).is_multiple_of(2);
            crate::wildlife::person(d, p, look, wave.then_some(up), 0.0, "waiting", o.id);
            wear(d, p, trade, o.id);
            bag(d, p + vec2(-6.0, 5.0), look, o.id);
        }
        What::Parcel(kind) => {
            d.rect(Rect::new(p.x - 4.0, p.y + 5.0, 11.0, 2.0), INK)
                .blend(Blend::Darker)
                .tag("parcel_shadow", o.id);
            parcel(d, p, kind, w.tick, "waiting_parcel", o.id);
        }
    }
}

/// Someone set down: a wave to the boat, then home with their bag.
fn home(w: &World, d: &mut DrawList, g: &Gone, id: u32) {
    let p = fl(g.at);
    let up = (w.tick / 12).is_multiple_of(2);
    let waving = g.age < WAVES;
    if waving {
        crate::wildlife::person(d, p, g.look, Some(up), 0.0, "set_down", id);
    } else {
        shadow(d, p, "set_down", id);
        let pose = Pose {
            step: 1 + ((w.tick / 8) % 2) as u32,
            ..Pose::STAND
        };
        figure(d, p, g.look, pose, "set_down", id);
    }
    wear(d, p, g.trade, id);
    bag(d, p + vec2(-6.0, 4.0), g.look, id);
}

/// A parcel in the arms of one of the crew, held before them.
pub fn in_arms(w: &World, d: &mut DrawList, l: &Load, p: Vec2) {
    parcel(d, p + vec2(1.0, -10.0), l.kind, w.tick, "parcel", l.offer);
}

pub const WIDE: f32 = 440.0;

/// One line of the page: what it says on the left and on the right.
struct Line {
    left: String,
    right: String,
    color: Color,
    icon: Option<What>,
}

impl Line {
    fn words(left: String, color: Color) -> Line {
        Line {
            left,
            right: String::new(),
            color,
            icon: None,
        }
    }
}

/// The most passengers and parcels the page lists one by one.
const LISTED: usize = 4;
/// And with many of both, so the page stays on the screen.
const LISTED_LONG: usize = 3;

fn lines(w: &World) -> Vec<Line> {
    let f = &w.fares;
    let mut out = Vec::new();
    let x = w.boat.center().x;
    let miles = |n: u32| towns::of(w.river.seed, n).map_or(0.0, |t| ((t.x - x) / MILE).max(0.0));
    let place = |n: u32| fares::town_name(w, n).to_uppercase();
    out.push(Line {
        right: format!(
            "{} OF {} BUNKS, {} OF {} CRATES",
            f.riders.len(),
            w.boat.count(crate::boat::Room::Bunk),
            f.loads.len(),
            w.boat.count(crate::boat::Room::Crate)
        ),
        ..Line::words("ABOARD".into(), FIELD3)
    });
    if f.riders.is_empty() && f.loads.is_empty() {
        out.push(Line::words(
            "Nobody yet. A guest bunk takes a passenger, a crate a parcel.".into(),
            STONE3,
        ));
    }
    let listed = if f.riders.len().min(LISTED + 1) + f.loads.len().min(LISTED + 1) > 7 {
        LISTED_LONG
    } else {
        LISTED
    };
    for r in f.riders.iter().take(listed) {
        let tip = r.tip();
        let more = if tip > 0 {
            format!("+{tip}")
        } else {
            String::new()
        };
        out.push(Line {
            left: format!("{}, {}", r.m.name(), r.trade.a()),
            right: format!("{} {:.1} MI  {}{more}", place(r.to), miles(r.to), r.fare),
            color: WHITE,
            icon: Some(What::Rider {
                trade: r.trade,
                name: 0,
                look: r.m.look,
            }),
        });
        out.push(Line::words(format!("  {}", r.trade.does()), STONE3));
    }
    for l in f.loads.iter().take(listed) {
        out.push(Line {
            left: l.kind.name().trim_start_matches("a ").to_string(),
            right: format!("{} {:.1} MI  {}", place(l.to), miles(l.to), l.pays),
            color: WHITE,
            icon: Some(What::Parcel(l.kind)),
        });
    }
    let more = f.riders.len().saturating_sub(listed) + f.loads.len().saturating_sub(listed);
    if more > 0 {
        out.push(Line::words(format!("and {more} more"), STONE3));
    }
    out.push(Line::words(String::new(), WHITE));
    let t = towns::here(w).unwrap_or_else(|| towns::ahead(w.river.seed, x));
    out.push(Line {
        right: if towns::here(w).is_some() {
            "HERE".into()
        } else {
            format!("{:.1} MI", miles(t.n))
        },
        ..Line::words(format!("WAITING AT {}", t.name.to_uppercase()), FIELD3)
    });
    let waiting = fares::waiting(w, t.n);
    if waiting.is_empty() {
        out.push(Line::words("Nobody is left on the quay.".into(), STONE3));
    }
    for o in waiting {
        let left = match o.what {
            What::Rider { trade, name, .. } => format!(
                "{}, {}",
                fares::GUESTS[name as usize % fares::GUESTS.len()],
                trade.a()
            ),
            What::Parcel(k) => k.name().trim_start_matches("a ").to_string(),
        };
        out.push(Line {
            left,
            right: format!("{}  {}", place(o.to), o.pays),
            color: SNOW1,
            icon: Some(o.what),
        });
    }
    out.push(Line::words(String::new(), WHITE));
    out.push(Line::words(
        format!(
            "{} passengers and {} parcels so far, for {} coins.",
            f.carried, f.delivered, f.earned
        ),
        STONE3,
    ));
    out
}

const ROW: f32 = 12.0;

/// The page's panel, as tall as what it has to say.
pub fn panel(w: &World) -> Rect {
    let tall = 22.0 + ROW * lines(w).len() as f32 + 4.0 + 2.0 * 18.0 + 16.0;
    Rect::new(
        ((VIEW_W - WIDE) * 0.5).floor(),
        ((VIEW_H - tall) * 0.5 + 8.0).floor(),
        WIDE,
        tall,
    )
}

/// The page's two choices: whether to take passengers, and parcels.
pub fn choice_rect(w: &World, i: usize) -> Rect {
    let p = panel(w);
    Rect::new(
        p.x + 8.0,
        p.bottom() - 16.0 - 18.0 * (2 - i) as f32,
        p.w - 16.0,
        17.0,
    )
}

/// The page of passengers and parcels.
pub fn page(w: &World, d: &mut DrawList, head: impl Fn(&mut DrawList, Rect)) {
    let p = panel(w);
    d.rect(p, BOOK).tag("journal", 0);
    d.rect_outline(p, WOOD3).tag("journal", 0);
    head(d, p);
    for (k, line) in lines(w).into_iter().enumerate() {
        let id = k as u32;
        let y = p.y + 21.0 + ROW * k as f32;
        let x = p.x + if line.icon.is_some() { 24.0 } else { 8.0 };
        match line.icon {
            Some(What::Rider { trade, look, .. }) => {
                let at = vec2(p.x + 14.0, y + 5.0);
                let clip = Pose::STAND;
                figure(d, at, look, clip, "fares_icon", id);
                wear(d, at, trade, id);
            }
            Some(What::Parcel(kind)) => {
                parcel(d, vec2(p.x + 14.0, y + 4.0), kind, 0, "fares_icon", id);
            }
            None => {}
        }
        d.text(vec2(x, y), line.left, line.color)
            .tag("fares_line", id);
        if !line.right.is_empty() {
            let rx = p.right() - 8.0 - 8.0 * line.right.len() as f32;
            d.text(vec2(rx, y), line.right, FIRE2)
                .tag("fares_right", id);
        }
    }
    let f = &w.fares;
    for (i, (what, no)) in [("PASSENGERS", f.no_riders), ("PARCELS", f.no_loads)]
        .into_iter()
        .enumerate()
    {
        let r = choice_rect(w, i);
        let on = usize::from(f.pick % 2) == i;
        if on {
            d.rect(r, INK).tag("fares_choice", i as u32);
            d.rect_outline(r, FIRE2).tag("fares_choice", i as u32);
        }
        let line = if no {
            format!("{what}: LEAVE THEM ON THE QUAY")
        } else {
            format!("{what}: TAKE ON WHAT THERE IS ROOM FOR")
        };
        d.text(
            vec2(r.x + 6.0, r.y + 5.0),
            line,
            if on { WHITE } else { STONE3 },
        )
        .tag("fares_choice", i as u32);
    }
    d.text(
        vec2(p.x + 8.0, p.bottom() - 12.0),
        "{a} OR A TAP CHANGES IT.",
        STONE3,
    )
    .tag("fares_foot", 0);
}

/// Up and down, {a} and taps on the page. Returns whether it used the press.
pub fn page_input(w: &mut World, input: &Input, pressed: &Input) -> bool {
    if pressed.up || pressed.down {
        w.fares.pick = (w.fares.pick + 1) % 2;
        return true;
    }
    let tapped = pressed
        .mouse_left
        .then(|| World::screen_pointer(input))
        .flatten()
        .and_then(|p| (0..2).find(|&i| choice_rect(w, i).contains(p)));
    if let Some(i) = tapped {
        w.fares.pick = i as u8;
    }
    if tapped.is_none() && !pressed.a {
        return false;
    }
    if w.fares.pick.is_multiple_of(2) {
        w.fares.no_riders = !w.fares.no_riders;
    } else {
        w.fares.no_loads = !w.fares.no_loads;
    }
    true
}
