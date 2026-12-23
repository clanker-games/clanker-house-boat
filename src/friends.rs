//! Old passengers. One who had a good trip does not forget the boat: a letter
//! from them waits at a town further down, now and then with something in it,
//! and is read out by the lantern that evening. Later they stand on a quay
//! again for another ride. And one who has come back, and finds a bed free
//! when their town comes, may stay for good, as one of the crew.
//!
//! What they remember is what the boat knows of their trip: what they ate,
//! who else sat at the lantern, whether there was a dog.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::boat::Room;
use crate::cooking::Dish;
use crate::crew::{Job, Trip};
use crate::fares::{FROM_GUESTS, GUESTS, Offer, Rider, Trade, What};
use crate::growth::Skill;
use crate::river::hash3;
use crate::stores::{self, Good};
use crate::towns::Town;
use crate::{Event, World};

/// How good a trip has to have been for a letter, and for someone back a
/// second time to want to stay.
pub const FOND: f32 = 0.5;
pub const SMITTEN: f32 = 0.7;
/// Old passengers remembered, and letters kept to read again.
const MOST: usize = 14;
const KEPT: usize = 20;
/// Steps a letter takes to read out.
pub const READING: u32 = 720;
/// The skill someone who stays has already, in points of practice.
const PRACTICED: u32 = 6_000;

/// Someone who once rode along.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Friend {
    pub name: u8,
    pub look: u32,
    pub trade: Trade,
    /// The town they were last set down at, and how many trips they have had.
    pub town: u32,
    pub trips: u32,
    /// The dish they ate last aboard.
    #[serde(default)]
    pub dish: Option<Dish>,
    /// The town their letter waits at, until it is fetched.
    #[serde(default)]
    pub writes: Option<u32>,
    /// The town from which on they wait for another ride.
    #[serde(default)]
    pub again: Option<u32>,
}

/// What comes with a letter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Gift {
    Goods(Good, u32),
    Coins(u32),
}

/// A letter fetched.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Letter {
    pub name: u8,
    pub trade: Trade,
    /// The day it came aboard.
    pub day: u32,
    pub text: String,
}

/// What the boat keeps of its old passengers.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Friends {
    #[serde(default)]
    pub met: Vec<Friend>,
    /// Newest last.
    #[serde(default)]
    pub letters: Vec<Letter>,
    /// How many letters have come in all.
    #[serde(default)]
    pub came: u32,
    /// How many of the newest are still to be read out.
    #[serde(default)]
    pub unread: u32,
    /// Who is reading one out, and since when.
    #[serde(default)]
    pub reader: Option<(u32, u64)>,
    /// Rides given to someone who had ridden before.
    #[serde(default)]
    pub back: u32,
    /// Passengers who stayed for good.
    #[serde(default)]
    pub stayed: u32,
}

impl Friend {
    pub fn name(&self) -> &'static str {
        GUESTS[self.name as usize % GUESTS.len()]
    }

    fn is(&self, name: u8, look: u32) -> bool {
        self.name == name && self.look == look
    }
}

impl Letter {
    pub fn from(&self) -> &'static str {
        GUESTS[self.name as usize % GUESTS.len()]
    }
}

impl Friends {
    /// Whether someone of this name and look has ridden before.
    pub fn knows(&self, name: u8, look: u32) -> bool {
        self.met.iter().any(|f| f.is(name, look))
    }

    /// Who waits at town `n` for another ride.
    pub fn waits(&self, n: u32) -> Option<&Friend> {
        self.met.iter().find(|f| f.again.is_some_and(|a| a <= n))
    }

    /// The one read out now or last.
    pub fn open(&self) -> Option<&Letter> {
        let k = self.letters.len().checked_sub(1 + self.unread as usize)?;
        self.letters.get(k)
    }
}

