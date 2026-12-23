//! What each of the crew would love: a bed away from the noise, a bath, a dish
//! nobody has cooked yet, a pike on their line, a friend. One at a time, and
//! nobody is cross without it. Some come true by themselves in time; most are
//! something the player can build, buy or cook for them. Someone whose wish
//! has come true is glad for a few days, and works a little quicker.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::boat::Room;
use crate::cooking::Dish;
use crate::crew::{Job, Member};
use crate::fish::Kind;
use crate::growth::{self, Close, Pop, Skill};
use crate::pairs::{self, Pair};
use crate::river::hash3;
use crate::{Event, World};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Wish {
    /// A night in a bed away from the noise.
    Quiet,
    /// A night a floor up.
    Upstairs,
    /// A piece on the boat it has none of.
    Piece(Room),
    /// A fish on their own line.
    Fish(Kind),
    /// A bowl of something.
    Dish(Dish),
    /// To be friends with one of the crew, by id.
    Friend(u32),
    /// To get better at what they take to.
    Skill(Skill, u8),
    /// Someone new aboard to talk to.
    Guest,
    Fireworks,
    /// A coat of paint on the boat.
    Paint,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Open {
    pub who: u32,
    pub wish: Wish,
    /// The day they first said so.
    pub day: u32,
}

/// What the boat keeps of its crew's wishes.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Wishes {
    #[serde(default)]
    pub open: Vec<Open>,
    /// How many have come true.
    #[serde(default)]
    pub granted: u32,
    /// Who had one come true, and the day, so the next can wait.
    #[serde(default)]
    pub had: Vec<(u32, u32)>,
    /// The last day somebody made one.
    #[serde(default)]
    pub made: u32,
}

/// Days between one wish and the next of the same person, and before one that
/// has not come true gives way to another.
const REST: u32 = 2;
const WEARY: u32 = 9;
/// Days they are glad of it, and how much quicker that makes them, in
/// hundredths.
const GLAD: u32 = 3;
pub const SPRING: u32 = 10;

impl Wishes {
    pub fn of(&self, who: u32) -> Option<Wish> {
        self.open.iter().find(|o| o.who == who).map(|o| o.wish)
    }
}

impl Wish {
    /// In a few words, after "would love": "a bath aboard".
    pub fn words(self, w: &World) -> String {
        match self {
            Wish::Quiet => "a bed away from the noise".into(),
            Wish::Upstairs => "to sleep a floor up".into(),
            Wish::Piece(r) => match r {
                Room::Flowers => "some flowers aboard".into(),
                Room::Shelf => "a shelf of books aboard".into(),
                Room::Coop => "a fresh egg of a morning".into(),
                Room::Tub => "a bath aboard".into(),
                Room::Table => "a table to eat at".into(),
                Room::Lookout => "a lookout to climb".into(),
                r => format!("a {} aboard", r.name().to_lowercase()),
            },
            Wish::Fish(k) => {
                let a = if k == Kind::Eel { "an" } else { "a" };
                format!("to land {a} {}", k.name())
            }
            Wish::Dish(d) => format!("a bowl of {}", d.name()),
            Wish::Friend(id) => {
                let name = w.member(id).map_or("somebody", |m| m.name());
                format!("to be friends with {name}")
            }
            Wish::Skill(s, _) => format!("to get better at {}", s.name()),
            Wish::Guest => "someone new aboard to talk to".into(),
            Wish::Fireworks => "fireworks over the river".into(),
            Wish::Paint => "a coat of paint on the boat".into(),
        }
    }

    /// Whether it has come true for `m`, by how things stand this step; a fish
    /// is told of by [`caught`].
    fn so(self, w: &World, m: &Member) -> bool {
        let there = m.path.is_empty() && m.land.is_none();
        let abed = there && m.job == Job::Sleep;
        let in_bed = |r| matches!(r, Some(Room::Bed));
        let s = m.cell();
        let on = w.boat.cell(s.0, s.1, s.2).map(|c| c.room);
        match self {
            Wish::Quiet => abed && pairs::partner(&w.boat, Pair::QuietBed, s).is_some(),
            Wish::Upstairs => abed && s.0 > 0 && in_bed(on),
            Wish::Piece(r) => w.boat.count(r) > 0,
            Wish::Fish(_) => false,
            Wish::Dish(d) => {
                there && m.job == Job::Dine && w.kitchen.pot.is_some_and(|p| p.dish == d)
            }
            Wish::Friend(id) => growth::close(&w.growth.bonds, m.id, id) >= Close::Friends,
            Wish::Skill(s, level) => m.skills.level(s) >= level,
            Wish::Guest => (w.fares.riders.iter()).any(|r| r.stage == crate::fares::Stage::Aboard),
            Wish::Fireworks => w.purse.show.is_some(),
            Wish::Paint => w.purse.paint().is_some(),
        }
    }

