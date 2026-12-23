//! The crew grow: each gets better at what they do most, and makes friends
//! aboard. Practice comes a second at a time while someone is at a job; each
//! level makes them quicker at it, and whoever is best at a thing tends to be
//! the one who does it. Two who pass the time, work or walk ashore together
//! come to know each other, then are friends, then close friends, and friends
//! work a little faster side by side.
//!
//! Nothing here is ever lost: no skill fades and nobody falls out.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::chores::{Chore, Pastime};
use crate::crew::{Job, Member, Trip};
use crate::river::{hash, hash3};
use crate::{Event, World};

/// What someone can get good at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Skill {
    Fishing,
    /// Building and mending.
    Carpentry,
    /// The planters.
    Gardening,
    Cooking,
    /// Picking, chopping and cutting ashore.
    Foraging,
    /// Selling at the towns.
    Trading,
    /// The chores.
    Upkeep,
}

impl Skill {
    pub const ALL: [Skill; 7] = [
        Skill::Fishing,
        Skill::Carpentry,
        Skill::Gardening,
        Skill::Cooking,
        Skill::Foraging,
        Skill::Trading,
        Skill::Upkeep,
    ];

    /// Its name in a sentence: "Finn is handy at fishing."
    pub fn name(self) -> &'static str {
        match self {
            Skill::Fishing => "fishing",
            Skill::Carpentry => "building",
            Skill::Gardening => "the planters",
            Skill::Cooking => "the stove",
            Skill::Foraging => "gathering ashore",
            Skill::Trading => "a bargain",
            Skill::Upkeep => "the chores",
        }
    }

    /// Over its column on the page.
    pub fn short(self) -> &'static str {
        match self {
            Skill::Fishing => "FISH",
            Skill::Carpentry => "BUILD",
            Skill::Gardening => "PLANT",
            Skill::Cooking => "COOK",
            Skill::Foraging => "SHORE",
            Skill::Trading => "SELL",
            Skill::Upkeep => "CHORE",
        }
    }

    /// What someone good at it is called.
    pub fn title(self) -> &'static str {
        match self {
            Skill::Fishing => "fisher",
            Skill::Carpentry => "carpenter",
            Skill::Gardening => "gardener",
            Skill::Cooking => "cook",
            Skill::Foraging => "forager",
            Skill::Trading => "trader",
            Skill::Upkeep => "deckhand",
        }
    }
}

/// The most anyone can learn.
pub const TOP: u8 = 5;
/// Practice each level takes, in points of a tenth of a second at the job.
pub const LEVELS: [u32; TOP as usize] = [400, 2_000, 6_000, 12_000, 20_000];
/// The practice a knack counts for when it comes to who does what.
const HEAD_START: u32 = 3_000;
/// How much quicker each level makes them, in hundredths.
const QUICKER: u32 = 8;
/// And how much quicker friends are side by side.
const TOGETHER: u32 = 12;

/// The practice someone has had, by skill.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Skills(pub [u32; Skill::ALL.len()]);

impl Skills {
    pub fn none(&self) -> bool {
        self.0.iter().all(|&p| p == 0)
    }

    pub fn level(&self, s: Skill) -> u8 {
        let had = self.0[s as usize];
        LEVELS.iter().take_while(|&&l| had >= l).count() as u8
    }

    /// How far through the level they are, 0 to 1.
    pub fn along(&self, s: Skill) -> f32 {
        let had = self.0[s as usize];
        let n = usize::from(self.level(s));
        let Some(&next) = LEVELS.get(n) else {
            return 1.0;
        };
        let from = if n == 0 { 0 } else { LEVELS[n - 1] };
        (had - from) as f32 / (next - from) as f32
    }

    /// What they are best at, once they are any good at it.
    pub fn best(&self) -> Option<(Skill, u8)> {
        Skill::ALL
            .into_iter()
            .max_by_key(|&s| (self.0[s as usize], s as usize))
            .map(|s| (s, self.level(s)))
            .filter(|&(_, l)| l >= 2)
    }
}

/// How `level` stands in a few words, before the skill's name.
pub fn words(level: u8) -> &'static str {
    match level {
        0 => "new to",
        1 => "getting the hang of",
        2 => "handy at",
        3 => "good at",
        4 => "very good at",
        _ => "as good as anyone at",
    }
}

/// What someone takes to by nature: they learn it half as fast again.
pub fn knack(m: &Member) -> Skill {
    m.knack
        .unwrap_or(Skill::ALL[hash(m.look ^ 0x5C1, m.id) as usize % Skill::ALL.len()])
}