/// Gives those on a quay other names than the old passengers' and the crew's,
/// or a letter from one Ulric comes while another rides along.
pub fn other_names(w: &World, offers: &mut [Offer]) {
    let known = |name: u8| {
        w.friends.met.iter().any(|f| f.name == name)
            || (w.crew.iter()).any(|m| m.name == FROM_GUESTS + name)
    };
    for i in 0..offers.len() {
        for _ in 0..GUESTS.len() {
            let What::Rider { trade, name, look } = offers[i].what else {
                break;
            };
            let twice = (offers[..i].iter())
                .any(|o| matches!(o.what, What::Rider { name: other, .. } if other == name));
            if !known(name) && !twice {
                break;
            }
            let name = (name + 1) % GUESTS.len() as u8;
            offers[i].what = What::Rider { trade, name, look };
        }
    }
}

/// Puts an old passenger in the place of the first there on the quay of town
/// `n`, if one waits there.
pub fn on_quay(w: &World, n: u32, offers: &mut [Offer]) {
    let Some(f) = w.friends.waits(n) else { return };
    // One a town: the next to come does not take the place of whoever stands
    // there once the first has set off for the boat.
    let mut here = w.fares.riders.iter().filter(|r| r.from == n);
    if here.any(|r| w.friends.knows(r.m.name, r.m.look)) {
        return;
    }
    if let Some(o) = offers.iter_mut().find(|o| o.is_rider()) {
        o.what = What::Rider {
            trade: f.trade,
            name: f.name,
            look: f.look,
        };
    }
}

/// An old passenger has set off along the quay for the boat.
pub fn boards(w: &mut World, name: u8, look: u32) {
    if let Some(f) = w.friends.met.iter_mut().find(|f| f.is(name, look)) {
        f.again = None;
    }
}

/// `r` has just been set down at town `t`: after a good trip they write, and
/// come again.
pub fn set_down(w: &mut World, r: &Rider, t: &Town) {
    let was = w
        .friends
        .met
        .iter()
        .position(|f| f.is(r.m.name, r.m.look))
        .map(|k| w.friends.met.remove(k));
    if r.late || r.joy < FOND {
        return;
    }
    let h = hash3(r.m.look, t.n, 0xF21E);
    w.friends.met.push(Friend {
        name: r.m.name,
        look: r.m.look,
        trade: r.trade,
        town: t.n,
        trips: was.map_or(0, |f| f.trips) + 1,
        dish: w.kitchen.pot.map(|p| p.dish),
        writes: Some(t.n + 2 * (1 + h % 2)),
        // Not all of them at once: the steamer brings one now and another then.
        again: Some(t.n + 2 * (3 + (h >> 4) % 4)),
    });
    if w.friends.met.len() > MOST {
        // The longest ago, of those with nothing on the way.
        let k = w
            .friends
            .met
            .iter()
            .position(|f| f.writes.is_none())
            .unwrap_or(0);
        w.friends.met.remove(k);
    }
}

/// Whether passenger `k`, whose town this is, would sooner stay: back for a
/// second time or more, glad to be, and there is a bed.
pub fn stays(w: &World, k: usize) -> bool {
    let r = &w.fares.riders[k];
    !r.late
        && r.joy >= SMITTEN
        && w.crew.len() < w.crew_room()
        && w.crew.len() < MOST_CREW
        && w.friends.knows(r.m.name, r.m.look)
}

/// No more than this many stay of their own wish: a boat is not a town.
const MOST_CREW: usize = 8;

/// What someone of a trade is best at once they are one of the crew.
pub fn skill(t: Trade) -> Skill {
    match t {
        Trade::Fiddler | Trade::Painter | Trade::Teacher => Skill::Upkeep,
        Trade::Cook | Trade::Doctor => Skill::Cooking,
        Trade::Angler => Skill::Fishing,
        Trade::Carpenter => Skill::Carpentry,
        Trade::Gardener => Skill::Gardening,
        Trade::Sailor => Skill::Foraging,
        Trade::Merchant => Skill::Trading,
    }
}

