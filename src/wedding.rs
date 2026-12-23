//! Once in a voyage, on a fine evening out of winter with a second floor built and
//! six or more aboard, two of the crew are wed on deck: the log tells it,
//! confetti flies over the boat for a while, and the voyage log keeps it.

use serde::{Deserialize, Serialize};

use crate::colors::*;
use crate::river::{hash, unit};
use crate::weather::{Season, Weather};
use crate::{Event, World};
use engine::prelude::*;

/// The wedding, once it has been.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Wedding {
    /// The two who were wed, by name as the log told it.
    pub names: (String, String),
    pub day: u32,
    /// The step it happened on, for the confetti.
    pub tick: u64,
}

/// How many aboard before there is a wedding.
pub const CREW: usize = 6;
/// Steps the confetti flies.
pub const CONFETTI: u64 = 900;

/// Holds the wedding when its evening comes.
pub fn step(w: &mut World, events: &mut Vec<Event>) {
    if w.wedding.is_some() || w.crew.len() < CREW || w.boat.top_floor() < 1 {
        return;
    }
    let (day, hour) = w.clock();
    if w.season() == Season::Winter
        || !(18.0..19.0).contains(&hour)
        || !matches!(w.weather(), Weather::Clear | Weather::Cloudy)
    {
        return;
    }
    let n = w.crew.len();
    let a = w.rng.u32() as usize % n;
    let b = (a + 1 + w.rng.u32() as usize % (n - 1)) % n;
    // The two who are closest, once any are friends.
    let (a, b) = crate::growth::closest(w).unwrap_or((a, b));
    // Two who share a name read as one: they wait for another evening.
    if w.crew[a].name() == w.crew[b].name() {
        return;
    }
    let names = (w.crew[a].name().to_string(), w.crew[b].name().to_string());
    w.say(format!(
        "{} and {} are wed on deck this evening, under the bunting.",
        names.0, names.1
    ));
    if w.pet.is_some() {
        w.say("Everyone cheers, and Biscuit barks along.");
    } else {
        w.say("Everyone cheers.");
    }
    events.push(Event::Wedding);
    w.wedding = Some(Wedding {
        names,
        day,
        tick: w.tick,
    });
}

/// Confetti over the boat for a while after the wedding.
pub fn draw(w: &World, d: &mut DrawList) {
    let Some(wed) = &w.wedding else {
        return;
    };
    let age = w.tick.saturating_sub(wed.tick);
    if age >= CONFETTI {
        return;
    }
    let hull = w.boat.hull_rect();
    let fade = 1.0 - age as f32 / CONFETTI as f32;
    let count = (110.0 * fade) as u32 + 10;
    const COLORS: [Color; 5] = [
        Color::rgb(245, 120, 175),
        Color::rgb(255, 225, 90),
        Color::rgb(130, 200, 250),
        Color::rgb(150, 235, 170),
        WHITE,
    ];
    for i in 0..count {
        // Each piece falls for a while, then starts again somewhere new.
        let life = 90 + (hash(i, 7) % 60) as u64;
        let round = ((age + u64::from(hash(i, 3)) % life) / life) as u32;
        let t = ((age + u64::from(hash(i, 3)) % life) % life) as f32 / life as f32;
        let h = hash(hash(i, round), wed.tick as u32);
        let x = hull.x - 10.0 + unit(h) * (hull.w + 20.0);
        let y0 = hull.y - 24.0 + unit(hash(h, 1)) * hull.h;
        let drift = trig::sin(t * 6.0 + i as f32) * 3.0;
        let p = crate::draw::fl(vec2(x + drift, y0 + t * 30.0));
        let c = COLORS[(hash(h, 2) % 5) as usize];
        let flip = (w.tick / 6 + u64::from(i)).is_multiple_of(2);
        let (wide, tall) = if flip { (3.0, 2.0) } else { (2.0, 3.0) };
        d.rect(Rect::new(p.x, p.y, wide, tall), c)
            .tag("confetti", i);
    }
}