    /// Whether it still makes sense: its friend is aboard yet.
    fn stands(self, w: &World) -> bool {
        match self {
            Wish::Friend(id) => w.crew.iter().any(|m| m.id == id),
            _ => true,
        }
    }
}

/// What `m` might wish for as things are, each something they have not got.
fn choices(w: &World, m: &Member) -> Vec<Wish> {
    let h = |k: u32| hash3(m.look, w.clock().0, 0x3150 + k);
    let mut out = Vec::new();
    let beds = w.boat.count(Room::Bed);
    if beds > 0 && pairs::count(&w.boat, Pair::QuietBed) == 0 {
        out.push(Wish::Quiet);
    }
    if beds > 0 && !(w.boat.cells.iter()).any(|c| c.floor > 0 && c.room == Room::Bed) {
        out.push(Wish::Upstairs);
    }
    let missing: Vec<Room> = [
        Room::Flowers,
        Room::Shelf,
        Room::Coop,
        Room::Tub,
        Room::Table,
        Room::Lookout,
    ]
    .into_iter()
    .filter(|&r| w.boat.count(r) == 0)
    .collect();
    // Twice in the draw: it is what the player can do most about.
    for k in 0..2 {
        if !missing.is_empty() {
            out.push(Wish::Piece(missing[h(k) as usize % missing.len()]));
        }
    }
    let fish = [
        Kind::Trout,
        Kind::Grayling,
        Kind::Pike,
        Kind::Bream,
        Kind::Carp,
        Kind::Eel,
    ];
    out.push(Wish::Fish(fish[h(3) as usize % fish.len()]));
    let dishes: Vec<Dish> = (Dish::ALL.into_iter())
        .filter(|&d| d != Dish::ALL[0] && w.kitchen.made(d) < 2)
        .collect();
    if !dishes.is_empty() {
        out.push(Wish::Dish(dishes[h(4) as usize % dishes.len()]));
    }
    // The one they get on with best who is not a friend yet.
    let near = (w.crew.iter())
        .filter(|o| o.id != m.id)
        .filter(|o| growth::close(&w.growth.bonds, m.id, o.id) < Close::Friends)
        .max_by_key(|o| (growth::points(&w.growth.bonds, m.id, o.id), o.id));
    if let Some(o) = near {
        out.push(Wish::Friend(o.id));
    }
    let s = growth::knack(m);
    if m.skills.level(s) < growth::TOP {
        out.push(Wish::Skill(s, m.skills.level(s) + 1));
    }
    if w.fares.riders.is_empty() {
        out.push(Wish::Guest);
    }
    if w.purse.fireworks_at == 0 {
        out.push(Wish::Fireworks);
    }
    if w.purse.paint().is_none() {
        out.push(Wish::Paint);
    }
    // Nobody wants just what somebody else does.
    out.retain(|x| w.wishes.open.iter().all(|o| o.wish != *x));
    out
}