/// Passenger `k` becomes one of the crew where they stand.
pub fn stay(w: &mut World, k: usize, town: &str, events: &mut Vec<Event>) {
    let r = w.fares.riders.remove(k);
    w.friends.met.retain(|f| !f.is(r.m.name, r.m.look));
    w.friends.stayed += 1;
    w.fares.carried += 1;
    let mut m = r.m;
    let who = w.next_crew;
    w.next_crew += 1;
    m.id = who;
    m.guest = false;
    m.name = FROM_GUESTS + m.name % GUESTS.len() as u8;
    m.joined = w.clock().0;
    m.job = Job::Free;
    m.trip = Trip::Off;
    m.path.clear();
    m.work = 0;
    m.last = None;
    let s = skill(r.trade);
    m.knack = Some(s);
    m.skills.0[Skill::ALL.iter().position(|&x| x == s).unwrap_or(0)] = PRACTICED;
    let name = m.name();
    w.crew.push(m);
    events.push(Event::Joined { who });
    w.say(format!(
        "{name} looks at {town}, then at the boat, and asks to stay. One of the crew now!"
    ));
}

/// One of the crew is back aboard from town `t`: with the post, if there is
/// a letter there for the boat.
pub fn post(w: &mut World, i: usize, t: &Town, events: &mut Vec<Event>) {
    let Some(k) = (w.friends.met.iter()).position(|f| f.writes.is_some_and(|n| n <= t.n)) else {
        return;
    };
    w.friends.met[k].writes = None;
    let f = w.friends.met[k].clone();
    let text = words(w, &f);
    let day = w.clock().0;
    w.friends.letters.push(Letter {
        name: f.name,
        trade: f.trade,
        day,
        text,
    });
    if w.friends.letters.len() > KEPT {
        w.friends.letters.remove(0);
    }
    w.friends.came += 1;
    w.friends.unread = (w.friends.unread + 1).min(w.friends.letters.len() as u32);
    let who = w.crew[i].id;
    let name = w.crew[i].name();
    let with = match gift(w, &f) {
        Some((g, what)) if give(w, g) => format!(", and {what}"),
        _ => String::new(),
    };
    events.push(Event::Post { who });
    w.say(format!(
        "{name} brings back a letter from {} the {}{with}.",
        f.name(),
        f.trade.name()
    ));
}

/// What comes with `f`'s letter: with every other one, something of their own.
fn gift(w: &World, f: &Friend) -> Option<(Gift, &'static str)> {
    if hash3(f.look, f.trips, w.river.seed) % 2 == 1 {
        return None;
    }
    let goods = |g, n, what| Some((Gift::Goods(g, n), what));
    match f.trade {
        Trade::Cook => goods(Good::Food, 4, "a pie wrapped in a cloth"),
        Trade::Gardener => goods(Good::Food, 5, "a basket of beans"),
        Trade::Angler => goods(Good::Food, 4, "a string of smoked trout"),
        Trade::Carpenter => goods(Good::Wood, 8, "a bundle of good planks"),
        Trade::Sailor => goods(Good::Cloth, 4, "a spare sail"),
        Trade::Painter => goods(Good::Cloth, 3, "a roll of canvas"),
        Trade::Doctor => goods(Good::Water, 4, "a jar of cold tea"),
        Trade::Fiddler => goods(Good::Scrap, 4, "a tin of old strings"),
        Trade::Teacher => Some((Gift::Coins(12), "twelve coins the children saved")),
        Trade::Merchant => Some((Gift::Coins(25), "twenty-five coins")),
    }
}

/// Puts a gift where it goes. Returns whether any of it found room.
fn give(w: &mut World, g: Gift) -> bool {
    match g {
        Gift::Goods(g, n) => {
            let caps = stores::caps(&w.boat);
            w.stores.add(g, n, &caps) > 0
        }
        Gift::Coins(n) => {
            w.purse.coins += n;
            w.purse.earned += n;
            true
        }
    }
}