/// A knack for someone coming aboard: from `h`, and one that nobody in the
/// crew has yet while there is one.
pub fn new_knack(crew: &[Member], h: u32) -> Skill {
    let free: Vec<Skill> = Skill::ALL
        .into_iter()
        .filter(|&s| crew.iter().all(|m| knack(m) != s))
        .collect();
    let from = if free.is_empty() {
        &Skill::ALL[..]
    } else {
        &free
    };
    from[h as usize % from.len()]
}

/// How much `m` gets done at `s`, in hundredths of what a beginner does.
pub fn pace(m: &Member, s: Skill) -> u32 {
    let glad = if m.glad > 0 { crate::wishes::SPRING } else { 0 };
    100 + QUICKER * u32::from(m.skills.level(s)) + glad
}

/// What more a friend at their side gives, in hundredths.
pub fn company(m: &Member, others: &[Member], bonds: &[Bond]) -> u32 {
    let side = |o: &Member| match m.job {
        Job::Build | Job::Haul => o.site == m.site && matches!(o.job, Job::Build | Job::Haul),
        Job::Fish => o.job == Job::Fish && o.floor == m.floor,
        Job::Ashore => o.job == Job::Ashore && o.land.is_some(),
        _ => false,
    };
    if others
        .iter()
        .any(|o| side(o) && close(bonds, m.id, o.id) >= Close::Friends)
    {
        TOGETHER
    } else {
        0
    }
}

/// How much `m` is the one for `s`: what they have practiced of it, and a head
/// start for a knack.
fn bent(m: &Member, s: Skill) -> u32 {
    m.skills.0[s as usize] + if knack(m) == s { HEAD_START } else { 0 }
}

/// Whether someone who is more the one for `s` has nothing much to do, so `m`
/// leaves it to them, most of the time.
pub fn better_free(m: &Member, others: &[Member], s: Skill) -> bool {
    let mine = bent(m, s);
    others
        .iter()
        .any(|o| !o.guest && bent(o, s) > mine && o.job.idle() && o.rest > 0.3 && o.land.is_none())
}

/// Whether nobody aboard is more the one for `s` than `m`.
pub fn is_the_one(m: &Member, others: &[Member], s: Skill) -> bool {
    let mine = bent(m, s);
    mine > 0 && others.iter().all(|o| o.guest || bent(o, s) <= mine)
}

/// How well two of the crew know each other.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Close {
    Shipmates,
    /// They get on.
    Pals,
    Friends,
    /// Close friends.
    Dear,
}

/// The points each kind of closeness starts at.
const PALS: u32 = 400;
const FRIENDS: u32 = 1_200;
const DEAR: u32 = 4_500;

/// What two of the crew are to each other, the lower id first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bond {
    pub a: u32,
    pub b: u32,
    pub points: u32,
}

impl Bond {
    pub fn close(&self) -> Close {
        match self.points {
            p if p >= DEAR => Close::Dear,
            p if p >= FRIENDS => Close::Friends,
            p if p >= PALS => Close::Pals,
            _ => Close::Shipmates,
        }
    }
}

pub fn points(bonds: &[Bond], a: u32, b: u32) -> u32 {
    let (a, b) = (a.min(b), a.max(b));
    bonds
        .iter()
        .find(|x| x.a == a && x.b == b)
        .map_or(0, |x| x.points)
}

pub fn close(bonds: &[Bond], a: u32, b: u32) -> Close {
    Bond {
        a,
        b,
        points: points(bonds, a, b),
    }
    .close()
}

/// A word rising over someone who has just got better at something, or a
/// heart between two new friends.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pop {
    pub who: u32,
    /// What they got better at; `None` for a heart.
    pub skill: Option<Skill>,
    pub age: u32,
}

/// Steps a pop shows.
pub const POP: u32 = 200;

/// What the boat keeps of how its crew get on.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Growth {
    #[serde(default)]
    pub bonds: Vec<Bond>,
    #[serde(default)]
    pub pops: Vec<Pop>,
}

