//! Each of the crew has a birthday, one day in the year of four seasons. At
//! noon on it the log says so, and they wear a paper party hat until night.

use crate::crew::Member;
use crate::river::hash3;
use crate::{Event, World};

/// The hour the birthday is told, and the hour the hat comes off.
pub const NOON: f32 = 12.0;
pub const HAT_OFF: f32 = 21.0;

/// Days in the year: four seasons.
pub fn year(w: &World) -> u32 {
    4 * w.tuning.day.season_days.max(1)
}

/// The day of the year, from 0, that is this one's birthday.
pub fn day_of(w: &World, m: &Member) -> u32 {
    hash3(w.river.seed ^ 0xB1D, u32::from(m.name), 0xCA4E) % year(w)
}

/// Whether today is this one's birthday.
pub fn today(w: &World, m: &Member) -> bool {
    let (day, _) = w.clock();
    (day - 1) % year(w) == day_of(w, m)
}

/// Whether they wear the party hat now.
pub fn hat(w: &World, m: &Member) -> bool {
    let (_, hour) = w.clock();
    (NOON..HAT_OFF).contains(&hour) && today(w, m)
}

/// Tells the birthday at noon.
pub fn step(w: &mut World, events: &mut Vec<Event>) {
    let (_, hour) = w.clock();
    if hour < NOON || w.tick == 0 {
        return;
    }
    w.tick -= 1;
    let (_, before) = w.clock();
    w.tick += 1;
    if before >= NOON {
        return;
    }
    let names: Vec<&'static str> = w
        .crew
        .iter()
        .filter(|m| today(w, m))
        .map(|m| m.name())
        .collect();
    for name in names {
        if w.pet.is_some() {
            w.say(format!(
                "It's {name}'s birthday. There's cake on deck, and Biscuit gets a crumb."
            ));
        } else {
            w.say(format!("It's {name}'s birthday. There's cake on deck."));
        }
        events.push(Event::Birthday);
    }
}