/// What `f` writes.
fn words(w: &World, f: &Friend) -> String {
    let h = hash3(f.look, f.trips, 0x1E77 ^ f.town);
    let town = crate::fares::town_name(w, f.town);
    let dish = f.dish.map_or("supper", Dish::name);
    let pal = w
        .crew
        .get((h >> 9) as usize % w.crew.len().max(1))
        .map_or("the crew", |m| m.name());
    // Something of their own trade, three to each.
    let own: [String; 3] = match f.trade {
        Trade::Fiddler => [
            "I have written a tune about the boat. It goes round and round and ends downstream."
                .into(),
            "I play your evening tunes here now. People ask where I learned them.".into(),
            format!("I named a jig after {pal}. It is a slow one."),
        ],
        Trade::Cook => [
            format!("I put your {dish} on the slate here and it was gone by noon."),
            "The new kitchen is ten times the size of yours, and half as good.".into(),
            "I have burned nothing since I left. I put it down to the practice.".into(),
        ],
        Trade::Angler => [
            "I caught a pike as long as my arm. Nobody saw it, so I am telling you.".into(),
            "There is an eel under the bridge here who knows me by now.".into(),
            "I have been out since dawn and caught a boot. It fits.".into(),
        ],
        Trade::Carpenter => [
            "I am building a boat in the yard. Only a small one. It is your fault.".into(),
            "I have put up a bunk at home, just like yours. The cat has it.".into(),
            format!("Tell {pal} to oil that hinge. I can hear it from here."),
        ],
        Trade::Gardener => [
            format!("The beans are up. I named the tallest after {pal}."),
            "I have planted a row right down to the water, so you will see it as you pass.".into(),
            "The slugs have had the lettuce. I hope they enjoyed it.".into(),
        ],
        Trade::Doctor => [
            "Eat something green now and then, and go to bed. That is medical advice.".into(),
            "I tell everyone who cannot sleep to go and look at a river.".into(),
            "Half the town had a cold. I sent them all your recipe.".into(),
        ],
        Trade::Painter => [
            "I painted the boat, lanterns and all. It hangs over the stove.".into(),
            "I cannot get the green of that water right. I shall have to come back.".into(),
            format!("I sold a picture of {pal} asleep on deck. I hope that is all right."),
        ],
        Trade::Sailor => [
            "I have signed on with the paddle steamer. Look out for my hat.".into(),
            "I have been on faster boats. I would not go back to one.".into(),
            "The big ships are all very well, but nobody aboard one waves.".into(),
        ],
        Trade::Teacher => [
            "The children all drew your boat. One of them gave it wings.".into(),
            "We did sums today with your miles. Nobody could believe them.".into(),
            "I read the class your log. They want to know what happens next.".into(),
        ],
        Trade::Merchant => [
            "I sold forty hats this week. I kept the one I wore aboard.".into(),
            "Business is good. I still count it out on a crate, for old times' sake.".into(),
            "I was offered a fine price for a boat like yours. I said it was not for sale.".into(),
        ],
    };
    let first = &own[(h >> 3) as usize % own.len()];
    let mut more = vec![
        format!("All of {town} has heard about the {dish}."),
        "My bed at home does not rock. I sleep the worse for it.".to_string(),
        "I still wake up expecting the river to be going by.".to_string(),
        "If you see me on a quay again, slow down.".to_string(),
        "Last night I looked for your lights on the water.".to_string(),
        "It was the best few days of my year.".to_string(),
        "Mind the rocks, and each other.".to_string(),
        "I left a sock aboard. Keep it.".to_string(),
        "Is there still a place by the lantern?".to_string(),
    ];
    if !first.contains(pal) {
        more.push(format!("Tell {pal} I was right about the weather."));
        more.push(format!("{pal} still owes me a game of cards."));
    }
    if w.pet.is_some() {
        more.push("Nobody here believes me about the dog.".to_string());
        more.push("Scratch Biscuit behind the ears from me.".to_string());
    }
    let second = &more[(h >> 16) as usize % more.len()];
    format!("{first} {second}")
}