/// Each step: gladness wears off, a wish that has come true is told of, and
/// once a day, of a morning, somebody makes one.
pub fn step(w: &mut World, events: &mut Vec<Event>) {
    if !w.tick.is_multiple_of(20) {
        return;
    }
    for m in &mut w.crew {
        m.glad = m.glad.saturating_sub(20);
    }
    let true_now: Vec<(u32, Wish)> = (w.wishes.open.iter())
        .filter(|o| {
            (w.crew.iter())
                .find(|m| m.id == o.who)
                .is_some_and(|m| o.wish.so(w, m))
        })
        .map(|o| (o.who, o.wish))
        .collect();
    for (who, wish) in true_now {
        grant(w, who, wish, events);
    }
    let (day, hour) = w.clock();
    if !(8.0..8.5).contains(&hour) || w.wishes.made >= day {
        return;
    }
    w.wishes.made = day;
    let mut open = std::mem::take(&mut w.wishes.open);
    open.retain(|o| {
        day < o.day + WEARY && o.wish.stands(w) && w.crew.iter().any(|m| m.id == o.who)
    });
    w.wishes.open = open;
    w.wishes.had.retain(|h| day < h.1 + REST);
    // Whoever has gone longest without, the first aboard first.
    let next = w.crew.iter().find(|m| {
        w.wishes.of(m.id).is_none()
            && w.wishes.had.iter().all(|h| h.0 != m.id)
            && (m.joined < day || m.joined == 0)
    });
    let Some(m) = next else { return };
    let may = choices(w, m);
    if may.is_empty() {
        return;
    }
    let (who, name) = (m.id, m.name());
    let wish = may[hash3(m.look, day, 0x3177) as usize % may.len()];
    w.wishes.open.push(Open { who, wish, day });
    let words = wish.words(w);
    w.say(format!("{name} would love {words}."));
}

/// `who` has landed a fish.
pub fn caught(w: &mut World, who: u32, kind: Kind, events: &mut Vec<Event>) {
    if w.wishes.of(who) == Some(Wish::Fish(kind)) {
        grant(w, who, Wish::Fish(kind), events);
    }
}

fn grant(w: &mut World, who: u32, wish: Wish, events: &mut Vec<Event>) {
    let words = wish.words(w);
    let day = w.clock().0;
    let length = w.tuning.day.length;
    w.wishes.open.retain(|o| o.who != who);
    w.wishes.had.push((who, day));
    w.wishes.granted += 1;
    let Some(m) = w.crew.iter_mut().find(|m| m.id == who) else {
        return;
    };
    m.glad = GLAD * length;
    let name = m.name();
    w.growth.pops.push(Pop {
        who,
        skill: None,
        age: 0,
    });
    events.push(Event::Wished { who });
    w.say(format!("{name}'s wish has come true: {words}."));
}

/// How often someone's wish shows over them, in steps, and for how long.
const EVERY: u64 = 2_700;
const SHOWS: u64 = 260;

/// Now and then, over someone at nothing much: what they are thinking of.
pub fn draw(w: &World, d: &mut DrawList) {
    if w.build.open {
        return;
    }
    d.camera(w.camera);
    let shown = w.shown_floor();
    for o in &w.wishes.open {
        let t = (w.tick + u64::from(o.who) * 977) % EVERY;
        let Some(m) = (w.crew.iter()).find(|m| m.id == o.who && m.floor <= shown) else {
            continue;
        };
        let busy = !matches!(
            m.job,
            Job::Pastime(_) | Job::Wander | Job::Fish | Job::Free | Job::Gather
        ) || m.job == Job::Pastime(crate::chores::Pastime::Chat);
        if t >= SHOWS || busy || m.land.is_some() {
            continue;
        }
        thought(w, d, m, o.wish, t);
    }
}

