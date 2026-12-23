//! The crew ask for things. They keep the boat running by themselves, but how
//! it grows is the player's: when someone sleeps on the boards, the stove cannot
//! cook for everyone or the crates are full, one of them asks, and the player
//! decides whether to mark the piece out. An ask goes once a piece of that kind
//! is marked out, or once what it was about has passed.

use serde::{Deserialize, Serialize};

use crate::World;
use crate::boat::Room;
use crate::build::Tool;
use crate::stores::{self, Good};

/// Steps between looks at what the crew lack.
pub const EVERY: u32 = 600;

/// The most asks open at once.
pub const MOST: usize = 3;

/// Steps after an ask goes before the same thing is asked for again.
pub const AGAIN: u64 = 60 * 120;

/// The crew one stove cooks for.
pub const STOVE_FEEDS: usize = 4;

/// Steps an ask's bubble shows over the one who asked.
pub const BUBBLE: u64 = 60 * 6;

/// What the ask is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Why {
    /// Someone has no bed to sleep in.
    NoBed,
    /// No stove, or too many aboard for the stoves there are.
    Stove,
    /// A good has no more room in the crates.
    Full(Good),
    /// Water runs low and few barrels catch the rain.
    Water,
    /// Food runs low and few planters grow it.
    Food,
    /// Hardly any open deck to stand on.
    Deck,
    /// Evenings with no lantern to gather round.
    Dark,
    /// People were left on a quay for want of a guest bunk.
    Guest,
}

/// One ask, open until met or past.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ask {
    /// The piece that would answer it.
    pub tool: Tool,
    pub why: Why,
    /// The crew member who asked.
    pub who: u32,
    /// The step it was asked.
    pub at: u64,
    /// Whether build mode has been opened on it.
    #[serde(default)]
    pub seen: bool,
}

impl Ask {
    /// The ask in words, as the one who asked would put it.
    pub fn words(&self, name: &str, crew: usize) -> String {
        match self.why {
            Why::NoBed => format!("{name} lies down on the boards and asks for a bed."),
            Why::Stove if crew <= STOVE_FEEDS => {
                format!("{name} asks for a stove to cook on and to keep the night off.")
            }
            Why::Stove => format!("{name} asks for another stove: one cannot cook for {crew}."),
            Why::Full(g) => format!(
                "{name} asks for a {}: there is no more room for {}.",
                stores::store_for(g).name().to_lowercase(),
                g.name()
            ),
            Why::Water => format!("{name} asks for another rain barrel: the water runs low."),
            Why::Food => format!("{name} asks for another planter: the food runs low."),
            Why::Deck => format!("{name} asks for more hull: there is hardly room to stand."),
            Why::Dark => format!("{name} asks for a lantern for the evenings."),
            Why::Guest => {
                format!("{name} asks for a guest bunk: folk on the quays pay for a ride.")
            }
        }
    }

    /// A few words for the build bar's line.
    pub fn short(&self, name: &str) -> String {
        let what = match self.why {
            Why::NoBed => "sleeps on the boards",
            Why::Stove => "wants it to cook for all",
            Why::Full(_) => "has no room to stow more",
            Why::Water => "finds the water low",
            Why::Food => "finds the food low",
            Why::Deck => "has hardly room to stand",
            Why::Dark => "wants light of an evening",
            Why::Guest => "saw folk waiting on a quay",
        };
        format!("ASKS: {name} {what}")
    }
}

/// Whether what an ask is about still holds on the boat as planned.
fn holds(w: &World, why: Why) -> bool {
    let b = w.planned_boat();
    let caps = stores::caps(&w.boat);
    let crew = w.crew.len();
    match why {
        Why::NoBed => b.count(Room::Bed) < crew,
        Why::Stove => crate::pairs::fed(&b) < crew.max(1),
        Why::Full(g) => w.stores.get(g) >= caps.get(g) && stores::caps(&b).get(g) <= caps.get(g),
        Why::Water => {
            w.stores.water * 4 < caps.water && b.count(Room::Barrel) < 1 + crew.div_ceil(2)
        }
        Why::Food => w.stores.food * 4 < caps.food && b.count(Room::Planter) < crew,
        Why::Deck => {
            b.cells
                .iter()
                .filter(|c| c.floor == 0 && c.room == Room::Deck)
                .count()
                < 2
        }
        Why::Dark => b.count(Room::Lantern) == 0 && crew >= 2,
        // One bunk opens the trade; how many there are is the player's.
        Why::Guest => {
            b.count(Room::Bunk) == 0
                && !w.fares.no_riders
                && (crate::fares::wants_bunk(w)
                    || (w.fares.left_at > 0 && w.tick < w.fares.left_tick + 60 * 150))
        }
    }
}

