//! The weather, picked for each day from the seed, and the light of the hour.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::river::hash3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Weather {
    Clear,
    Cloudy,
    Rain,
    Storm,
    Fog,
}

impl Weather {
    pub const ALL: [Weather; 5] = [
        Weather::Clear,
        Weather::Cloudy,
        Weather::Rain,
        Weather::Storm,
        Weather::Fog,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Weather::Clear => "clear",
            Weather::Cloudy => "cloudy",
            Weather::Rain => "rain",
            Weather::Storm => "storm",
            Weather::Fog => "fog",
        }
    }

    pub fn wet(self) -> bool {
        matches!(self, Weather::Rain | Weather::Storm)
    }
}

/// The weather of a day, from 1. The first day is always clear.
pub fn of_day(seed: u32, day: u32) -> Weather {
    if day <= 1 {
        return Weather::Clear;
    }
    match hash3(seed, 0x3EA7, day) % 20 {
        0..=8 => Weather::Clear,
        9..=12 => Weather::Cloudy,
        13..=16 => Weather::Rain,
        17 => Weather::Storm,
        _ => Weather::Fog,
    }
}

/// The season, from the day: it turns every few days, starting in summer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Season {
    Summer,
    Autumn,
    Winter,
    Spring,
}

impl Season {
    pub const ALL: [Season; 4] = [
        Season::Summer,
        Season::Autumn,
        Season::Winter,
        Season::Spring,
    ];

    /// The season of a day, from 1, with `days` days to each season.
    pub fn of_day(day: u32, days: u32) -> Season {
        Season::ALL[((day.saturating_sub(1) / days.max(1)) % 4) as usize]
    }

    pub fn name(self) -> &'static str {
        match self {
            Season::Summer => "SUMMER",
            Season::Autumn => "AUTUMN",
            Season::Winter => "WINTER",
            Season::Spring => "SPRING",
        }
    }
}

/// Whether the hour is night: the crew sleep, the lanterns are lit.
pub fn is_night(hour: f32) -> bool {
    !(DAWN..20.5).contains(&hour)
}

/// The hour night ends.
pub const DAWN: f32 = 6.0;

fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    let ch = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color::rgb(ch(a.r, b.r), ch(a.g, b.g), ch(a.b, b.b))
}

/// The light that falls everywhere at an hour, in a weather: white at noon,
/// warm at dusk and dawn, dark blue at night, greyer when it is wet.
pub fn ambient(hour: f32, weather: Weather) -> Color {
    let night = Color::rgb(46, 54, 96);
    let dusk = Color::rgb(232, 168, 132);
    let day = Color::WHITE;
    let c = if (8.0..18.5).contains(&hour) {
        day
    } else if (18.5..20.0).contains(&hour) {
        mix(day, dusk, (hour - 18.5) / 1.5)
    } else if (20.0..21.5).contains(&hour) {
        mix(dusk, night, (hour - 20.0) / 1.5)
    } else if (5.0..6.5).contains(&hour) {
        mix(night, dusk, (hour - 5.0) / 1.5)
    } else if (6.5..8.0).contains(&hour) {
        mix(dusk, day, (hour - 6.5) / 1.5)
    } else {
        night
    };
    match weather {
        Weather::Clear => c,
        Weather::Cloudy | Weather::Fog => mix(c, Color::rgb(150, 156, 170), 0.25),
        Weather::Rain => mix(c, Color::rgb(110, 120, 140), 0.35),
        Weather::Storm => mix(c, Color::rgb(70, 78, 100), 0.5),
    }
}

/// Lightning in a storm comes in blocks of six steps: whether block `b` opens
/// with a flash. About one every 45 seconds.
pub fn flash_in_block(seed: u32, b: u64) -> bool {
    crate::river::hash3(seed ^ 0x11, b as u32, (b >> 32) as u32).is_multiple_of(450)
}

/// Steps from a flash to its thunder: a near strike cracks at once, a far one
/// rolls in up to two seconds later.
pub fn thunder_delay(seed: u32, b: u64) -> u64 {
    10 + u64::from(crate::river::hash3(seed ^ 0x7B, b as u32, 5) % 110)
}