/// What someone practices at their job, and the points a second of it gives.
fn practice(w: &World, m: &Member) -> Option<(Skill, u32)> {
    let there = m.path.is_empty();
    let at_town = w.moor.is_some_and(|s| s.town.is_some());
    Some(match m.job {
        Job::Fish if there => (Skill::Fishing, 10),
        Job::Build | Job::Repair if there => (Skill::Carpentry, 10),
        // A planter is picked in a second.
        Job::Harvest if there => (Skill::Gardening, 120),
        Job::Cook if there => (Skill::Cooking, 20),
        Job::Chore(Chore::Water) if there => (Skill::Gardening, 25),
        Job::Chore(_) if there => (Skill::Upkeep, 6),
        // A book off the shelf is about whatever they take to.
        Job::Pastime(crate::chores::Pastime::Read) if there => {
            let lit = crate::comforts::shelf_by(&w.boat, m.cell())?;
            (knack(m), if lit { 16 } else { 8 })
        }
        Job::Ashore if m.trip == Trip::Work && at_town => (Skill::Trading, 60),
        Job::Ashore if m.trip == Trip::Work => (Skill::Foraging, 20),
        _ => return None,
    })
}

/// The points a second two of the crew spend together brings them.
fn together(a: &Member, b: &Member, all: &[Member]) -> u32 {
    if a.job == Job::Ashore && b.job == Job::Ashore {
        return u32::from(a.land.is_some() && b.land.is_some());
    }
    if !a.path.is_empty() || !b.path.is_empty() || a.floor != b.floor {
        return 0;
    }
    if crate::chores::opponent(a, all).is_some_and(|o| o.id == b.id)
        || crate::chores::listener(a, all).is_some_and(|o| o.id == b.id)
        || crate::chores::listener(b, all).is_some_and(|o| o.id == a.id)
    {
        return 3;
    }
    if crate::cooking::at_table(a, b) {
        return 2;
    }
    match (a.job, b.job) {
        (Job::Build, Job::Build) if a.site == b.site => 2,
        (Job::Gather, Job::Gather) | (Job::Fish, Job::Fish) => 1,
        _ => 0,
    }
}

/// How readily two of them get on: some pairs just do.
fn liking(a: u32, b: u32) -> u32 {
    [1, 2, 2, 3, 3, 4, 5][(hash3(0x11E, a.min(b), a.max(b)) % 7) as usize]
}

/// A second's practice and company for everyone, and what comes of it.
pub fn step(w: &mut World, events: &mut Vec<Event>) {
    for p in &mut w.growth.pops {
        p.age += 1;
    }
    w.growth.pops.retain(|p| p.age < POP);
    if !w.tick.is_multiple_of(60) || w.crew.is_empty() {
        return;
    }
    // A crew from before they had a bent for anything: one each, as they come.
    for i in 0..w.crew.len() {
        if w.crew[i].knack.is_none() {
            let (had, m) = (&w.crew[..i], &w.crew[i]);
            let k = new_knack(had, hash(m.look, 0x5C1));
            w.crew[i].knack = Some(k);
        }
    }
    let taught = w.fares.aboard(crate::fares::Trade::Teacher);
    let mut said = Vec::new();
    let mut invents = None;
    for i in 0..w.crew.len() {
        let Some((s, n)) = practice(w, &w.crew[i]) else {
            continue;
        };
        let m = &mut w.crew[i];
        let mut n = n;
        if knack(m) == s {
            n += n / 2;
        }
        if taught {
            n += n / 2;
        }
        n += n * crate::cooking::helped(m, w.tick, crate::cooking::Perk::Merry) / 100;
        let had = m.skills.level(s);
        m.skills.0[s as usize] = m.skills.0[s as usize].saturating_add(n);
        let now = m.skills.level(s);
        if now > had {
            let (who, name) = (m.id, m.name());
            w.growth.pops.push(Pop {
                who,
                skill: Some(s),
                age: 0,
            });
            events.push(Event::Grew {
                who,
                skill: s,
                level: now,
            });
            said.push(format!("{name} is {} {} now.", words(now), s.name()));
            // A good cook works out a dish or two of their own.
            if s == Skill::Cooking && now >= 2 {
                invents = Some((name, u32::from(now)));
            }
        }
    }
    if let Some((name, level)) = invents
        && let Some(d) = crate::cooking::invent(w, level)
    {
        events.push(Event::Recipe { dish: d });
        said.push(format!(
            "{name} tries something new at the stove: {}.",
            d.name()
        ));
    }
    let tick = w.tick;
    let common = crate::pairs::Pair::CommonRoom;
    let tables: Vec<_> = (w.boat.cells.iter())
        .map(|c| c.spot())
        .filter(|&s| crate::pairs::partner(&w.boat, common, s).is_some())
        .collect();
    let near = |t: &crate::crew::Spot, m: &Member| {
        let (f, c, r) = m.cell();
        t.0 == f && (t.1 - c).abs() <= 2 && (t.2 - r).abs() <= 2
    };
    let crew = &w.crew;
    let bonds = &mut w.growth.bonds;
    for i in 0..crew.len() {
        for j in i + 1..crew.len() {
            let (a, b) = (&crew[i], &crew[j]);
            let n = together(a, b, crew) * liking(a.id, b.id);
            if n == 0 {
                continue;
            }
            let merry =
                [a, b].map(|m| crate::cooking::helped(m, tick, crate::cooking::Perk::Merry));
            // Over a merry meal it comes a little faster, and by a lit table.
            let cosy = a.floor == b.floor && tables.iter().any(|t| near(t, a) && near(t, b));
            let n = n + n * (merry[0] + merry[1] + if cosy { 50 } else { 0 }) / 100;
            let (x, y) = (a.id.min(b.id), a.id.max(b.id));
            let k = match bonds.iter().position(|o| o.a == x && o.b == y) {
                Some(k) => k,
                None => {
                    bonds.push(Bond {
                        a: x,
                        b: y,
                        points: 0,
                    });
                    bonds.len() - 1
                }
            };
            let had = bonds[k].close();
            bonds[k].points = bonds[k].points.saturating_add(n);
            let now = bonds[k].close();
            if now == had {
                continue;
            }
            let (one, two) = (a.name(), b.name());
            match now {
                Close::Friends => {
                    said.push(format!("{one} and {two} have become friends."));
                }
                Close::Dear => {
                    said.push(format!("{one} and {two} are close friends by now."));
                }
                _ => continue,
            }
            for who in [x, y] {
                w.growth.pops.push(Pop {
                    who,
                    skill: None,
                    age: 0,
                });
            }
            events.push(Event::Friends { a: x, b: y });
        }
    }
    for line in said {
        w.say(line);
    }
}