/// What the crew would ask for now, if anything, first the most pressing.
fn wanted(w: &World) -> Option<(Why, Tool)> {
    let crew = w.crew.len();
    let mut out = Vec::new();
    // While the boat still lies beside those who wait there is little time.
    if crate::fares::wants_bunk(w) {
        out.push((Why::Guest, Tool::Room(Room::Bunk)));
    }
    // A bed is asked for at night, once someone is going without.
    if w.night() {
        out.push((Why::NoBed, Tool::Room(Room::Bed)));
    }
    out.push((Why::Stove, Tool::Room(Room::Stove)));
    out.push((Why::Water, Tool::Room(Room::Barrel)));
    out.push((Why::Food, Tool::Room(Room::Planter)));
    for g in [Good::Wood, Good::Food, Good::Scrap, Good::Cloth] {
        out.push((Why::Full(g), Tool::Room(stores::store_for(g))));
    }
    out.push((Why::Deck, Tool::Hull));
    if w.evening() && crew >= 2 {
        out.push((Why::Dark, Tool::Room(Room::Lantern)));
    }
    out.push((Why::Guest, Tool::Room(Room::Bunk)));
    out.into_iter().find(|&(why, tool)| {
        holds(w, why)
            && !w.asks.iter().any(|a| a.tool == tool)
            && !w
                .asks_past
                .iter()
                .any(|&(t, at)| t == tool && w.tick < at + AGAIN)
    })
}

/// Who asks: the newest aboard for a bed, else one of the crew in turn.
fn asker(w: &World, why: Why) -> Option<u32> {
    if why == Why::NoBed {
        return w.crew.last().map(|m| m.id);
    }
    let n = w.crew.len();
    (n > 0).then(|| w.crew[(w.tick / u64::from(EVERY)) as usize % n].id)
}

/// The crew's asks over a step: those met or past go, and now and then a new one.
pub fn step(w: &mut World) {
    if w.crew.is_empty() || !w.tick.is_multiple_of(u64::from(EVERY)) {
        return;
    }
    let tick = w.tick;
    let (keep, gone): (Vec<Ask>, Vec<Ask>) = std::mem::take(&mut w.asks)
        .into_iter()
        .partition(|a| holds(w, a.why));
    w.asks = keep;
    for a in gone {
        w.asks_past.push((a.tool, tick));
    }
    w.asks_past.retain(|&(_, at)| tick < at + AGAIN);
    if w.build.open {
        return;
    }
    let Some((why, tool)) = wanted(w) else { return };
    let Some(who) = asker(w, why) else { return };
    if w.asks.len() >= MOST {
        // Only somebody waiting on the quay now takes the place of an older ask.
        if why != Why::Guest || !crate::fares::wants_bunk(w) {
            return;
        }
        w.asks.remove(0);
    }
    let ask = Ask {
        tool,
        why,
        who,
        at: tick,
        seen: false,
    };
    let name = w.member(who).map_or("Someone", |m| m.name());
    let line = ask.words(name, w.crew.len());
    w.asks.push(ask);
    w.say(line);
}

/// Opening build mode on an ask not yet looked at picks its piece and puts the
/// cursor where it would go.
pub fn open_on(w: &mut World) {
    let Some(i) = w.asks.iter().rposition(|a| !a.seen) else {
        return;
    };
    let tool = w.asks[i].tool;
    for a in &mut w.asks {
        a.seen = true;
    }
    if let Some(slot) = crate::build::BAR.iter().position(|&t| t == tool) {
        w.build.tool = slot;
    }
    let b = w.planned_boat();
    if let Some((f, col, row)) = crate::build::best_spot(&b, &w.river, tool) {
        w.build.floor = f;
        w.build.cursor = (col, row);
    }
}

/// A small bubble with the piece asked for over whoever asked, for a few
/// seconds after the ask.
pub fn draw(w: &World, d: &mut engine::prelude::DrawList) {
    use crate::colors::*;
    use engine::prelude::*;
    d.camera(w.camera);
    for (k, a) in w.asks.iter().enumerate() {
        if w.tick >= a.at + BUBBLE || w.build.open {
            continue;
        }
        let Some(m) = w.member(a.who) else { continue };
        let p = m.world(&w.boat) + vec2(-6.0, -24.0);
        let r = Rect::new(p.x.floor(), p.y.floor(), 14.0, 12.0);
        let id = k as u32;
        d.rect(Rect::new(r.x - 1.0, r.y - 1.0, r.w + 2.0, r.h + 2.0), INK)
            .tag("ask_bubble", id);
        d.rect(r, WHITE).tag("ask_bubble", id);
        d.rect(Rect::new(r.x + 5.0, r.bottom(), 3.0, 2.0), WHITE)
            .tag("ask_bubble", id);
        let cell_r = Rect::new(r.x + 2.0, r.y + 1.0, 10.0, 10.0);
        match a.tool {
            Tool::Room(room) => {
                let cell = crate::boat::BoatCell {
                    fill: 1200,
                    ..crate::boat::BoatCell::new(0, 0, 0, room)
                };
                d.rect(cell_r, WOOD2).tag("ask_bubble", id);
                crate::boat_draw::room(w, d, cell_r, &cell);
            }
            _ => {
                d.rect(cell_r, WOOD2).tag("ask_bubble", id);
                d.rect(Rect::new(cell_r.x, cell_r.y + 3.0, 10.0, 1.0), WOOD1)
                    .tag("ask_bubble", id);
                d.rect(Rect::new(cell_r.x, cell_r.y + 6.0, 10.0, 1.0), WOOD1)
                    .tag("ask_bubble", id);
            }
        }
    }
}

/// The open ask for a piece, if one of the crew asked for it.
pub fn for_tool(w: &World, tool: Tool) -> Option<&Ask> {
    w.asks.iter().find(|a| a.tool == tool)
}