/// Each step: of an evening, with a letter unread, whoever has sat down by the
/// lantern reads it out, and it does everyone there good.
pub fn step(w: &mut World, events: &mut Vec<Event>) {
    let sat = |m: &crate::crew::Member| m.job == Job::Gather && m.path.is_empty();
    if let Some((who, since)) = w.friends.reader {
        let over = w.tick >= since + u64::from(READING);
        if over || w.member(who).is_none_or(|m| !sat(m)) {
            w.friends.reader = None;
            if over {
                for m in w
                    .crew
                    .iter_mut()
                    .chain(w.fares.riders.iter_mut().map(|r| &mut r.m))
                    .filter(|m| sat(m))
                {
                    m.rest = (m.rest + 0.1).min(1.0);
                }
            }
        }
        return;
    }
    if w.friends.unread == 0 || w.tales.telling.is_some() || !w.tick.is_multiple_of(30) {
        return;
    }
    // Once there is someone to read it to, or nobody else aboard.
    let here = w.crew.iter().filter(|m| sat(m)).count();
    if here < w.crew.len().min(2) {
        return;
    }
    let Some(m) = w
        .crew
        .iter()
        .filter(|m| sat(m))
        .max_by_key(|m| (hash3(m.id, w.friends.came, 7), m.id))
    else {
        return;
    };
    let (who, name) = (m.id, m.name());
    w.friends.unread -= 1;
    w.friends.reader = Some((who, w.tick));
    let Some(l) = w.friends.open() else {
        return;
    };
    let from = l.from();
    events.push(Event::Read { who });
    let by = if w.boat.count(Room::Lantern) > 0 {
        "lantern"
    } else {
        "stove"
    };
    w.say(format!("{name} reads out {from}'s letter by the {by}."));
}

/// How it shows: the letter in the reader's hands, over the crew.
pub fn draw(w: &World, d: &mut DrawList) {
    use crate::colors::{ROOF2, STONE3, WHITE};
    let Some((who, since)) = w.friends.reader else {
        return;
    };
    let shown = w.shown_floor();
    let Some(m) = w.member(who).filter(|m| m.floor <= shown) else {
        return;
    };
    if w.build.open {
        return;
    }
    d.camera(w.camera);
    let p = crate::draw::fl(m.world(&w.boat) + crate::chores_draw::seat(m));
    let nod = f32::from(u8::from((w.tick - since) / 40 % 2 == 1));
    let r = Rect::new(p.x - 4.0, p.y - 4.0 + nod, 8.0, 6.0);
    d.rect(r, WHITE).tag("letter", who);
    for (k, len) in [5.0, 6.0].into_iter().enumerate() {
        d.rect(
            Rect::new(r.x + 1.0, r.y + 1.0 + 2.0 * k as f32, len, 1.0),
            STONE3,
        )
        .tag("letter", who);
    }
    d.rect(Rect::new(r.x + 6.0, r.y + 4.0, 1.0, 1.0), ROOF2)
        .tag("letter", who);
}

/// The letter itself while it is read out, a sheet of paper over the log.
pub fn sheet(w: &World, d: &mut DrawList) {
    use crate::colors::{INK, ROOF1, SAND1, WHITE};
    if w.friends.reader.is_none() || w.build.open || w.journal {
        return;
    }
    let Some(l) = w.friends.open() else { return };
    d.camera(Vec2::ZERO);
    let lines = crate::draw::wrap(&l.text, SHEET);
    let r = Rect::new(
        6.0,
        crate::VIEW_H - 56.0 - 11.0 * (lines.len() + 1) as f32,
        8.0 * SHEET as f32 + 12.0,
        11.0 * (lines.len() + 1) as f32 + 9.0,
    );
    d.rect(Rect::new(r.x + 2.0, r.y + 2.0, r.w, r.h), INK)
        .blend(Blend::Darker)
        .tag("letter_sheet", 0);
    d.rect(r, WHITE).tag("letter_sheet", 0);
    d.rect_outline(r, SAND1).tag("letter_sheet", 0);
    let mut y = r.y + 6.0;
    let mut put = |text: String, c| {
        d.text(vec2(r.x + 7.0, y), text, c).tag("letter_sheet", 1);
        y += 11.0;
    };
    for line in lines {
        put(line, INK);
    }
    let sign = format!("{} the {}", l.from(), l.trade.name());
    put(format!("{sign:>SHEET$}"), ROOF1);
}

/// Letters across the sheet.
const SHEET: usize = 36;