/// A cloud with a picture in it, and two bubbles down to whose it is.
fn thought(w: &World, d: &mut DrawList, m: &Member, wish: Wish, t: u64) {
    use crate::colors::*;
    let id = m.id;
    let p = crate::draw::fl(m.world(&w.boat) + crate::chores_draw::seat(m));
    let tag = "wish";
    d.rect(Rect::new(p.x + 4.0, p.y - 10.0, 2.0, 2.0), WHITE)
        .tag(tag, id);
    if t < 14 {
        return;
    }
    d.rect(Rect::new(p.x + 6.0, p.y - 14.0, 3.0, 3.0), WHITE)
        .tag(tag, id);
    if t < 28 {
        return;
    }
    let r = Rect::new(p.x + 3.0, p.y - 37.0, 22.0, 20.0);
    for (x, y, wd, h, c) in [
        (1.0, -1.0, 20.0, 22.0, INK),
        (-1.0, 1.0, 24.0, 18.0, INK),
        (0.0, 0.0, 22.0, 20.0, INK),
        (1.0, 0.0, 20.0, 20.0, WHITE),
        (0.0, 1.0, 22.0, 18.0, WHITE),
    ] {
        d.rect(Rect::new(r.x + x, r.y + y, wd, h), c).tag(tag, id);
    }
    let at = vec2(r.x + 3.0, r.y + 2.0);
    let mid = vec2(r.x + 11.0, r.y + 10.0);
    let mut piece = |name: &'static str, frame: u32| {
        d.sprite(name, at).frame(frame).tag(tag, id);
    };
    match wish {
        Wish::Quiet | Wish::Upstairs => {
            piece("bed", 0);
            let word = if wish == Wish::Quiet { "z" } else { "^" };
            d.text(vec2(r.x + 14.0, r.y + 1.0), word, INK).tag(tag, id);
        }
        Wish::Piece(room) => match room {
            Room::Flowers => piece("flowerbox", 0),
            Room::Shelf => piece("shelf", 0),
            Room::Coop => piece("coop", 1),
            Room::Tub => piece("tub", 0),
            Room::Table => piece("table", 0),
            _ => piece("lookout", 0),
        },
        Wish::Fish(_) => {
            // A big one: the small picture of a fish, twice the size.
            for (x, y, wd, h, c) in [
                (2.0, 7.0, 10.0, 6.0, WATER2),
                (1.0, 8.0, 1.0, 4.0, WATER2),
                (3.0, 6.0, 7.0, 1.0, WATER2),
                (3.0, 13.0, 7.0, 1.0, WATER3),
                (12.0, 9.0, 2.0, 2.0, WATER2),
                (14.0, 6.0, 2.0, 8.0, WATER2),
                (3.0, 8.0, 1.0, 1.0, INK),
                (6.0, 8.0, 1.0, 3.0, WATER4),
            ] {
                d.rect(Rect::new(at.x + x, at.y + y - 2.0, wd, h), c)
                    .tag(tag, id);
            }
        }
        Wish::Dish(it) => crate::cooking_draw::dish(d, mid - vec2(4.0, 4.0), it, tag, id),
        Wish::Friend(o) => {
            if let Some(o) = w.member(o) {
                crate::figure_draw::figure(
                    d,
                    mid + vec2(-2.0, 1.0),
                    o.look,
                    crate::figure_draw::Pose::STAND,
                    tag,
                    id,
                );
            }
            crate::growth_draw::heart(d, vec2(r.x + 15.0, r.y + 3.0), ROOF2, tag, id);
        }
        Wish::Skill(..) => {
            for (x, y, wd, h) in [
                (7.0, 2.0, 2.0, 12.0),
                (2.0, 6.0, 12.0, 2.0),
                (4.0, 5.0, 8.0, 5.0),
                (4.0, 10.0, 3.0, 3.0),
                (9.0, 10.0, 3.0, 3.0),
            ] {
                d.rect(Rect::new(at.x + x, at.y + y, wd, h), FIELD2)
                    .tag(tag, id);
            }
        }
        Wish::Guest => {
            crate::figure_draw::figure(
                d,
                mid + vec2(-3.0, 1.0),
                0x5A17,
                crate::figure_draw::Pose::STAND,
                tag,
                id,
            );
            d.rect(Rect::new(r.x + 14.0, r.y + 11.0, 6.0, 5.0), ROOF1)
                .tag(tag, id);
            d.rect(Rect::new(r.x + 16.0, r.y + 10.0, 2.0, 1.0), WOOD0)
                .tag(tag, id);
        }
        Wish::Fireworks => {
            for k in 0..8 {
                let a = k as f32 * 0.785;
                let (s, c) = (engine::trig::sin(a), engine::trig::cos(a));
                let color = [ROOF2, FIRE1, WATER3][k % 3];
                for n in [3.0, 6.0] {
                    d.rect(
                        Rect::new((mid.x + c * n).round(), (mid.y + s * n).round(), 2.0, 2.0),
                        color,
                    )
                    .tag(tag, id);
                }
            }
        }
        Wish::Paint => {
            d.rect(Rect::new(at.x + 3.0, at.y + 6.0, 10.0, 9.0), ROOF1)
                .tag(tag, id);
            d.rect(Rect::new(at.x + 4.0, at.y + 7.0, 8.0, 3.0), ROOF2)
                .tag(tag, id);
            d.rect(Rect::new(at.x + 7.0, at.y + 1.0, 2.0, 6.0), WOOD2)
                .tag(tag, id);
        }
    }
}
