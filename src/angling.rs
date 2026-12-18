//! The angling match at the floating market: for six hours of the clock every
//! fish caught aboard, by the rod or by the crew, is weighed against the best
//! of the market's own anglers. Beat it for first prize.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::fish::{self, Kind, Water};
use crate::river::hash3;
use crate::stores::{self, Good};
use crate::{Event, World, flotsam};

/// How long the match runs, in hours of the clock: a minute of play with the
/// default four-minute day.
pub const HOURS: f32 = 6.0;

/// Who the boat is up against, by lap.
const RIVALS: [&str; 5] = [
    "the lock keeper",
    "the miller's daughter",
    "old Tam from the barge",
    "a boy with a bent pin",
    "the ferryman",
];

/// A catch weighed in.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Weighed {
    pub kind: Kind,
    pub lb: f32,
    /// Who caught it: a crew member's name, or empty for the rod.
    pub who: String,
}

impl Weighed {
    /// "Mae's 2.4 lb perch", or "your 2.4 lb perch".
    pub fn told(&self) -> String {
        let whose = if self.who.is_empty() {
            "your".to_string()
        } else {
            format!("{}'s", self.who)
        };
        format!("{whose} {:.1} lb {}", self.lb, self.kind.name())
    }
}

/// A match under way.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Match {
    /// The step it ends on.
    pub ends: u64,
    /// The lap of the market, for the prize and the rival.
    pub lap: u32,
    /// The rival's catch to beat.
    pub rival: Weighed,
    /// The boat's best so far.
    pub best: Option<Weighed>,
}

impl Match {
    /// Whether the boat's best beats the rival.
    pub fn winning(&self) -> bool {
        self.best.as_ref().is_some_and(|b| b.lb > self.rival.lb)
    }

    /// Steps left.
    pub fn left(&self, tick: u64) -> u64 {
        self.ends.saturating_sub(tick)
    }
}

/// Opens a match at the market on lap `lap`: the rival's fish is the best of
/// three long casts the river here would give its old hands, and never a tiddler.
pub fn open(w: &World, lap: u32) -> Match {
    let water = Water::here(w);
    let mut rival = (Kind::Perch, 0.0f32);
    for i in 0..3 {
        let h = hash3(w.river.seed ^ 0xA761, lap, i);
        let (kind, lb) = fish::roll(h, &water, true);
        if kind.is_fish() && !matches!(kind, Kind::GoldenCarp | Kind::Minnow) && lb > rival.1 {
            let (lo, hi) = kind.weights();
            rival = (kind, lb.max(((lo + (hi - lo) * 0.3) * 10.0).round() / 10.0));
        }
    }
    if rival.1 <= 0.0 {
        rival = (Kind::Perch, 1.2);
    }
    let len = w.tuning.day.length.max(1) as f32 * HOURS / 24.0;
    Match {
        ends: w.tick + len as u64,
        lap,
        rival: Weighed {
            kind: rival.0,
            lb: rival.1,
            who: RIVALS[(lap as usize) % RIVALS.len()].to_string(),
        },
        best: None,
    }
}

/// Weighs in a catch, if a match is on; says so when it takes the lead.
pub fn weigh(w: &mut World, kind: Kind, lb: f32, who: &str) {
    let Some(m) = w.angling.as_mut() else {
        return;
    };
    if !kind.is_fish() || m.best.as_ref().is_some_and(|b| b.lb >= lb) {
        return;
    }
    let was_winning = m.winning();
    m.best = Some(Weighed {
        kind,
        lb,
        who: who.to_string(),
    });
    if m.winning() {
        let line = if was_winning {
            format!(
                "{} goes to the top of the match board.",
                cap(&m.best.as_ref().unwrap().told())
            )
        } else {
            format!(
                "{} beats {}'s {:.1} lb {}! For now.",
                cap(&m.best.as_ref().unwrap().told()),
                m.rival.who,
                m.rival.lb,
                m.rival.kind.name()
            )
        };
        w.say(line);
    }
}

/// Ends the match when its time is up and hands out the prize.
pub fn step(w: &mut World, events: &mut Vec<Event>) {
    let Some(m) = w.angling.as_ref() else {
        return;
    };
    if w.tick < m.ends {
        return;
    }
    let m = w.angling.take().unwrap();
    let rival = format!(
        "{}'s {:.1} lb {}",
        m.rival.who,
        m.rival.lb,
        m.rival.kind.name()
    );
    let caps = stores::caps(&w.boat);
    let at = w.boat.center();
    match &m.best {
        Some(best) if m.winning() => {
            let more = m.lap.min(3) * 2;
            let cloth = w.stores.add(Good::Cloth, 6 + more, &caps);
            let scrap = w.stores.add(Good::Scrap, 4 + more, &caps);
            for (good, amount, dy) in [(Good::Cloth, cloth, -10.0), (Good::Scrap, scrap, -20.0)] {
                if amount > 0 {
                    w.flotsam.popups.push(flotsam::Popup {
                        pos: at + vec2(0.0, dy),
                        good,
                        amount,
                        age: 0,
                    });
                }
            }
            w.say(format!(
                "The market bell: {} wins the angling match over {rival}. First prize, a bolt of sailcloth and a box of tools!",
                best.told()
            ));
            w.matches_won += 1;
            events.push(Event::MatchOver { won: true });
        }
        Some(best) => {
            let food = w.stores.add(Good::Food, 4, &caps);
            if food > 0 {
                w.flotsam.popups.push(flotsam::Popup {
                    pos: at + vec2(0.0, -10.0),
                    good: Good::Food,
                    amount: food,
                    age: 0,
                });
            }
            w.say(format!(
                "The market bell: {rival} wins the angling match. {} comes second, for a jar of honey.",
                cap(&best.told())
            ));
            events.push(Event::MatchOver { won: false });
        }
        None => {
            w.say(format!(
                "The market bell: {rival} wins the angling match. We had nothing to weigh in."
            ));
            events.push(Event::MatchOver { won: false });
        }
    }
}

/// The first letter in capitals.
fn cap(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// The match's line under the top bar: time left and the weight to beat.
pub fn hud(w: &World, d: &mut DrawList) {
    let Some(m) = &w.angling else {
        return;
    };
    let hours = m.left(w.tick) as f32 / w.tuning.day.length.max(1) as f32 * 24.0;
    let line = match &m.best {
        Some(b) if m.winning() => {
            format!("MATCH {:.0}H LEFT  LEADING {:.1} LB", hours.ceil(), b.lb)
        }
        _ => format!(
            "MATCH {:.0}H LEFT  TO BEAT {:.1} LB",
            hours.ceil(),
            m.rival.lb
        ),
    };
    let color = if m.winning() {
        crate::colors::FIELD3
    } else {
        crate::colors::WHITE
    };
    let wide = 8.0 * line.len() as f32 + 6.0;
    d.rect(
        Rect::new(crate::VIEW_W - wide, 23.0, wide, 11.0),
        crate::draw::PANEL,
    )
    .tag("match_hud", 0);
    d.text(vec2(crate::VIEW_W - wide + 3.0, 25.0), line, color)
        .tag("match_hud", 0);
}
