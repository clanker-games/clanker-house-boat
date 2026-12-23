//! Tales by the lantern. Late in the evening, when the tune is over and two or
//! more sit there yet, one of them tells something: a passenger a tale from
//! where they come from, one of the crew what happened on this boat, such as
//! the day the dog came aboard or the biggest fish so far, which gains a
//! little weight each time. It shows as pictures over the teller. One a night.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::colors::*;
use crate::crew::{Job, Member};
use crate::fares::{GUESTS, Trade};
use crate::fish::Kind;
use crate::river::hash3;
use crate::{Event, World};

/// The hour a tale may start from, and its steps: three pictures' time.
pub const FROM: f32 = 19.2;
pub const UNTIL: f32 = 20.2;
pub const PICTURE: u32 = 180;
pub const LONG: u32 = 3 * PICTURE + 60;

/// How many tales go by before one is told again: fewer than there are old ones.
const LATELY: usize = 9;

/// What a picture over the teller shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Pic {
    Fish,
    Moon,
    Ghost,
    House,
    Boat,
    Bird,
    Snow,
    Bell,
    Heart,
    Crown,
    Tree,
    Storm,
    Paw,
    Coins,
    Tune,
    Soup,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tale {
    /// One of `OLD`, that anybody may know.
    Old(u8),
    /// One of a passenger's trade.
    Trade(Trade),
    /// The heaviest fish so far.
    Catch(Kind),
    Dog,
    Cat,
    /// An old passenger, by where they stand among the old passengers.
    Guest(u8),
    Midwinter,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Telling {
    pub who: u32,
    pub since: u64,
    pub tale: Tale,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tales {
    #[serde(default)]
    pub telling: Option<Telling>,
    /// The day of the last one, and how many there have been.
    #[serde(default)]
    pub last: u32,
    #[serde(default)]
    pub told: u32,
    /// How often the biggest fish has been told of.
    #[serde(default)]
    pub grown: u32,
    /// The last few, so that none comes round again at once.
    #[serde(default)]
    pub lately: Vec<Tale>,
}

const OLD: [(&str, [Pic; 3]); 12] = [
    (
        "the ghost who rang the ferry bell",
        [Pic::Moon, Pic::Ghost, Pic::Bell],
    ),
    (
        "the pike that swallowed a church bell",
        [Pic::Fish, Pic::Bell, Pic::Boat],
    ),
    (
        "the goose that would not leave the miller",
        [Pic::Bird, Pic::House, Pic::Heart],
    ),
    (
        "the winter the river stood still",
        [Pic::Snow, Pic::Boat, Pic::Moon],
    ),
    (
        "the king who came down the river as a cook",
        [Pic::Crown, Pic::Boat, Pic::Soup],
    ),
    (
        "the house that floated off with supper on",
        [Pic::Storm, Pic::House, Pic::Soup],
    ),
    (
        "the tree that had to be asked first",
        [Pic::Tree, Pic::Moon, Pic::Ghost],
    ),
    (
        "two sisters, one boat and forty years",
        [Pic::Boat, Pic::Storm, Pic::Heart],
    ),
    (
        "the heron who paid the toll",
        [Pic::Bird, Pic::Coins, Pic::House],
    ),
    (
        "the dog who learned the fiddle",
        [Pic::Paw, Pic::Tune, Pic::Crown],
    ),
    (
        "the moon that fell in and was hooked out",
        [Pic::Moon, Pic::Fish, Pic::Boat],
    ),
    (
        "the lighthouse built the wrong way round",
        [Pic::House, Pic::Storm, Pic::Bell],
    ),
];

impl Trade {
    fn tale(self) -> (&'static str, [Pic; 3]) {
        match self {
            Trade::Fiddler => (
                "a tune that made a bridge sway",
                [Pic::Tune, Pic::House, Pic::Heart],
            ),
            Trade::Cook => (
                "a soup with a crown in it",
                [Pic::Soup, Pic::Crown, Pic::Coins],
            ),
            Trade::Angler => ("the one that got away", [Pic::Fish, Pic::Fish, Pic::Storm]),
            Trade::Carpenter => (
                "a house put up in one night",
                [Pic::Tree, Pic::Moon, Pic::House],
            ),
            Trade::Gardener => (
                "a pear tree older than its town",
                [Pic::Tree, Pic::House, Pic::Bird],
            ),
            Trade::Doctor => (
                "a cow with a cold, and what cured it",
                [Pic::Paw, Pic::Soup, Pic::Heart],
            ),
            Trade::Painter => (
                "a portrait that would not sit still",
                [Pic::Crown, Pic::Paw, Pic::Coins],
            ),
            Trade::Sailor => (
                "a storm so long it had birthdays",
                [Pic::Storm, Pic::Boat, Pic::Crown],
            ),
            Trade::Teacher => ("a pupil who was a goat", [Pic::House, Pic::Paw, Pic::Heart]),
            Trade::Merchant => (
                "a sack of coins sold for a song",
                [Pic::Coins, Pic::Tune, Pic::Boat],
            ),
        }
    }
}

/// Seated by the lantern with nothing left to walk.
fn sat(m: &Member) -> bool {
    m.job == Job::Gather && m.path.is_empty()
}

impl Tale {
    pub fn pictures(self) -> [Pic; 3] {
        match self {
            Tale::Old(k) => OLD[k as usize % OLD.len()].1,
            Tale::Trade(t) => t.tale().1,
            Tale::Catch(_) => [Pic::Boat, Pic::Fish, Pic::Crown],
            Tale::Dog => [Pic::Storm, Pic::Paw, Pic::Heart],
            Tale::Cat => [Pic::House, Pic::Paw, Pic::Fish],
            Tale::Guest(_) => [Pic::House, Pic::Boat, Pic::Heart],
            Tale::Midwinter => [Pic::Snow, Pic::Tree, Pic::Heart],
        }
    }

    /// After "tells of".
    fn words(self, w: &World) -> String {
        match self {
            Tale::Old(k) => OLD[k as usize % OLD.len()].0.into(),
            Tale::Trade(t) => t.tale().0.into(),
            Tale::Catch(k) => {
                let best = w.book.page(k).best;
                // A tenth heavier each time, up to twice.
                let k0 = (w.tales.grown % 10) as f32;
                let now = (best * (1.1 + 0.1 * k0)).max(best.round() + 1.0 + k0);
                format!("the {best:.0} lb {}. Tonight it weighs {now:.0}", k.name())
            }
            Tale::Dog => "the day Biscuit swam up to the boat".into(),
            Tale::Cat => format!("how {} came up the plank", crate::cat::name(w.river.seed)),
            Tale::Guest(k) => match w.friends.met.get(k as usize) {
                Some(f) => {
                    let name = GUESTS[f.name as usize % GUESTS.len()];
                    format!("{name}, who once rode along")
                }
                None => "someone who once rode along".into(),
            },
            Tale::Midwinter => "last midwinter, and the tree on deck".into(),
        }
    }
}

/// What `m` might tell tonight.
fn choose(w: &World, m: &Member) -> Tale {
    let h = hash3(m.look, w.clock().0, 0x7A1E);
    let fresh = |t: &Tale| !w.tales.lately.contains(t);
    let n = OLD.len() as u32;
    let old = (0..n)
        .map(|k| Tale::Old(((h >> 8) % n + k * 5) as u8 % n as u8))
        .find(fresh)
        .unwrap_or(Tale::Old(0));
    if let Some(r) = w.fares.riders.iter().find(|r| r.m.id == m.id) {
        return Some(Tale::Trade(r.trade)).filter(fresh).unwrap_or(old);
    }
    let mut own = Vec::new();
    let best = (Kind::FISH.into_iter())
        .filter(|&k| w.book.page(k).best >= 4.0)
        .max_by(|&a, &b| w.book.page(a).best.total_cmp(&w.book.page(b).best));
    own.extend(best.map(Tale::Catch));
    if w.pet.is_some() {
        own.push(Tale::Dog);
    }
    if w.cat.as_ref().is_some_and(|c| c.there()) {
        own.push(Tale::Cat);
    }
    // An old passenger, not one who is aboard again.
    let away: Vec<u8> = (0u8..)
        .zip(&w.friends.met)
        .filter(|(_, f)| w.aboard().all(|m| m.look != f.look))
        .map(|(k, _)| k)
        .collect();
    if !away.is_empty() {
        own.push(Tale::Guest(away[(h >> 4) as usize % away.len()]));
    }
    if (w.clock().0 - 1) > crate::midwinter::day_of(w) + 1 {
        own.push(Tale::Midwinter);
    }
    own.retain(fresh);
    let k = (h >> 16) as usize % (own.len() + 2);
    own.get(k).copied().unwrap_or(old)
}

pub fn step(w: &mut World, events: &mut Vec<Event>) {
    if let Some(t) = w.tales.telling {
        let over = w.tick >= t.since + u64::from(LONG);
        if over || w.member(t.who).is_none_or(|m| !sat(m)) {
            w.tales.telling = None;
            if over {
                for m in (w.crew.iter_mut())
                    .chain(w.fares.riders.iter_mut().map(|r| &mut r.m))
                    .filter(|m| sat(m))
                {
                    m.rest = (m.rest + 0.05).min(1.0);
                }
                for r in w.fares.riders.iter_mut().filter(|r| sat(&r.m)) {
                    r.joy = (r.joy + 0.05).min(1.0);
                }
            }
        }
        return;
    }
    let (day, hour) = w.clock();
    if !w.tick.is_multiple_of(30)
        || w.tales.last == day
        || !(FROM..UNTIL).contains(&hour)
        || w.friends.reader.is_some()
    {
        return;
    }
    let here: Vec<&Member> = w.aboard().filter(|m| sat(m)).collect();
    if here.len() < 2 {
        return;
    }
    // A passenger first, more often than not: they have not been heard yet.
    let Some(m) = here.iter().max_by_key(|m| {
        let guest = w.crew.iter().all(|c| c.id != m.id);
        let h = hash3(m.id, day, 0x7E11) % 100;
        (h + if guest { 40 } else { 0 }, m.id)
    }) else {
        return;
    };
    let (who, name, tale) = (m.id, m.name(), choose(w, m));
    let line = format!("{name} tells of {}.", tale.words(w));
    w.tales.grown += u32::from(matches!(tale, Tale::Catch(_)));
    w.tales.last = day;
    w.tales.told += 1;
    w.tales.lately.push(tale);
    if w.tales.lately.len() > LATELY {
        w.tales.lately.remove(0);
    }
    w.tales.telling = Some(Telling {
        who,
        since: w.tick,
        tale,
    });
    events.push(Event::Tale { who });
    w.say(line);
}

/// What someone by the lantern is doing while a tale is told.
pub fn verb(w: &World, m: &Member) -> Option<&'static str> {
    let t = w.tales.telling?;
    if !sat(m) {
        return None;
    }
    Some(if t.who == m.id {
        "telling a tale"
    } else {
        "hearing a tale"
    })
}

/// The picture of the moment over whoever tells it, and at the end what those
/// who heard it think.
pub fn draw(w: &World, d: &mut DrawList) {
    let Some(t) = w.tales.telling.filter(|_| !w.build.open) else {
        return;
    };
    d.camera(w.camera);
    let shown = w.shown_floor();
    let age = (w.tick - t.since) as u32;
    let k = (age / PICTURE) as usize;
    for m in w.aboard().filter(|m| sat(m) && m.floor <= shown) {
        let p = crate::draw::fl(m.world(&w.boat) + crate::chores_draw::seat(m));
        if m.id == t.who {
            // A breath between one picture and the next.
            if k < 3 && age % PICTURE < PICTURE - 16 {
                bubble(d, vec2(p.x - 1.0, p.y - 26.0), 15.0, 13.0, "tale", m.id);
                picture(d, vec2(p.x + 2.0, p.y - 24.0), t.tale.pictures()[k], m.id);
            }
        } else if k >= 3 {
            bubble(
                d,
                vec2(p.x - 1.0, p.y - 20.0),
                11.0,
                9.0,
                "tale_heard",
                m.id,
            );
            if (m.id + t.since as u32).is_multiple_of(3) {
                let at = vec2(p.x + 2.0, p.y - 18.0);
                crate::growth_draw::heart(d, at, ROOF2, "tale_heard", m.id);
            } else {
                // A laugh.
                for (x, y, wd, h) in [
                    (2.0, 2.0, 1.0, 2.0),
                    (7.0, 2.0, 1.0, 2.0),
                    (2.0, 5.0, 6.0, 1.0),
                    (3.0, 6.0, 4.0, 1.0),
                ] {
                    d.rect(Rect::new(p.x - 0.5 + x, p.y - 20.0 + y, wd, h), INK)
                        .tag("tale_heard", m.id);
                }
            }
        }
    }
}

fn bubble(d: &mut DrawList, at: Vec2, w: f32, h: f32, tag: &'static str, id: u32) {
    for (x, y, wd, ht, c) in [
        (1.0, -1.0, w - 2.0, h + 2.0, INK),
        (-1.0, 1.0, w + 2.0, h - 2.0, INK),
        (0.0, 0.0, w, h, INK),
        (1.0, 0.0, w - 2.0, h, WHITE),
        (0.0, 1.0, w, h - 2.0, WHITE),
        (2.0, h, 3.0, 1.0, WHITE),
        (2.0, h + 1.0, 1.0, 1.0, WHITE),
    ] {
        d.rect(Rect::new(at.x + x, at.y + y, wd, ht), c)
            .tag(tag, id);
    }
}

fn picture(d: &mut DrawList, at: Vec2, pic: Pic, id: u32) {
    let rows: [&str; 9] = match pic {
        Pic::Fish => [
            "...........",
            "...bbbb....",
            ".bbbbbbb..b",
            "bkbbbbbbbbb",
            "bbbbwwbbbbb",
            ".bbbbbbb..b",
            "...bbbb....",
            "...........",
            "...........",
        ],
        Pic::Moon => [
            "....yyy....",
            "...yyy.....",
            "..yyy....y.",
            "..yyy......",
            "..yyy......",
            "..yyyy...y.",
            "...yyyyyy..",
            "....yyyy...",
            "...........",
        ],
        Pic::Ghost => [
            "...ssss....",
            "..ssssss...",
            ".sskssks...",
            ".sskssks...",
            ".sssssss...",
            ".ssskkss...",
            ".sssssss...",
            ".sssssss...",
            ".s.ss.ss...",
        ],
        Pic::House => [
            ".....r.....",
            "....rrr....",
            "...rrrrr...",
            "..rrrrrrr..",
            "..nnnnnnn..",
            "..nyynkkn..",
            "..nyynkkn..",
            "..nnnnkkn..",
            "...........",
        ],
        Pic::Boat => [
            ".....n.....",
            ".....nr....",
            ".....nrrr..",
            ".....nrrrr.",
            ".....n.....",
            ".nnnnnnnnn.",
            "..nnnnnnn..",
            "bbbbbbbbbbb",
            "...........",
        ],
        Pic::Bird => [
            "...sss.....",
            "..sskso....",
            "..ssss.....",
            "...ss......",
            "..ssssssss.",
            "..sssssss..",
            "...sssss...",
            "....o.o....",
            "....o.o....",
        ],
        Pic::Snow => [
            ".....b.....",
            "..b..b..b..",
            "...b.b.b...",
            "....bbb....",
            ".bbbbbbbbb.",
            "....bbb....",
            "...b.b.b...",
            "..b..b..b..",
            ".....b.....",
        ],
        Pic::Bell => [
            ".....n.....",
            "....yyy....",
            "...yyyyy...",
            "...yyyyy...",
            "...yyyyy...",
            "..yyyyyyy..",
            "..ooooooo..",
            ".....n.....",
            "...........",
        ],
        Pic::Heart => [
            "...........",
            "..rr..rr...",
            ".rrrrrrrr..",
            ".rrrrrrrr..",
            "..rrrrrr...",
            "...rrrr....",
            "....rr.....",
            "...........",
            "...........",
        ],
        Pic::Crown => [
            "...........",
            ".y...y...y.",
            ".yy.yyy.yy.",
            ".yyyyyyyyy.",
            ".yyryyyryy.",
            ".yyyyyyyyy.",
            ".ooooooooo.",
            "...........",
            "...........",
        ],
        Pic::Tree => [
            "....ggg....",
            "...ggggg...",
            "..ggggggg..",
            "..ggggggg..",
            "...ggggg...",
            ".....n.....",
            ".....n.....",
            "....nnn....",
            "...........",
        ],
        Pic::Storm => [
            "...ssss....",
            "..ssssssss.",
            ".sssssssss.",
            ".sssssssss.",
            ".....y.....",
            "....yy.b...",
            ".b.yyyy....",
            "....yy.b...",
            "..b.y......",
        ],
        Pic::Paw => [
            "...........",
            "...n..n....",
            ".n.n..n.n..",
            ".n......n..",
            "...nnnn....",
            "..nnnnnn...",
            "..nnnnnn...",
            "...nnnn....",
            "...........",
        ],
        Pic::Coins => [
            "...........",
            ".....yyy...",
            "....yyyyy..",
            "....ooooo..",
            "..yyyyy....",
            ".yyyyyyyyy.",
            ".ooooooooo.",
            "..yyyyyyyy.",
            "...........",
        ],
        Pic::Tune => [
            "...kkkkkk..",
            "...kkkkkk..",
            "...k....k..",
            "...k....k..",
            "...k....k..",
            ".kkk..kkk..",
            ".kkk..kkk..",
            "...........",
            "...........",
        ],
        Pic::Soup => [
            "...s..s....",
            "....s..s...",
            "...s..s....",
            ".nnnnnnnnn.",
            ".nooooooon.",
            "..nnnnnnn..",
            "..nnnnnnn..",
            "...nnnnn...",
            "...........",
        ],
    };
    for (y, row) in rows.iter().enumerate() {
        let row = row.as_bytes();
        let mut x = 0;
        while x < row.len() {
            let c = match row[x] {
                b'b' => WATER3,
                b'k' => INK,
                b'w' => WATER4,
                b'y' => FIRE1,
                b'o' => FIRE0,
                b's' => SNOW0,
                b'r' => ROOF2,
                b'n' => WOOD1,
                b'g' => LEAF2,
                _ => {
                    x += 1;
                    continue;
                }
            };
            let from = x;
            while x < row.len() && row[x] == row[from] {
                x += 1;
            }
            d.rect(
                Rect::new(at.x + from as f32, at.y + y as f32, (x - from) as f32, 1.0),
                c,
            )
            .tag("tale", id);
        }
    }
}