/// The two of the crew who are closest, if any are friends at all.
pub fn closest(w: &World) -> Option<(usize, usize)> {
    let at = |id: u32| w.crew.iter().position(|m| m.id == id);
    w.growth
        .bonds
        .iter()
        .filter(|b| b.close() >= Close::Friends)
        .filter_map(|b| Some((b.points, at(b.a)?, at(b.b)?)))
        .max_by_key(|&(p, a, _)| (p, std::cmp::Reverse(a)))
        .map(|(_, a, b)| (a, b))
}

/// The friends `m` has aboard, the closest first.
pub fn friends<'a>(w: &'a World, m: &Member) -> Vec<(&'a Member, Close)> {
    let mut out: Vec<_> = w
        .crew
        .iter()
        .filter(|o| o.id != m.id)
        .map(|o| (points(&w.growth.bonds, m.id, o.id), o))
        .map(|(p, o)| {
            (
                p,
                o,
                Bond {
                    a: 0,
                    b: 0,
                    points: p,
                }
                .close(),
            )
        })
        .filter(|&(_, _, c)| c >= Close::Friends)
        .collect();
    out.sort_by_key(|&(p, o, _)| (std::cmp::Reverse(p), o.id));
    out.into_iter().map(|(_, o, c)| (o, c)).collect()
}

/// Who `m` sits down by for a chat: someone settled at something quiet for a
/// while yet, a friend before the rest.
pub fn chat_with<'a>(
    m: &Member,
    others: &'a [Member],
    bonds: &[Bond],
    rng: &mut Rng,
) -> Option<&'a Member> {
    others
        .iter()
        .filter(|o| settled(o, 400))
        .map(|o| {
            let warm = match close(bonds, m.id, o.id) {
                Close::Shipmates => 0,
                Close::Pals => 30,
                Close::Friends => 60,
                Close::Dear => 90,
            };
            (warm + rng.u32() % 100, o)
        })
        .max_by_key(|&(k, o)| (k, o.id))
        .map(|(_, o)| o)
}

/// Whether someone is sitting quietly and will be for `more` steps yet.
pub fn settled(o: &Member, more: u32) -> bool {
    let quiet = match o.job {
        Job::Pastime(Pastime::Read | Pastime::Whittle | Pastime::Paddle | Pastime::Spyglass) => {
            o.work + more < o.spell
        }
        Job::Fish => true,
        _ => false,
    };
    quiet && o.path.is_empty()
}

/// Which of those who are `free` is the one for `s`, by their place in the crew.
pub fn keenest(crew: &[Member], s: Skill, free: impl Fn(&Member) -> bool) -> Option<usize> {
    (0..crew.len())
        .filter(|&i| free(&crew[i]))
        .max_by_key(|&i| (bent(&crew[i], s), std::cmp::Reverse(i)))
}
