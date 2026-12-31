//! House Boat: a houseboat that only drifts downstream. See docs/design.md.
//!
//! `World` holds the whole state; each system is a module with its own step and
//! draw, called in a fixed order from `step` and `draw` here.

pub mod angling;
pub mod asks;
pub mod birthday;

/// Steps after a haul's sound before another haul makes one.
pub const LANDED_GAP: u64 = 12;
pub mod boat;
pub mod boat_draw;
pub mod build;
pub mod cat;
pub mod chores;
pub mod chores_draw;
pub mod colors;
pub mod comforts;
pub mod cooking;
pub mod cooking_draw;
pub mod country_draw;
pub mod crew;
pub mod draw;
pub mod fares;
pub mod fares_draw;
pub mod figure_draw;
pub mod fish;
pub mod flotsam;
pub mod forks;
pub mod friends;
pub mod growth;
pub mod growth_draw;
pub mod gull;
pub mod ice;
pub mod landmarks;
pub mod landmarks_draw;
pub mod lessons;
pub mod map;
pub mod menu;
pub mod midwinter;
pub mod milestones;
pub mod moor;
pub mod nature_draw;
pub mod pairs;
pub mod pairs_draw;
pub mod pet;
pub mod plans;
pub mod river;
pub mod save;
pub mod scenarios;
pub mod shore;
pub mod stores;
pub mod tales;
pub mod tolls;
pub mod towns;
pub mod towns_draw;
pub mod traffic;
pub mod weather;
pub mod wedding;
pub mod wildlife;
pub mod wishes;

use landmarks::Landmark;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use boat::{Boat, BoatTuning, Knock, Room};
use build::{BuildMode, BuildTuning, Refusal, Tool};
use crew::{CrewTuning, Deed, Job, Member};
use flotsam::{Flotsam, FlotsamTuning, Kind};
use river::River;
use stores::{Good, Stores};
use tolls::Toll;
use weather::Weather;

/// The canvas: 640 by 360, shown ×2 in a 1280 by 720 window.
pub const VIEW_W: f32 = 640.0;
pub const VIEW_H: f32 = 360.0;
/// The two lines along the top of the screen.
const HUD_H: f32 = 24.0;

/// The numbers a person tunes while watching. `tuning.toml` is the only place they live.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tuning {
    /// Where a new game starts: "voyage", or a scenario of `scenarios.rs`.
    pub start: String,
    pub river: RiverTuning,
    pub boat: BoatTuning,
    pub camera: CameraTuning,
    pub flotsam: FlotsamTuning,
    pub day: DayTuning,
    pub build: BuildTuning,
    pub crew: CrewTuning,
    #[serde(default)]
    pub shore: ShoreTuning,
    #[serde(default)]
    pub trade: TradeTuning,
}

/// What the crew sell at the towns.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TradeTuning {
    /// The share of each good's room the crew keep aboard; what is over it,
    /// and not set aside for pieces marked out, they take into town to sell.
    pub keep: f32,
}

impl Default for TradeTuning {
    fn default() -> Self {
        TradeTuning { keep: 0.6 }
    }
}

/// Stops at the bank.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShoreTuning {
    /// Whether the helm ties up at the bank by itself while the boat is left alone.
    pub auto: bool,
}

impl Default for ShoreTuning {
    fn default() -> Self {
        ShoreTuning { auto: true }
    }
}

/// The clock and the fishing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DayTuning {
    /// Steps in a whole day.
    pub length: u32,
    /// The hour a new game starts at.
    pub start_hour: f32,
    /// Steps a planter takes to grow, on the deck; half on a floor above.
    pub grow_steps: u32,
    /// Steps between a barrel's catches of rain.
    pub rain_every: u32,
    /// Steps between a storm's knocks that can spring a leak.
    pub storm_every: u32,
    /// Days to each season: summer, autumn, winter, spring, then round again.
    #[serde(default = "season_days")]
    pub season_days: u32,
    /// Weather to hold all day, for testing and screenshots: clear, cloudy, rain,
    /// storm or fog. Empty lets each day pick its own.
    #[serde(default)]
    pub weather: String,
}

fn season_days() -> u32 {
    4
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RiverTuning {
    /// Half the width of a straight reach, pixels.
    pub base_half_width: f32,
    /// How far the middle line wanders, pixels.
    pub meander: f32,
    /// The base current, pixels a second.
    pub current: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CameraTuning {
    /// How far in from the left of the screen the boat's middle sits, pixels.
    pub boat_at: f32,
    /// How much of the gap to its aim the camera closes each step, across.
    pub follow: f32,
    /// Steps with no input before the autopilot takes the helm.
    pub idle_helm: u32,
    /// Steps with no input before the screen turns to watching: the crew's
    /// panel shows and the build button hides.
    #[serde(default = "watch_after")]
    pub watch_after: u32,
}

fn watch_after() -> u32 {
    1800
}

impl Default for Tuning {
    fn default() -> Self {
        match parse_tuning(include_str!("../tuning.toml")) {
            Ok(tuning) => tuning,
            Err(error) => panic!("tuning.toml: {error}"),
        }
    }
}

/// One line of the log.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LogLine {
    pub tick: u64,
    pub text: String,
}

/// A fact the game emits during a step.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    /// A gull settled on the boat, crying once.
    Gull {
        x: f32,
        y: f32,
    },
    /// A passenger came aboard at a town.
    Boarded {
        who: u32,
    },
    /// A passenger got off at their town and paid.
    SetDown {
        fare: u32,
        tip: u32,
    },
    /// One of the crew took up a parcel on a quay.
    Loaded {
        x: f32,
        y: f32,
    },
    /// Two rooms work together that did not before.
    Paired {
        x: f32,
        y: f32,
    },
    /// A potful is ready.
    Cooked {
        who: u32,
        dish: cooking::Dish,
    },
    /// The crew learned to make a dish.
    Recipe {
        dish: cooking::Dish,
    },
    /// One of the crew got better at something.
    Grew {
        who: u32,
        skill: growth::Skill,
        level: u8,
    },
    /// Two of the crew became friends, or close friends.
    Friends {
        a: u32,
        b: u32,
    },
    /// A hen aboard laid an egg.
    Egg {
        x: f32,
        y: f32,
    },
    /// A parcel was handed in at its town and paid for.
    HandedIn {
        coins: u32,
    },
    /// Two of the crew were wed on deck.
    Wedding,
    /// It is the birthday of one of the crew.
    Birthday,
    /// The voyage reached milestone `n` of `milestones::ALL`.
    Milestone {
        n: u32,
    },
    /// The boat reached landmark number `n`.
    Landmark {
        n: u32,
        kind: landmarks::Landmark,
    },
    /// The crew traded at the market.
    Traded {
        gave: Good,
        got: Good,
    },
    /// The lock filled and its gates opened.
    LockOpened {
        n: u32,
    },
    /// The lighthouse keeper's gift came aboard.
    Gift,
    /// Something found halfway down a way round an island came aboard.
    Found {
        way: forks::Way,
    },
    /// The market's angling match ended, won or not.
    MatchOver {
        won: bool,
    },
    /// The boat came alongside a town's quay; the bell rings if it has one.
    Town {
        n: u32,
        bell: bool,
    },
    /// The crew sold goods at a town's quay for coins, or bought what ran low.
    Sold {
        coins: u32,
    },
    /// A look for the boat was bought, or a paint put back on; or a fitting,
    /// a supper or fireworks.
    Bought,
    /// A box of fireworks went up from the deck.
    Fireworks,
    /// A keeper took a toll, or waved the boat through without one.
    Toll {
        paid: bool,
    },
    /// The crew bought `n` of a good at a quay because it ran low.
    Restocked {
        good: Good,
        n: u32,
    },
    /// Thunder after a flash of lightning.
    Thunder {
        near: bool,
    },
    /// Someone struck up a tune of an evening.
    Tune {
        who: u32,
    },
    /// One of the crew came back from a town with a letter, or read one out.
    Post {
        who: u32,
    },
    /// A wish of one of the crew has come true.
    Wished {
        who: u32,
    },
    /// The cat has come aboard.
    Cat {
        x: f32,
        y: f32,
    },
    Read {
        who: u32,
    },
    /// Someone by the lantern began a tale.
    Tale {
        who: u32,
    },
    /// A dog came aboard.
    Dog,
    /// The anchor went down, or came up.
    Anchor {
        down: bool,
    },
    /// Everyone turned in at anchor and slept till dawn.
    Slept,
    /// The rope ferry crossed and the boat went on.
    FerryCrossed {
        n: u32,
    },
    /// The lantern festival cheered the crew.
    Festival,
    /// A paddle steamer overtook the boat and sounded its whistle.
    Steamer {
        x: f32,
        y: f32,
    },
    /// The boat tied up at the bank (`tied`), or cast off again.
    Moored {
        tied: bool,
        x: f32,
        y: f32,
    },
    /// Ashore, the crew picked a handful of berries, chopped a log or cut an
    /// armful of reeds.
    Picked {
        growth: shore::Growth,
        x: f32,
        y: f32,
    },
    /// An ice floe ground along the hull and a cell sprang a leak.
    Iced {
        x: f32,
        y: f32,
    },
    /// The hull hit a bank or a rock and a cell sprang a leak.
    Knocked {
        col: i32,
        row: i32,
        rock: bool,
        x: f32,
        y: f32,
    },
    /// The boat passed a mile.
    Mile {
        mile: u32,
    },
    /// A hook was thrown at a floating thing.
    Hooked {
        item: u32,
    },
    /// A floating thing came aboard.
    Landed {
        kind: Kind,
        wood: u32,
        scrap: u32,
        cloth: u32,
        food: u32,
        water: u32,
        x: f32,
        y: f32,
        /// Landed so soon after another that it makes no sound of its own,
        /// so a run of hauls does not pile up into one loud thump.
        quiet: bool,
    },
    /// A crew member caught a fish.
    Fish {
        who: u32,
    },
    /// The rod was cast.
    Cast,
    /// The float landed on the water.
    Plop {
        x: f32,
        y: f32,
    },
    /// A fish took the float under: strike now.
    Bite {
        x: f32,
        y: f32,
    },
    /// The hooked fish made a run.
    Run {
        x: f32,
        y: f32,
    },
    /// The line snapped.
    Snapped,
    /// Something was reeled in, or a crew member's catch made the book.
    Caught {
        kind: fish::Kind,
        lb: f32,
        new: bool,
        by_rod: bool,
    },
    /// A crew member fixed a point of leak.
    Repaired {
        who: u32,
    },
    /// A crew member picked a planter.
    Harvested {
        who: u32,
    },
    /// A crew member finished a chore; for boards, each one.
    Chore {
        who: u32,
        chore: chores::Chore,
    },
    /// A stroke of the mop, or of the broom.
    Rubbed {
        mop: bool,
        x: f32,
        y: f32,
    },
    /// A crew member began a pastime.
    Pastime {
        who: u32,
        pastime: chores::Pastime,
    },
    /// A new crew member came aboard.
    Joined {
        who: u32,
    },
    /// A new day began, with its weather.
    Dawn {
        day: u32,
        weather: Weather,
    },
    /// A piece was built, by the player or by the crew's own plan.
    Built {
        tool: Tool,
        floor: u8,
        col: i32,
        row: i32,
        by_crew: bool,
    },
    /// A piece was marked out to build, by the player or by the crew's own plan.
    Planned {
        tool: Tool,
        floor: u8,
        col: i32,
        row: i32,
        by_crew: bool,
    },
    /// A crew member set down goods at a piece marked out.
    Delivered {
        x: f32,
        y: f32,
    },
    /// A hammer blow on a piece going up.
    Hammered {
        x: f32,
        y: f32,
    },
    /// A build was refused.
    Refused {
        reason: Refusal,
    },
    /// A room was cleared back to deck.
    Cleared {
        floor: u8,
        col: i32,
        row: i32,
    },
}

/// The whole state of the game.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct World {
    pub rng: Rng,
    pub tuning: Tuning,
    pub ids: Ids,
    /// Steps since frame 0.
    pub tick: u64,
    pub river: River,
    pub boat: Boat,
    /// The camera's top-left in the world, in whole pixels.
    pub camera: Vec2,
    /// The camera's aim across, with its fraction kept.
    pub camera_y: f32,
    /// Steps since the player last steered or pressed anything.
    pub idle: u32,
    /// Miles passed, whole.
    pub miles: u32,
    /// Floating things hauled aboard, all trip.
    #[serde(default)]
    pub hauled: u32,
    /// The mile the boat was at when the day began, for the dawn line.
    #[serde(default)]
    pub mile_at_dawn: Option<f32>,
    /// Hooks the player threw, all trip.
    #[serde(default)]
    pub thrown: u32,
    /// The lessons' progress.
    #[serde(default)]
    pub lessons: Lessons,
    pub prev_input: Input,
    pub flotsam: Flotsam,
    pub stores: Stores,
    /// Steps until the next fish, per fishing spot, in the order of the boat's cells.
    pub crew: Vec<Member>,
    pub next_crew: u32,
    /// The last few happenings, newest last, for the log along the bottom.
    pub log: Vec<LogLine>,
    pub day: u32,
    pub build: BuildMode,
    /// Kept so older saves load; the crew no longer mark out pieces of their own.
    #[serde(default)]
    pub plan_wait: u32,
    pub landmarks: landmarks::Landmarks,
    pub anchor: Anchor,
    /// The ship's dog, once it has come aboard.
    pub pet: Option<pet::Pet>,
    /// The boat's cat, once it has walked aboard.
    #[serde(default)]
    pub cat: Option<cat::Cat>,
    /// The mile at which a dog next shows up in the river, while there is none.
    pub dog_mile: u32,
    /// Which bushes and reeds along the banks were picked lately.
    #[serde(default)]
    pub shore: shore::Shore,
    /// A paddle steamer overtaking, while there is one.
    #[serde(default)]
    pub steamer: Option<traffic::Steamer>,
    /// The mile at which the next steamer comes up behind.
    #[serde(default = "first_steamer_mile")]
    pub steamer_mile: u32,
    /// Ice floes on the river in winter.
    #[serde(default)]
    pub ice: ice::Ice,
    /// How far the crew have dressed the boat with what is spare: 1 bunting,
    /// 2 flower boxes, 3 a painted hull.
    #[serde(default)]
    pub dressed: u8,
    /// Notes found in bottles so far, read in turn.
    #[serde(default)]
    pub notes: u32,
    /// Whether the voyage log is open.
    #[serde(default)]
    pub journal: bool,
    /// Steps left of the dark the screen wakes from after a night slept
    /// through; 0 when awake.
    #[serde(default)]
    pub woke: u32,
    /// The step the log last told of a chore or a pastime.
    #[serde(default)]
    pub idle_told: u64,
    /// How many of the newest bottle notes the open log has paged past.
    #[serde(default)]
    pub journal_skip: u32,
    /// A gull sitting on the boat, or coming or going.
    #[serde(default)]
    pub gull: Option<gull::Gull>,
    /// The milestones reached, as bits of `milestones::ALL`; none before the
    /// first look, which marks what is already so without a word.
    #[serde(default)]
    pub milestones: Option<u32>,
    /// The step the last haul that made a sound came aboard.
    #[serde(default)]
    pub landed_sound: u64,
    /// How the crew get on with each other, and what they have just learned.
    #[serde(default)]
    pub growth: growth::Growth,
    /// Old passengers, and their letters.
    #[serde(default)]
    pub friends: friends::Friends,
    /// The tales told of an evening.
    #[serde(default)]
    pub tales: tales::Tales,
    /// What each of the crew would love.
    #[serde(default)]
    pub wishes: wishes::Wishes,
    /// The larder, the recipes and the pot on the stove.
    #[serde(default)]
    pub kitchen: cooking::Kitchen,
    /// The kinds of rooms that work together the log has told of, as bits of
    /// `pairs::Pair::ALL`; `None` until the first look.
    #[serde(default)]
    pub pairs: Option<u32>,
    /// The wedding on deck, once it has been.
    #[serde(default)]
    pub wedding: Option<wedding::Wedding>,
    /// The player's fishing rod.
    #[serde(default)]
    pub rod: fish::Rod,
    /// The fish book: every kind caught, by rod or crew.
    #[serde(default)]
    pub book: fish::Book,
    /// The open page of the voyage book.
    #[serde(default)]
    pub page: BookPage,
    /// The ways picked on the map for the forks ahead: the fork's landmark and
    /// the side, -1 above the island or 1 below.
    #[serde(default)]
    pub picks: Vec<(u32, i8)>,
    /// The last fork told of in the log as it came near, and the last gone into,
    /// each by its landmark plus one; 0 for none.
    #[serde(default)]
    pub fork_told: u32,
    #[serde(default)]
    pub fork_in: u32,
    /// The way the helm settled on for the fork it last told of, so it keeps
    /// to it as the stores fill on the way in. 0 for none.
    #[serde(default)]
    pub fork_way: i8,
    /// The last fork whose way's find came aboard, by its landmark plus one.
    #[serde(default)]
    pub fork_found: u32,
    /// The angling match at the market, while it is on.
    #[serde(default)]
    pub angling: Option<angling::Match>,
    /// Angling matches won.
    #[serde(default)]
    pub matches_won: u32,
    /// The boat's coins, the looks bought with them and how far along the
    /// towns it has got.
    #[serde(default)]
    pub purse: towns::Purse,
    /// The passengers and parcels aboard, and those set down so far.
    #[serde(default)]
    pub fares: fares::Fares,
    /// The pieces marked out to build, in the order they were marked, and the
    /// last plan's number.
    #[serde(default)]
    pub plans: Vec<plans::Plan>,
    #[serde(default)]
    pub plan_ids: u32,
    /// What the crew have asked for and not yet had marked out.
    #[serde(default)]
    pub asks: Vec<asks::Ask>,
    /// Asks that went, and the step they went, so they are not asked again too soon.
    #[serde(default)]
    pub asks_past: Vec<(Tool, u64)>,
    /// A stop at the bank, while the boat is tied up.
    #[serde(default)]
    pub moor: Option<moor::Mooring>,
    /// Steps before the helm ties up again by itself.
    #[serde(default)]
    pub moor_wait: u32,
    /// Stops at the bank so far.
    #[serde(default)]
    pub stops: u32,
}

/// What the log says of a planter picked, after the name.
const HARVESTS: [&str; 8] = [
    "picked the planter.",
    "pulls a row of carrots.",
    "cuts a basket of beans.",
    "lifts the potatoes.",
    "picks peas, and eats one in three.",
    "comes back with an armful of kale.",
    "ties up a bunch of onions to dry.",
    "finds a marrow as long as an arm.",
];
/// Of the first to go to bed, and of the last.
const FIRST_TO_BED: [&str; 4] = [
    "is the first to turn in.",
    "yawns, and is the first to go to bed.",
    "is asleep before anybody else.",
    "says goodnight first.",
];
const LAST_TO_BED: [&str; 4] = [
    "blows out the lantern and turns in.",
    "has one last look at the river and turns in.",
    "banks the stove for the night, last of all.",
    "is the last one up, and then nobody is.",
];
/// Of whoever starts the tune, before where they sit.
const TUNES: [&str; 4] = [
    "gets out the fiddle by",
    "tunes the fiddle, more or less, by",
    "starts a slow one on the fiddle by",
    "plays the one everybody knows by",
];

/// The pages of the book opened with {shift}.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BookPage {
    #[default]
    Map,
    Log,
    Fish,
    Town,
    /// Who and what is aboard for a town further down, and who waits there.
    Fares,
    /// How good each of the crew is at what, and their friends.
    Crew,
    /// The larder, the recipes and what to cook next.
    Cook,
    /// The rooms that work together.
    Boat,
}

impl BookPage {
    pub const ALL: [BookPage; 8] = [
        BookPage::Map,
        BookPage::Log,
        BookPage::Fish,
        BookPage::Town,
        BookPage::Fares,
        BookPage::Crew,
        BookPage::Cook,
        BookPage::Boat,
    ];

    pub fn turn(self, by: i32) -> BookPage {
        let n = BookPage::ALL.len() as i32;
        let i = BookPage::ALL.iter().position(|&p| p == self).unwrap_or(0) as i32;
        BookPage::ALL[(i + by).rem_euclid(n) as usize]
    }
}

/// How often a regatta may race past, in steps, the chance it does, and the
/// steps it takes to cross the view.
pub const REGATTA_EVERY: u64 = 7200;
pub const REGATTA_CHANCE: f32 = 0.35;
pub const REGATTA_TRAVEL: u64 = 1500;

/// How much faster the river runs in a spring flood.
pub const FLOOD_CURRENT: f32 = 1.35;

/// How many steps the crew take dressing the boat.
pub const DRESSINGS: u8 = 6;

fn first_steamer_mile() -> u32 {
    traffic::FIRST_MILE
}

/// The anchor: down, it holds the boat still for a while; then it drags free and
/// needs a rest before it can go down again. The river always wins.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Anchor {
    /// Steps it has held the boat, while down.
    pub held: u32,
    pub down: bool,
    /// Steps until it can drop again.
    pub rest: u32,
}

impl World {
    /// The steering of this step: the player's, or the autopilot's.
    fn steer(&self, input: &Input) -> f32 {
        let player = if self.build.open { 0.0 } else { input.axis_y() };
        if player != 0.0 {
            return player;
        }
        if self.helm_is_auto() {
            let caps = stores::caps(&self.boat);
            // A steamer going by comes first: keep to the other side.
            let clear = self
                .steamer
                .as_ref()
                .and_then(|s| s.keep_clear(&self.boat, &self.river));
            let want = clear
                .or_else(|| {
                    // Clear of the ice already, a town's quay comes first.
                    let quay = towns::alongside(self);
                    let y = self.boat.hull_rect().center().y;
                    (self.ice.dodge(&self.boat, &self.river))
                        .filter(|&to| to != y || quay.is_none())
                        .or(quay)
                })
                // The bank first: a stop there is where most goods come from.
                .or_else(|| {
                    // Round an island, only the bank of the way taken.
                    let side = self.fork_ahead().map(|_| self.helm_side());
                    self.shore
                        .wanted_ahead(&self.boat, &self.river, self.season(), side, |g| {
                            moor::wants_patch(self, &caps, g)
                        })
                })
                .or_else(|| self.flotsam.wanted_ahead(&self.boat, &self.stores, &caps));
            boat::autopilot(&self.boat, &self.river, 220.0, want, self.helm_side())
        } else {
            0.0
        }
    }

    /// The way the helm takes round an island: the side the boat is on once
    /// it is beside the island, and before that the way picked for the fork
    /// ahead.
    pub fn helm_side(&self) -> i8 {
        let hull = self.boat.hull_rect();
        let beside = [hull.x, hull.center().x, hull.right()]
            .into_iter()
            .find(|&x| self.river.island_half(x) > 0.0);
        if let Some(x) = beside {
            return if hull.center().y < self.river.center(x) {
                -1
            } else {
                1
            };
        }
        match self.fork_ahead() {
            Some(f) => self.way_side(&f),
            None => 1,
        }
    }

    /// The next fork whose island the boat has not passed, if one is near.
    pub fn fork_ahead(&self) -> Option<forks::Fork> {
        let x = self.boat.hull_rect().x;
        forks::between(self.river.seed, x, x + forks::RAMP + VIEW_W * 2.0)
            .into_iter()
            .find(|f| f.x1 > x)
    }

    /// The way round fork `f`: the one picked on the map, or else the one that
    /// brings the good the boat has least of, for its room.
    pub fn way_side(&self, f: &forks::Fork) -> i8 {
        if let Some(&(_, side)) = self.picks.iter().find(|(n, _)| *n == f.n) {
            return side;
        }
        if self.fork_told == f.n + 1 && self.fork_way != 0 {
            return self.fork_way;
        }
        self.auto_side(f)
    }

    /// The way the helm would take by itself: toward the good there is least
    /// of for the room. A fishing hole counts as food.
    pub fn auto_side(&self, f: &forks::Fork) -> i8 {
        let caps = stores::caps(&self.boat);
        let fill = |way: forks::Way| {
            let g = way.good();
            self.stores.get(g) as f32 / caps.get(g).max(1) as f32
        };
        if fill(f.up) < fill(f.down) { -1 } else { 1 }
    }

    /// Whether the autopilot has the helm.
    pub fn helm_is_auto(&self) -> bool {
        self.build.open || self.idle >= self.tuning.camera.idle_helm
    }

    /// The boat as it will be once every piece marked out is up.
    pub fn planned_boat(&self) -> Boat {
        plans::planned(&self.boat, &self.river, &self.plans).0
    }

    /// What the stores hold that no piece marked out is waiting for.
    pub fn free_stores(&self) -> Stores {
        plans::minus(&self.stores, &plans::committed(&self.plans, &self.crew))
    }

    /// Marks a piece out to build, if it fits the boat as planned. Nothing is
    /// taken yet: the crew carry its cost from the crates and put it up. A
    /// piece the stores cannot pay for yet waits in line for its goods, and the
    /// crew keep those goods back from the towns and go after them at the bank.
    fn try_build(
        &mut self,
        tool: Tool,
        floor: u8,
        col: i32,
        row: i32,
        events: &mut Vec<Event>,
    ) -> bool {
        let spot = (floor, col, row);
        let room = if self.plans.len() < plans::MOST {
            Ok(())
        } else {
            Err(Refusal::Queue)
        };
        let ok = match tool {
            Tool::Room(r) if !comforts::known(self, r) => Err(Refusal::Plans),
            _ => plans::place_ok(&self.boat, &self.river, &self.plans, tool, spot).and(room),
        };
        match ok {
            Ok(()) => {
                self.plan_ids += 1;
                let plan = plans::Plan::new(self.plan_ids, tool, spot, false, &self.tuning.build);
                self.plans.push(plan);
                self.asks.retain(|a| a.tool != tool);
                events.push(Event::Planned {
                    tool,
                    floor,
                    col,
                    row,
                    by_crew: false,
                });
                true
            }
            Err(reason) => {
                self.build.refused = Some((reason, 120));
                events.push(Event::Refused { reason });
                false
            }
        }
    }

    /// Each step with pieces marked out: those that no longer fit the boat are
    /// dropped with what was carried to them given back, a piece of the crew's
    /// own that nobody could start in a day is let go, and those whose work is
    /// done go up.
    fn step_plans(&mut self, events: &mut Vec<Event>) {
        if self.plans.is_empty() {
            return;
        }
        let caps = stores::caps(&self.boat);
        let day = self.tuning.day.length;
        let (_, bad) = plans::planned(&self.boat, &self.river, &self.plans);
        let mut keep = Vec::with_capacity(self.plans.len());
        for (i, mut p) in std::mem::take(&mut self.plans).into_iter().enumerate() {
            p.age += 1;
            let stale = p.by_crew && p.age > day && p.brought == Stores::default();
            if bad.contains(&i) || stale {
                for g in Good::ALL {
                    self.stores.add(g, p.brought.get(g), &caps);
                }
                continue;
            }
            keep.push(p);
        }
        self.plans = keep;
        let mut i = 0;
        while i < self.plans.len() {
            if !self.plans[i].done() {
                i += 1;
                continue;
            }
            let p = self.plans.remove(i);
            build::put(&mut self.boat, p.tool, p.floor, p.col, p.row);
            let riders = self.fares.riders.iter_mut().map(|r| &mut r.m);
            for m in self.crew.iter_mut().chain(riders) {
                if m.cell() == p.spot() {
                    crew::step_aside(m, &self.boat);
                }
            }
            events.push(Event::Built {
                tool: p.tool,
                floor: p.floor,
                col: p.col,
                row: p.row,
                by_crew: p.by_crew,
            });
            if !p.by_crew {
                let what = match p.tool {
                    Tool::Hull if p.floor == 0 => "more hull".to_string(),
                    Tool::Hull => "more floor".to_string(),
                    t => format!("the {}", t.name(p.floor).to_lowercase()),
                };
                self.say(format!("The crew finished {what}."));
            }
        }
    }

    fn step_build(&mut self, input: &Input, pressed: &Input, events: &mut Vec<Event>) {
        if let Some((_, left)) = &mut self.build.refused {
            *left = left.saturating_sub(1);
            if *left == 0 {
                self.build.refused = None;
            }
        }
        let at = input.pointer.map(|(x, y)| vec2(x as f32, y as f32));
        // The button that opens it, or the one that shuts it.
        let button = if self.build.open {
            build::done_rect()
        } else {
            build::button_rect()
        };
        let on_button = at.is_some_and(|p| button.contains(p));
        if pressed.start || (pressed.mouse_left && on_button) {
            self.build.open = !self.build.open;
            self.build.refused = None;
            self.build.b_tap = false;
            self.build.held = 0;
            if self.build.open {
                let (c0, r0, c1, r1) = self.boat.hull_cells_box();
                self.build.cursor = ((c0 + c1) / 2, (r0 + r1) / 2);
                // A floor that went since it was last shown is not one to build on.
                let floors = build::floors_shown(&self.planned_boat());
                self.build.floor = self.build.floor.min(floors - 1);
                asks::open_on(self);
            }
            return;
        }
        if !self.build.open {
            return;
        }
        let was = self.build.floor;
        let digits = pressed.digits();
        for (n, &down) in digits.iter().enumerate() {
            if down {
                self.build.tool = if n == 0 { 9 } else { n - 1 };
            }
        }
        if input.wheel != 0 {
            self.build.turn_tool(input.wheel.signum());
        }
        let floors = build::floors_shown(&self.planned_boat());
        let (mut col, mut row) = self.build.cursor;
        let arrow = pressed.left || pressed.right || pressed.up || pressed.down;
        if pressed.b {
            self.build.b_tap = true;
        }
        if input.b {
            // With {b} held the arrows work the bar and the floors, so a
            // controller picks a piece with no digits and no wheel.
            if arrow {
                self.build.b_tap = false;
            }
            if pressed.left {
                self.build.turn_tool(-1);
            }
            if pressed.right {
                self.build.turn_tool(1);
            }
            if pressed.up {
                self.build.floor = (self.build.floor + 1).min(floors - 1);
            }
            if pressed.down {
                self.build.floor = self.build.floor.saturating_sub(1);
            }
            self.build.held = 0;
        } else {
            // {b} let go with no arrow pressed: the next floor, round to the deck.
            if self.build.b_tap {
                self.build.b_tap = false;
                self.build.floor = (self.build.floor + 1) % floors;
            }
            let (dx, dy) = (input.axis_x() as i32, input.axis_y() as i32);
            if arrow {
                self.build.held = 0;
                col += i32::from(pressed.right) - i32::from(pressed.left);
                row += i32::from(pressed.down) - i32::from(pressed.up);
            } else if (dx, dy) == (0, 0) {
                self.build.held = 0;
            } else {
                // An arrow held walks the cursor on after a moment.
                self.build.held += 1;
                let h = self.build.held;
                if h >= build::REPEAT_AFTER
                    && (h - build::REPEAT_AFTER).is_multiple_of(build::REPEAT_EVERY)
                {
                    col += dx;
                    row += dy;
                }
            }
        }
        self.build.floor = self.build.floor.min(floors - 1);
        self.floor_shown(was);
        // The pointer over the bar or a floor's tab is not over the boat.
        let tab = at.and_then(|p| (0..floors).find(|&f| build::floor_rect(f).contains(p)));
        let on_bar = tab.is_some() || at.is_some_and(build::on_bar);
        if let Some(p) = at
            && !on_bar
            && input.pointer != self.prev_input.pointer
        {
            let world = p + self.camera + vec2(0.0, boat_draw::lift(self.build.floor));
            (col, row) = self.boat.grid_at(world);
        }
        self.build.cursor = (
            col.clamp(0, boat::GRID_W - 1),
            row.clamp(0, boat::GRID_H - 1),
        );
        if pressed.mouse_left && on_bar {
            if let Some(f) = tab {
                self.build.floor = f;
                self.floor_shown(was);
            } else if let Some(p) = at
                && let Some(i) = (0..build::BAR.len()).find(|&i| build::slot_rect(i).contains(p))
            {
                self.build.tool = i;
            }
            return;
        }
        let (col, row) = self.build.cursor;
        let tool = self.build.tool();
        let act = pressed.a || pressed.mouse_left;
        if pressed.mouse_right || (act && tool == Tool::Remove) {
            self.try_clear(col, row, events);
        } else if act {
            self.try_build(tool, self.build.floor, col, row, events);
        }
    }

    /// Going up to a floor with nothing on it yet picks the floor to lay there,
    /// so its places over the stairs show at once.
    fn floor_shown(&mut self, was: u8) {
        let f = self.build.floor;
        if f != was && f > 0 && build::bare_floor(&self.planned_boat(), f) {
            self.build.tool = 0;
        }
    }

    /// Clears the cell at the cursor on the floor shown, or says why not.
    pub fn try_clear(&mut self, col: i32, row: i32, events: &mut Vec<Event>) {
        let floor = self.build.floor;
        let caps = stores::caps(&self.boat);
        // A piece marked out there is let go first, the last marked first, and
        // what was carried to it goes back in the stores.
        if let Some(i) = self
            .plans
            .iter()
            .rposition(|p| p.spot() == (floor, col, row))
        {
            let p = self.plans.remove(i);
            for g in Good::ALL {
                self.stores.add(g, p.brought.get(g), &caps);
            }
            events.push(Event::Cleared { floor, col, row });
            return;
        }
        let spot = (floor, col, row);
        let kept = self.fares.keeps(spot)
            || (self
                .boat
                .cell(floor, col, row)
                .is_some_and(|c| c.room == Room::Bunk)
                && fares::free_bunks(self) == 0
                && !self.fares.riders.is_empty());
        let done = if kept {
            Err(Refusal::Fare)
        } else {
            build::clear(&mut self.boat, &mut self.stores, &caps, floor, col, row)
        };
        match done {
            Ok(_) => {
                events.push(Event::Cleared { floor, col, row });
                // A crate or barrel taken away holds less: the rest goes overboard.
                let lost = self.stores.trim(&stores::caps(&self.boat));
                if let Some(g) = Good::ALL.into_iter().find(|&g| lost.get(g) > 0) {
                    self.say(format!(
                        "No room left for {} {}: it goes over the side.",
                        lost.get(g),
                        g.name()
                    ));
                }
            }
            Err(reason) => {
                self.build.refused = Some((reason, 120));
                events.push(Event::Refused { reason });
            }
        }
    }

    /// Opens and shuts the voyage log on {a} or its button; a click anywhere
    /// else shuts it too. It shuts by itself in build mode and once the
    /// player has left the game be long enough to be watching. Returns
    /// whether it took the press.
    /// Opens and closes the book on {shift} or its button. While open, {a},
    /// {b}, {shift} or a click close it, and up and down page through the notes.
    /// Returns whether it used the press.
    fn step_journal(&mut self, input: &Input, pressed: &Input, events: &mut Vec<Event>) -> bool {
        if self.build.open || self.watching() {
            self.journal = false;
            return false;
        }
        let on_button = World::screen_pointer(input).is_some_and(|p| journal_rect().contains(p));
        if !self.journal {
            if pressed.shift || (pressed.mouse_left && on_button) {
                self.journal = true;
                self.journal_skip = 0;
                return true;
            }
            return false;
        }
        if self.page == BookPage::Map {
            // Up and down, or a tap on a way, pick the way round the next island.
            if pressed.up {
                map::pick(self, -1);
            } else if pressed.down {
                map::pick(self, 1);
            }
            if pressed.mouse_left
                && let (Some(p), Some(f)) = (World::screen_pointer(input), map::pickable(self))
            {
                for side in [-1, 1] {
                    if map::way_rect(self, &f, side).contains(p) {
                        map::pick(self, side);
                        return true;
                    }
                }
            }
        }
        if pressed.mouse_left
            && let Some(p) = World::screen_pointer(input)
            && let Some(page) = self.book_tab_at(p)
        {
            self.page = page;
            return true;
        }
        if self.page == BookPage::Town && towns_draw::shop_input(self, input, pressed, events) {
            return true;
        }
        if self.page == BookPage::Fares && fares_draw::page_input(self, input, pressed) {
            return true;
        }
        if self.page == BookPage::Cook && cooking_draw::page_input(self, input, pressed) {
            return true;
        }
        if pressed.a || pressed.b || pressed.shift || pressed.mouse_left {
            self.journal = false;
            return true;
        }
        if self.page == BookPage::Crew {
            let most = growth_draw::most_skip(self) as u32;
            if pressed.down {
                self.journal_skip = (self.journal_skip + 1).min(most);
            } else if pressed.up {
                self.journal_skip = self.journal_skip.saturating_sub(1);
            }
        }
        if self.page == BookPage::Log {
            // Up and down page through the letters and the notes found in
            // bottles.
            let found = draw::to_read(self) as u32;
            if pressed.down {
                self.journal_skip = (self.journal_skip + 1).min(found.saturating_sub(1));
            }
            if pressed.up {
                self.journal_skip = self.journal_skip.saturating_sub(1);
            }
        }
        false
    }

    /// The tab of the book's page under screen point `p`, if one is.
    pub fn book_tab_at(&self, p: Vec2) -> Option<BookPage> {
        let mut d = DrawList::default();
        draw::journal(self, &mut d);
        d.tagged("book_tab_hit").find_map(|c| match c.op {
            Op::Rect { rect, .. } if rect.contains(p) => c
                .tag
                .and_then(|t| BookPage::ALL.get(t.id as usize).copied()),
            _ => None,
        })
    }

    /// Whether everyone may turn in and sleep till dawn: at night, at anchor,
    /// with nothing else in hand.
    pub fn can_sleep(&self) -> bool {
        self.night()
            && self.lies_still()
            && !self.build.open
            && !self.journal
            && !self.fishing()
            && !self.watching()
    }

    /// Whether the boat is held for the night: by the anchor, or tied up at a
    /// town with everyone aboard.
    fn lies_still(&self) -> bool {
        match self.moor {
            None => self.anchor.down,
            Some(m) => {
                m.town.is_some()
                    && !m.leaving
                    && !fares::on_the_move(self)
                    && self.crew.iter().all(|c| c.job != crew::Job::Ashore)
            }
        }
    }

    /// Sleeps the night through on {sleep} or its button. Returns whether it
    /// used a click.
    fn step_sleep(&mut self, input: &Input, pressed: &Input, events: &mut Vec<Event>) -> bool {
        self.woke = self.woke.saturating_sub(1);
        if !self.can_sleep() {
            return false;
        }
        let click = pressed.mouse_left
            && World::screen_pointer(input).is_some_and(|p| sleep_rect().contains(p));
        if !(click || pressed.held(SLEEP)) {
            return false;
        }
        self.sleep_till_dawn(events);
        click
    }

    /// Everyone turns in and the clock goes on to six in the morning. The
    /// boat holds at anchor all night, and the crew wake rested.
    pub fn sleep_till_dawn(&mut self, events: &mut Vec<Event>) {
        let (_, hour) = self.clock();
        let dawn = weather::DAWN;
        let hours = if hour < dawn {
            dawn - hour
        } else {
            24.0 - hour + dawn
        };
        let len = self.tuning.day.length.max(1) as f32;
        let slept = (hours / 24.0 * len).ceil() as u32;
        self.tick += u64::from(slept);
        // The anchor held all night and holds a while yet, for the morning.
        self.anchor.held = 0;
        for m in &mut self.crew {
            m.rest = 1.0;
            m.glad = m.glad.saturating_sub(slept);
        }
        fares::slept(self, hours / 24.0);
        self.woke = WAKE_STEPS;
        events.push(Event::Slept);
        self.say(if self.moor.is_some() {
            "Everyone turns in. The boat lies at the quay till dawn."
        } else {
            "Everyone turns in. The boat rocks at anchor till dawn."
        });
    }

    /// The rod on {a} or its button: hold to wind, let go to cast, and so on.
    /// Returns whether it used a click.
    fn step_rod(&mut self, input: &Input, pressed: &Input, events: &mut Vec<Event>) -> bool {
        let shown = !self.build.open && !self.watching();
        let on_button =
            shown && World::screen_pointer(input).is_some_and(|p| rod_rect().contains(p));
        let by_mouse = on_button && input.mouse_left;
        let held = input.a || by_mouse;
        let press = pressed.a || (pressed.mouse_left && on_button);
        if self.journal {
            return false;
        }
        fish::step(self, held, press, events);
        by_mouse
    }

    /// Whether the rod is in use, so the pace stays plain and watching waits.
    pub fn fishing(&self) -> bool {
        !matches!(self.rod.phase, fish::Phase::Idle)
    }

    /// Whether the float lies in a fishing hole, where bites come quicker and
    /// bigger: by the heron colony, for now.
    pub fn fishing_hole(&self) -> bool {
        let x = self.boat.center().x;
        if landmarks::in_span(Landmark::Herons, x).is_some() {
            return true;
        }
        self.way_here() == Some(forks::Way::Hole)
    }

    /// The way round an island the boat is going down now, if it is beside one.
    pub fn way_here(&self) -> Option<forks::Way> {
        let x = self.boat.center().x;
        if self.river.island_half(x) <= 0.0 {
            return None;
        }
        let f = self.river.fork_at(x)?;
        let side = if self.boat.center().y < self.river.center(x) {
            -1
        } else {
            1
        };
        Some(f.way(side))
    }

    /// Tells of a fork as it comes near, and of the way as the boat goes in;
    /// halfway down it, the way's find comes aboard.
    fn step_forks(&mut self, events: &mut Vec<Event>) {
        let Some(f) = self.fork_ahead() else {
            return;
        };
        let hull = self.boat.hull_rect();
        if self.fork_told < f.n + 1 && f.x0 - hull.right() < 1200.0 && hull.right() < f.x0 {
            self.fork_told = f.n + 1;
            // The way is settled once told, so the helm does not change its
            // mind as the stores fill on the way in.
            let side = self.way_side(&f);
            self.fork_way = side;
            let toll = if tolls::toll_side(self.river.seed, &f) == Some(side) {
                format!(
                    " A keeper takes {} coins that way.",
                    tolls::price(self, Toll::Way)
                )
            } else {
                String::new()
            };
            self.say(format!(
                "The river forks round an island ahead: {} above, {} below. The helm takes {}.{toll} {{shift}} for the map.",
                f.up.name(),
                f.down.name(),
                f.way(side).name()
            ));
        }
        if self.fork_in < f.n + 1
            && self.fork_told == f.n + 1
            && let Some(way) = self.way_here()
        {
            self.fork_in = f.n + 1;
            let mut name = way.name().to_string();
            if let Some(first) = name.get_mut(0..1) {
                first.make_ascii_uppercase();
            }
            self.say(format!("{name}. {}", way.line()));
            if self.purse.way_toll < f.n + 1 {
                self.purse.way_toll = f.n + 1;
                let side = if self.boat.center().y < self.river.center(self.boat.center().x) {
                    -1
                } else {
                    1
                };
                if tolls::toll_side(self.river.seed, &f) == Some(side) {
                    tolls::pay(self, Toll::Way, events);
                }
            }
        }
        if self.fork_found < f.n + 1
            && self.boat.center().x >= forks::find_x(&f)
            && let Some(way) = self.way_here()
        {
            self.fork_found = f.n + 1;
            let (line, good, n) = way.find(landmarks::lap(f.n));
            let caps = stores::caps(&self.boat);
            let got = self.stores.add(good, n, &caps);
            if got > 0 {
                self.flotsam.popups.push(flotsam::Popup {
                    pos: self.boat.center() + vec2(0.0, -10.0),
                    good,
                    amount: got,
                    age: 0,
                });
            }
            self.say(line);
            events.push(Event::Found { way });
        }
    }

    /// Drops or weighs the anchor on {b} or its button, and holds the boat while
    /// it is down.
    fn step_anchor(&mut self, input: &Input, pressed: &Input, events: &mut Vec<Event>) {
        let a = &mut self.anchor;
        a.rest = a.rest.saturating_sub(1);
        let on_button = World::screen_pointer(input).is_some_and(|p| anchor_rect().contains(p));
        let asked = !self.build.open && (pressed.b || (pressed.mouse_left && on_button));
        if asked {
            if a.down {
                a.down = false;
                a.held = 0;
                a.rest = self.tuning.boat.anchor_rest;
                events.push(Event::Anchor { down: false });
                self.say("Anchor up. On we go.");
            } else if a.rest == 0 {
                a.down = true;
                a.held = 0;
                events.push(Event::Anchor { down: true });
                if self.night() {
                    self.say("Anchor down for the night. {sleep} to sleep till dawn.");
                } else {
                    self.say("Anchor down. The boat holds, for a while.");
                }
            } else {
                self.say("The anchor rope is still being coiled.");
            }
            return;
        }
        if !self.anchor.down {
            return;
        }
        // Hold: undo this step's drift downstream.
        self.boat.pos.x -= self.boat.vx * DT;
        self.boat.vx = 0.0;
        self.anchor.held += 1;
        if self.anchor.held >= self.tuning.boat.anchor_hold {
            self.anchor = Anchor {
                held: 0,
                down: false,
                rest: self.tuning.boat.anchor_rest,
            };
            events.push(Event::Anchor { down: false });
            self.say("The anchor drags free. The river carries us on.");
        }
    }

    /// The pointer on the screen, if it is over the game.
    fn screen_pointer(input: &Input) -> Option<Vec2> {
        input.pointer.map(|(x, y)| vec2(x as f32, y as f32))
    }

    /// Whether nobody has touched anything for a while, so the screen is for watching.
    pub fn watching(&self) -> bool {
        !self.build.open && self.idle >= self.tuning.camera.watch_after
    }

    /// Which of four lines the log uses tonight for what happens every night:
    /// one of the first two or of the last two by turns, so never the same one
    /// two nights running.
    fn line_tonight(&self, of: u32) -> usize {
        let h = river::hash3(self.river.seed, self.day, of) as usize;
        (self.day as usize % 2) * 2 + h % 2
    }

    /// Puts the camera on the boat at once, for a scenario's start.
    pub fn step_camera_now(&mut self) {
        let follow = self.tuning.camera.follow;
        self.tuning.camera.follow = 1.0;
        self.step_camera();
        self.tuning.camera.follow = follow;
    }

    fn step_camera(&mut self) {
        let c = self.boat.center();
        let ahead = self.river.center(c.x + 260.0);
        // Build mode holds the boat in the middle of what its bar leaves free.
        let aim = if self.build.open {
            c.y - (HUD_H + build::HINTS.band.y) * 0.5
        } else {
            c.y * 0.65 + ahead * 0.35 - VIEW_H * 0.5
        };
        self.camera_y += (aim - self.camera_y) * self.tuning.camera.follow;
        // Rounded as the engine rounds the boat's own corners, so the boat
        // holds one place on the screen as it drifts and never flips a pixel
        // back and forth.
        self.camera = vec2(
            draw::snap(c.x - self.tuning.camera.boat_at),
            draw::snap(self.camera_y),
        );
    }

    /// How many hooks can be out at once: one, and one more per fishing spot.
    pub fn max_hooks(&self) -> usize {
        1 + self.boat.count(Room::Fishing)
    }

    /// The pointer in world pixels, if it is over the canvas.
    pub fn pointer(input: &Input, camera: Vec2) -> Option<Vec2> {
        input
            .pointer
            .map(|(x, y)| vec2(x as f32, y as f32) + camera)
    }

    /// How far a hook reaches: further with a lookout to spot from.
    pub fn reach(&self) -> f32 {
        let lookouts = self.boat.count(Room::Lookout).min(2) as f32;
        let ropes = towns::Fitting::reach_share(self.purse.grade(towns::Fitting::Ropes));
        let sailor = if self.fares.aboard(fares::Trade::Sailor) {
            1.15
        } else {
            1.0
        };
        self.tuning.flotsam.reach * (1.0 + 0.4 * lookouts) * ropes * sailor
    }

    /// Whether the copper on the hull takes a knock without a leak. Rolls
    /// the dice only when there is copper, so a boat without keeps its luck.
    fn copper_holds(&mut self) -> bool {
        let g = self.purse.grade(towns::Fitting::Copper);
        g > 0 && self.rng.chance(towns::Fitting::shrug(g))
    }

    /// Winter floes: they come down with the current, the hull shoves them
    /// aside, and the first touch of each springs a leak.
    fn step_ice(&mut self, events: &mut Vec<Event>) {
        let winter = self.season() == weather::Season::Winter;
        let current = self.current();
        self.ice.step(
            &self.river,
            winter,
            self.camera.x,
            VIEW_W,
            current,
            self.tuning.flotsam.speed,
        );
        for s in self.ice.shove(&self.boat, &self.river) {
            let at = self.boat.cell_rect(s.col, s.row).center();
            events.push(Event::Iced { x: at.x, y: at.y });
            if self.copper_holds() {
                self.say("Ice grinds along the copper, and it holds.");
                continue;
            }
            if let Some(cell) = self.boat.cell_mut(0, s.col, s.row) {
                cell.leak = (cell.leak + 1).min(3);
            }
            self.say("Ice grinds along the hull. A leak!");
        }
    }

    fn step_flotsam(&mut self, input: &Input, pressed: &Input, events: &mut Vec<Event>) {
        let mut t = self.tuning.flotsam.clone();
        t.reach = self.reach();
        let current = self.current();
        if self.flood() {
            // A flood brings more down with it.
            t.gap *= 0.7;
        }
        let t = &t;
        self.flotsam
            .spawn(&mut self.rng, &self.river, self.camera.x, VIEW_W, t);
        self.flotsam.drift(&self.river, current, t);
        let caps = stores::caps(&self.boat);
        let max_hooks = self.max_hooks();
        // Once a voyage, a dog paddling in the river ahead; again later if missed.
        if self.pet.is_none() && self.mile() >= self.dog_mile as f32 {
            self.dog_mile += pet::AGAIN_MILES;
            let x = self.camera.x + VIEW_W + 60.0;
            let y = self.river.center(x) + self.river.half_width(x) * self.rng.range_f32(-0.4, 0.4);
            let roll = self.rng.u32();
            self.flotsam.put(flotsam::Kind::Dog, vec2(x, y), roll);
            self.say("A dog is paddling in the river ahead!");
        }
        let on_anchor = World::screen_pointer(input).is_some_and(|p| anchor_rect().contains(p));
        if pressed.mouse_left
            && !self.build.open
            && !on_anchor
            && let Some(at) = World::pointer(input, self.camera)
            && let Some(item) = self.flotsam.throw_at(&self.boat, at, max_hooks, t)
        {
            self.thrown += 1;
            events.push(Event::Hooked { item });
        }
        if self.helm_is_auto() {
            self.flotsam
                .auto_throw(&self.boat, &self.stores, &caps, max_hooks, t);
        }
        for l in self.flotsam.haul(&self.boat, &mut self.stores, &caps, t) {
            let g = l.got;
            self.hauled += 1;
            if l.kind == flotsam::Kind::Castaway {
                self.rescue(events);
            }
            if l.kind == flotsam::Kind::Bottle {
                match flotsam::NOTES.get(self.notes as usize) {
                    Some(note) => self.say(format!("A note in a bottle: {note}")),
                    None => self.another_bottle(),
                }
                self.notes += 1;
            }
            if l.kind == flotsam::Kind::Dog && self.pet.is_none() {
                self.pet = Some(pet::Pet::new(&self.boat));
                events.push(Event::Dog);
                self.say(
                    "The dog scrambles aboard and shakes itself dry. The crew name it Biscuit.",
                );
            }
            let quiet = self.landed_sound > 0 && self.tick < self.landed_sound + LANDED_GAP;
            if !quiet {
                self.landed_sound = self.tick;
            }
            events.push(Event::Landed {
                quiet,
                kind: l.kind,
                wood: g.wood,
                scrap: g.scrap,
                cloth: g.cloth,
                food: g.food,
                water: g.water,
                x: l.at.x,
                y: l.at.y,
            });
        }
    }

    /// A new member, named in turn from the seed.
    pub fn add_crew(&mut self) -> u32 {
        let id = self.next_crew;
        self.next_crew += 1;
        let name = ((self.river.seed as usize + id as usize * 7) % crew::NAMES.len()) as u8;
        let look = self.rng.u32();
        let mut m = crew::new_member(id, name, look, &self.boat);
        m.joined = self.clock().0;
        m.knack = Some(growth::new_knack(&self.crew, river::hash(look, 0x5C1)));
        self.crew.push(m);
        id
    }

    /// A castaway pulled from the water: they stay if there is room, or are
    /// set on the bank.
    fn rescue(&mut self, events: &mut Vec<Event>) {
        if self.crew.len() < self.crew_room() {
            let who = self.add_crew();
            events.push(Event::Joined { who });
            let name = self.member(who).map(|m| m.name()).unwrap_or("Someone");
            self.say(format!(
                "{name} was pulled from the water and stays aboard."
            ));
        } else {
            // The first few say what would keep the next.
            let told = self
                .log
                .iter()
                .any(|l| l.text.contains("wades for the bank"));
            let k = river::hash3(self.river.seed, self.tick as u32, 0xCA5) as usize % 4;
            self.say(if self.crew.len() < 3 || told {
                "A castaway, dried off, wades for the bank. Build a bed to keep the next."
            } else {
                [
                    "A castaway, dried off, wades for the bank. Build a bed to keep the next.",
                    "A castaway, fed and dry, wades for the bank and waves the boat off.",
                    "A castaway comes aboard, tells a tall story and wades for the bank.",
                    "A castaway, in a borrowed shirt, wades for the bank.",
                ][k]
            });
        }
    }

    /// A bottle after the last of the notes: a few coins in one, or something
    /// else to look at.
    fn another_bottle(&mut self) {
        let k = self.notes as usize;
        let name = match self.crew.len() {
            0 => "Somebody",
            n => self.crew[k * 7 % n].name(),
        };
        let line = match k % 9 {
            0 => {
                let coins = 4 + k as u32 % 5;
                self.purse.coins += coins;
                format!("A bottle with {coins} coins in it, and a note: \"For luck.\"")
            }
            1 => format!("A bottle: \"Hello, downstream!\" {name} writes one back and lets it go."),
            2 => "A bottle with a child's drawing of a boat in it. It goes up by the stove.".into(),
            3 => format!("An empty bottle. {name} finds a flower for it."),
            4 => "A bottle with a map in it, of some other river.".into(),
            5 => "Another bottle. The note inside is too washed out to read.".into(),
            6 => format!("A bottle with a recipe in it. {name} says it is for glue."),
            7 => "A bottle with a smaller bottle in it. That one is empty.".into(),
            _ => format!(
                "A bottle: \"Whoever finds this, it is your turn to cook.\" {name} hides it."
            ),
        };
        self.say(line);
    }

    /// How many crew the boat has room for: one more than its beds.
    pub fn crew_room(&self) -> usize {
        self.boat.count(Room::Bed) + 1
    }

    /// Brings a steamer up from behind now and then, and moves it on.
    fn step_traffic(&mut self, events: &mut Vec<Event>) {
        let current = self.current();
        if let Some(s) = &mut self.steamer {
            let view_right = self.camera.x + VIEW_W;
            match s.step(&self.river, current, &self.boat, view_right) {
                traffic::Moment::Passed => {
                    let at = s.pos;
                    self.say("The paddle steamer churns past. Its passengers wave.");
                    events.push(Event::Steamer { x: at.x, y: at.y });
                }
                traffic::Moment::Gone => self.steamer = None,
                traffic::Moment::None => {}
            }
            return;
        }
        let mile = self.mile();
        if mile < self.steamer_mile as f32 || self.anchor.down || self.moor.is_some() {
            return;
        }
        let hull = self.boat.hull_rect();
        // Not near a landmark: it would sail through the lock gates or the ferry.
        if !landmarks::between(hull.x - 700.0, hull.right() + 1500.0).is_empty() {
            return;
        }
        let Some((off, boat_off)) = traffic::way_past(&self.boat, &self.river) else {
            return;
        };
        self.steamer_mile = traffic::next_mile(self.river.seed, mile as u32);
        self.steamer = Some(traffic::Steamer::new(
            &self.boat,
            &self.river,
            self.camera.x,
            off,
            boat_off,
        ));
        self.say("A paddle steamer is coming up behind.");
    }

    pub fn say(&mut self, text: impl Into<String>) {
        self.log.push(LogLine {
            tick: self.tick,
            text: text.into(),
        });
        if self.log.len() > 6 {
            self.log.remove(0);
        }
    }

    pub fn member(&self, id: u32) -> Option<&Member> {
        self.aboard().find(|m| m.id == id)
    }

    /// Everyone living on the boat: the crew, then the passengers.
    pub fn aboard(&self) -> impl Iterator<Item = &Member> + Clone {
        self.crew
            .iter()
            .chain(self.fares.riders.iter().map(|r| &r.m))
    }

    /// What helps everyone aboard along just now.
    pub fn help(&self) -> crew::Help {
        let mut h = crew::Help::default();
        fares::help(self, &mut h);
        comforts::help(&self.boat, &mut h);
        if pairs::count(&self.boat, pairs::Pair::Workshop) > 0 {
            h.craft += 15;
        }
        h
    }

    /// Steps since the last flash of lightning, if one lit the sky in the
    /// last 12 steps.
    pub fn lightning_age(&self) -> Option<u64> {
        if !self.lightning() {
            return None;
        }
        let b = self.tick / 6;
        (0..=2u64)
            .filter(|&k| k <= b)
            .find(|&k| weather::flash_in_block(self.river.seed, b - k))
            .map(|k| self.tick - (b - k) * 6)
            .filter(|&age| age < 12)
    }

    /// Whether this is weather with lightning: a storm out of winter.
    fn lightning(&self) -> bool {
        self.weather() == Weather::Storm && self.season() != weather::Season::Winter
    }

    pub fn weather(&self) -> Weather {
        Weather::ALL
            .into_iter()
            .find(|k| k.name() == self.tuning.day.weather)
            .unwrap_or_else(|| weather::of_day(self.river.seed, self.clock().0))
    }

    /// How bright the rainbow is, 0 to 1: on the first fine morning after a
    /// wet day, out of winter, one stands over the river from 7 till 11.
    pub fn rainbow(&self) -> f32 {
        use weather::{Season, Weather};
        let (day, hour) = self.clock();
        let today = self.weather();
        if day < 2
            || self.season() == Season::Winter
            || !matches!(today, Weather::Clear | Weather::Cloudy)
        {
            return 0.0;
        }
        let fixed = Weather::ALL
            .iter()
            .any(|k| k.name() == self.tuning.day.weather);
        let yesterday = if fixed {
            today
        } else {
            weather::of_day(self.river.seed, day - 1)
        };
        if !yesterday.wet() {
            return 0.0;
        }
        let strength = (hour - 7.0).min(11.0 - hour).clamp(0.0, 1.0);
        if today == Weather::Cloudy {
            strength * 0.6
        } else {
            strength
        }
    }

    /// How bright the northern lights are, 0 to 1: on about half the clear
    /// nights of winter they ripple over the sky, rising an hour after dusk
    /// and gone by first light.
    pub fn aurora(&self) -> f32 {
        let (day, hour) = self.clock();
        // The night belongs to the evening it began on, and so does its sky.
        let evening = if hour < 12.0 {
            day.saturating_sub(1)
        } else {
            day
        };
        let fixed = Weather::ALL
            .iter()
            .any(|k| k.name() == self.tuning.day.weather);
        let sky = if fixed {
            self.weather()
        } else {
            weather::of_day(self.river.seed, evening)
        };
        let season = weather::Season::of_day(evening, self.tuning.day.season_days);
        if !self.night() || season != weather::Season::Winter || sky != Weather::Clear {
            return 0.0;
        }
        if river::unit(river::hash3(self.river.seed, evening, 0xA0A0)) >= 0.5 {
            return 0.0;
        }
        let after_dusk = if hour >= 12.0 {
            hour - 20.5
        } else {
            hour + 3.5
        };
        let mut before_dawn = if hour < 12.0 { 6.0 - hour } else { 30.0 - hour };
        // If the new day after midnight brings cloud, they fade within the hour.
        if hour < 12.0 && self.weather() != Weather::Clear {
            before_dawn = before_dawn.min(1.0 - hour);
        }
        after_dusk.min(before_dawn).clamp(0.0, 1.0)
    }

    /// Whether the last landmark passed or the next is on screen, or nearly.
    pub fn landmark_near(&self) -> bool {
        let near = |k: u32| {
            let x = landmarks::at(k).1;
            (self.camera.x - 300.0..self.camera.x + VIEW_W + 300.0).contains(&x)
        };
        let next = self.landmarks.next;
        near(next) || next.checked_sub(1).is_some_and(near)
    }

    /// A regatta racing past, if one is: which one, and how far across the
    /// view it has come, 0 to 1. Now and then on a fine day out of winter a
    /// fleet of little sailboats overtakes the boat.
    pub fn regatta(&self) -> Option<(u32, f32)> {
        let (_, hour) = self.clock();
        if !(9.0..17.0).contains(&hour)
            || self.season() == weather::Season::Winter
            || !matches!(self.weather(), Weather::Clear | Weather::Cloudy)
        {
            return None;
        }
        // Not through a landmark: the lock, the bridge or the ferry rope.
        if self.landmark_near() {
            return None;
        }
        // Nor round an island.
        let x = self.boat.center().x;
        if !forks::between(self.river.seed, x - 2000.0, x + 2000.0).is_empty() {
            return None;
        }
        let n = (self.tick / REGATTA_EVERY) as u32;
        let phase = self.tick % REGATTA_EVERY;
        let h = river::hash(self.river.seed ^ 0x5A11, n);
        if river::unit(h) >= REGATTA_CHANCE || phase >= REGATTA_TRAVEL {
            return None;
        }
        Some((n, phase as f32 / REGATTA_TRAVEL as f32))
    }

    /// The season of today.
    pub fn season(&self) -> weather::Season {
        weather::Season::of_day(self.clock().0, self.tuning.day.season_days)
    }

    /// Whether the river is in flood: a rainy day in spring, when it runs
    /// high, fast and brown, with more driftwood coming down.
    pub fn flood(&self) -> bool {
        self.season() == weather::Season::Spring && self.weather() == Weather::Rain
    }

    /// The current the river runs at today.
    pub fn current(&self) -> f32 {
        let flood = if self.flood() { FLOOD_CURRENT } else { 1.0 };
        self.tuning.river.current * flood
    }

    /// The hours before dark, when the crew gather for a tune.
    pub fn evening(&self) -> bool {
        (18.0..20.5).contains(&self.clock().1)
    }

    pub fn night(&self) -> bool {
        weather::is_night(self.clock().1)
    }

    /// One step of the world at the plain pace.
    fn step_once(&mut self, input: &Input, events: &mut Vec<Event>) {
        self.tick += 1;
        let mut pressed = input.newly_pressed(&self.prev_input);
        // Left and right outside build mode and the book do nothing, and leave watching be.
        let touched = input.axis_y() != 0.0
            || (self.build.open && input.axis_x() != 0.0)
            || pressed.a
            || pressed.b
            || pressed.start
            || pressed.shift
            || pressed.held(SLEEP)
            || pressed.mouse_left
            || pressed.mouse_right;
        self.idle = if touched {
            0
        } else {
            self.idle.saturating_add(1)
        };
        if self.fishing() {
            // A line out is not left to the watching camera, though the helm
            // still takes over.
            self.idle = self
                .idle
                .min(self.tuning.camera.watch_after.saturating_sub(1));
        }

        let steer = self.steer(input);
        let current = self.current();
        // Tied up at the bank, the boat holds where it is.
        let knock = if self.moor.is_some() {
            self.boat.vx = 0.0;
            self.boat.vy = 0.0;
            Knock::None
        } else {
            boat::drift(
                &mut self.boat,
                &self.river,
                steer,
                current,
                &self.tuning.boat,
            )
        };
        if let Knock::Hit { col, row, rock } = knock
            && let Some((c, r)) = boat::nearest_hull_cell(&self.boat, col, row)
        {
            if !self.copper_holds()
                && let Some(cell) = self.boat.cell_mut(0, c, r)
            {
                cell.leak = (cell.leak + 1).min(3);
            }
            let at = self.boat.cell_rect(c, r).center();
            events.push(Event::Knocked {
                col: c,
                row: r,
                rock,
                x: at.x,
                y: at.y,
            });
        }
        self.hold_at_lock(events);
        if self.step_journal(input, &pressed, events) {
            pressed.a = false;
            pressed.b = false;
            pressed.mouse_left = false;
        }
        if self.step_sleep(input, &pressed, events) {
            pressed.mouse_left = false;
        }
        if self.step_rod(input, &pressed, events) {
            pressed.mouse_left = false;
        }
        let on_button = World::screen_pointer(input).is_some_and(|p| anchor_rect().contains(p));
        let asked = !self.build.open && (pressed.b || (pressed.mouse_left && on_button));
        if moor::press(self, asked, events) {
            pressed.b = false;
            pressed.mouse_left = false;
        }
        self.step_anchor(input, &pressed, events);
        self.step_build(input, &pressed, events);
        self.step_flotsam(input, &pressed, events);
        self.step_ice(events);
        self.step_landmarks(events);
        self.step_forks(events);
        angling::step(self, events);
        towns::step(self, events);
        self.step_traffic(events);
        self.step_living(events);
        self.step_plans(events);
        asks::step(self);
        moor::step(self, events);
        fares::step(self, events);
        for m in &mut self.crew {
            crew::settle(m, &self.boat);
        }
        for r in &mut self.fares.riders {
            crew::settle(&mut r.m, &self.boat);
        }
        chores::hold_the_dog(self);
        let night = self.night();
        if let Some(p) = &mut self.pet {
            p.step(&self.boat, &mut self.rng, night);
        }
        gull::step(self, events);
        cat::step(self, events);
        let mile = self.mile().floor() as u32;
        if mile > self.miles {
            self.miles = mile;
            events.push(Event::Mile { mile });
        }
        friends::step(self, events);
        tales::step(self, events);
        growth::step(self, events);
        wishes::step(self, events);
        cooking::step(self);
        pairs::step(self, events);
        wedding::step(self, events);
        birthday::step(self, events);
        midwinter::step(self, events);
        milestones::step(self, events);
        if self.aurora() > 0.0 {
            self.tick -= 1;
            let before = self.aurora();
            self.tick += 1;
            if before == 0.0 {
                self.say("Green lights ripple across the northern sky.");
            }
        }
        if self.regatta().is_some() {
            self.tick -= 1;
            let before = self.regatta();
            self.tick += 1;
            if before.is_none() || self.tick == 1 {
                self.say("A regatta! Little sailboats race past, sails of every color.");
            }
        }
        self.step_camera();
        self.prev_input = *input;
        Lessons::step_in(self, lessons::LESSONS, |w| &mut w.lessons);
    }

    /// At dawn, when the stores are full to spare, the crew dress the boat a
    /// little more: bunting, flower boxes, paint on the hull, a rowboat towed
    /// behind, a flag, then a string of lights.
    fn dress_up(&mut self, day: u32) {
        const COST: [(u32, u32); DRESSINGS as usize] =
            [(8, 4), (6, 10), (4, 16), (2, 24), (10, 6), (6, 8)];
        if self.dressed as usize >= COST.len() || self.crew.is_empty() {
            return;
        }
        let (cloth, wood) = COST[self.dressed as usize];
        let caps = stores::caps(&self.boat);
        let spare = self.stores.cloth >= caps.cloth.saturating_sub(2).max(cloth)
            && self.stores.wood >= (caps.wood * 3 / 4).max(wood);
        if !spare {
            return;
        }
        self.stores.cloth -= cloth;
        self.stores.wood -= wood;
        self.dressed += 1;
        let who = self.crew[day as usize % self.crew.len()].name();
        let line = match self.dressed {
            1 => format!("{who} strings bunting along the rails."),
            2 => format!("{who} hangs flower boxes over the side."),
            3 => format!("{who} paints a stripe along the hull."),
            4 => format!("{who} builds a little rowboat and ties it on behind."),
            5 => format!("{who} raises a flag over the top floor."),
            _ => format!("{who} hangs a string of lights round the top floor."),
        };
        self.say(line);
    }

    fn step_living(&mut self, events: &mut Vec<Event>) {
        let (day, _) = self.clock();
        if self.mile_at_dawn.is_none() {
            self.mile_at_dawn = Some(self.mile());
        }
        if day != self.day {
            self.day = day;
            let w = self.weather();
            events.push(Event::Dawn { day, weather: w });
            let line = match w {
                Weather::Clear => format!("Day {day}: clear skies ahead."),
                Weather::Cloudy => format!("Day {day}: grey skies."),
                Weather::Rain if self.flood() => {
                    format!("Day {day}: spring rain. The river runs high and fast.")
                }
                Weather::Rain => format!("Day {day}: rain. The barrels will fill."),
                Weather::Storm => format!("Day {day}: a storm is coming in."),
                Weather::Fog => format!("Day {day}: thick fog on the water."),
            };
            // How far the river carried us yesterday, once there is a yesterday.
            let mile = self.mile();
            let line = match self.mile_at_dawn {
                Some(before) if mile - before >= 0.1 => {
                    format!("{line} {:.1} miles yesterday.", mile - before)
                }
                _ => line,
            };
            self.mile_at_dawn = Some(mile);
            self.say(line);
            let days = self.tuning.day.season_days;
            let winter = weather::Season::Winter;
            if weather::Season::of_day(day, days) == winter
                && weather::Season::of_day(day.saturating_sub(1), days) != winter
                && !self.crew.is_empty()
                && boat_draw::snowman_cell(self).is_some()
            {
                self.say("Snow on the deck! The crew build a snowman by the rail.");
            }
            self.dress_up(day);
        }
        let weather = self.weather();
        let t = &self.tuning.day;
        // Planters grow, faster up in the sun.
        let green = fares::green(self);
        let step = crew::steps_at(self.tick, green);
        // Those with a barrel beside them are watered as they need it.
        let watered = crew::steps_at(self.tick, green + 25);
        let garden: Vec<crew::Spot> = (self.boat.cells.iter())
            .filter(|c| c.room == Room::Planter && c.fill < crew::GROWN)
            .map(|c| c.spot())
            .filter(|&s| pairs::partner(&self.boat, pairs::Pair::Garden, s).is_some())
            .collect();
        // And bees from a box of flowers do as much for one.
        let bees: Vec<crew::Spot> = (self.boat.cells.iter())
            .filter(|c| c.room == Room::Planter && c.fill < crew::GROWN)
            .map(|c| c.spot())
            .filter(|&s| pairs::partner(&self.boat, pairs::Pair::Bees, s).is_some())
            .collect();
        let both = crew::steps_at(self.tick, green + 50);
        for c in &mut self.boat.cells {
            if c.room == Room::Planter && c.fill < crew::GROWN {
                let step = match (garden.contains(&c.spot()), bees.contains(&c.spot())) {
                    (true, true) => both,
                    (false, false) => step,
                    _ => watered,
                };
                let sun = if c.floor > 0 { 2 } else { 1 };
                let rain = if weather.wet() { 1 } else { 0 };
                let per = crew::GROWN as f32 / t.grow_steps.max(1) as f32;
                let up = ((sun + rain) as f32 * per).ceil() as u32 * step;
                c.fill = (c.fill + up).min(crew::GROWN);
            }
        }
        // Rain fills the barrels.
        let canvas = towns::Fitting::wait_share(self.purse.grade(towns::Fitting::Canvas));
        let rain_every = ((t.rain_every as f32 * canvas) as u32).max(1);
        if weather.wet() && self.tick.is_multiple_of(u64::from(rain_every)) {
            let caps = stores::caps(&self.boat);
            let barrels = self.boat.count(Room::Barrel) as u32;
            self.stores.add(Good::Water, barrels, &caps);
        }
        // Thunder after each flash: soon after for a near one, later for a far one.
        if self.lightning() && self.tick.is_multiple_of(6) {
            let b = self.tick / 6;
            for back in 1..=21u64 {
                if back > b {
                    break;
                }
                let fb = b - back;
                if weather::flash_in_block(self.river.seed, fb) {
                    let delay = weather::thunder_delay(self.river.seed, fb);
                    let due = fb * 6 + delay;
                    if due / 6 == b {
                        events.push(Event::Thunder { near: delay < 40 });
                    }
                }
            }
        }
        // A storm knocks the hull now and then.
        if weather == Weather::Storm && self.tick.is_multiple_of(u64::from(t.storm_every.max(1))) {
            let hull: Vec<(i32, i32)> = self.boat.hull().map(|c| (c.col, c.row)).collect();
            if !hull.is_empty() {
                let (c, r) = hull[self.rng.index(hull.len())];
                if self.copper_holds() {
                    self.say("A wave slaps the copper, and it holds.");
                } else {
                    if let Some(cell) = self.boat.cell_mut(0, c, r) {
                        cell.leak = (cell.leak + 1).min(3);
                    }
                    self.say("A wave slaps the hull. A leak!");
                }
            }
        }
        chores::weather_the_deck(self);
        // The crew.
        let today = chores::Today::of(self);
        let caps = stores::caps(&self.boat);
        let night = self.night();
        let evening = self.evening();
        let afternoon = (14.0..18.0).contains(&self.clock().1);
        let mut said: Vec<String> = Vec::new();
        let mut fished: Vec<(u32, String, bool)> = Vec::new();
        // Among the herons and in a fishing hole the fish bite twice as often.
        let mut crew_t = self.tuning.crew.clone();
        if self.fishing_hole() {
            crew_t.fish_every = (crew_t.fish_every / 2).max(1);
        }
        // Better tackle from the shipwright.
        let tackle = towns::Fitting::wait_share(self.purse.grade(towns::Fitting::Tackle));
        crew_t.fish_every = ((crew_t.fish_every as f32 * tackle) as u32).max(1);
        let help = self.help();
        crew_t.fish_every = (crew_t.fish_every * 100 / help.fish.max(1)).max(1);
        // In winter the fish lie deep and bite half as often.
        if self.season() == weather::Season::Winter {
            crew_t.fish_every = crew_t.fish_every.saturating_mul(2);
        }
        // While build mode is open the pieces are still being marked out:
        // the carrying starts once it shuts.
        let ready = if self.build.open {
            Vec::new()
        } else {
            plans::ready(&self.boat, &self.river, &self.plans)
        };
        let story = self.tales.telling.is_some();
        let tree = (midwinter::tree(self))
            .map(|t| midwinter::around(self, t))
            .unwrap_or_default();
        let hands = self.crew.len();
        let mut stowed: Vec<u32> = Vec::new();
        let mut eggs: Vec<(u32, crew::Spot)> = Vec::new();
        let mut cooked: Vec<(u32, cooking::Dish, crew::Spot)> = Vec::new();
        let cook = cooking::wanted(self);
        let bowls = cooking::bowls(self);
        let fish_wanted = self.kitchen.wants_fish(bowls);
        for i in 0..hands + self.fares.riders.len() {
            let me = if i < hands {
                self.crew[i].id
            } else {
                self.fares.riders[i - hands].m.id
            };
            let others: Vec<Member> = self.aboard().filter(|o| o.id != me).cloned().collect();
            let mut ship = crew::Ship {
                boat: &mut self.boat,
                stores: &mut self.stores,
                caps,
                night,
                evening,
                rng: &mut self.rng,
                day_len: self.tuning.day.length,
                tick: self.tick,
                plans: &mut self.plans,
                ready: &ready,
                carry: self.tuning.build.carry,
                laden: self.tuning.build.laden_walk,
                keep: plans::keep(&self.tuning.build),
                crew: hands + self.fares.riders.len(),
                afternoon,
                today,
                help,
                bonds: &self.growth.bonds,
                story,
                tree: &tree,
                cook,
                fish_wanted,
                pot: &mut self.kitchen.pot,
            };
            let m = if i < hands {
                &mut self.crew[i]
            } else {
                &mut self.fares.riders[i - hands].m
            };
            let who = m.id;
            let name = m.name();
            match crew::step(m, &others, &mut ship, &crew_t) {
                Some(Deed::Fished) => {
                    self.kitchen.note(cooking::Kind::Fish, 1);
                    events.push(Event::Fish { who });
                    let at = m.world(&self.boat) + vec2(10.0, 6.0);
                    self.flotsam.popups.push(flotsam::Popup {
                        pos: at,
                        good: Good::Food,
                        amount: 1,
                        age: 0,
                    });
                    fished.push((who, name.to_string(), false));
                }
                Some(Deed::LetGo) => {
                    events.push(Event::Fish { who });
                    let kept = self.kitchen.swap_in_a_fish(bowls);
                    fished.push((who, name.to_string(), !kept));
                }
                Some(Deed::Repaired) => {
                    events.push(Event::Repaired { who });
                    said.push(format!("{name} patched a leak."));
                }
                Some(Deed::Harvested(n)) => {
                    self.kitchen.note(cooking::Kind::Greens, n);
                    events.push(Event::Harvested { who });
                    // Now and then, not each time: they do little else some days.
                    let told = |l: &LogLine| HARVESTS.iter().any(|h| l.text.ends_with(h));
                    if !self.log.iter().any(told) {
                        let k = river::hash3(self.river.seed, self.tick as u32, 0x4A2) as usize
                            % HARVESTS.len();
                        said.push(format!("{name} {}", HARVESTS[k]));
                    }
                }
                Some(Deed::WentToBed) if night => {
                    // The first of them and the last: the rest go without a word.
                    let up = others[..hands.saturating_sub(1).min(others.len())]
                        .iter()
                        .filter(|o| o.job != crew::Job::Sleep)
                        .count();
                    let told = |ends: &[&str]| {
                        (self.log.iter()).any(|l| ends.iter().any(|e| l.text.ends_with(e)))
                    };
                    let lit = self.boat.count(Room::Lantern) > 0;
                    // No lantern, none to blow out, and no stove, none to bank.
                    let last = match self.line_tonight(0xBED) {
                        0 if !lit => LAST_TO_BED[1],
                        2 if self.boat.count(Room::Stove) == 0 => LAST_TO_BED[3],
                        n => LAST_TO_BED[n],
                    };
                    if i >= hands {
                        // A passenger goes when they please.
                    } else if up == 0 && !told(&LAST_TO_BED) {
                        said.push(format!("{name} {last}"));
                    } else if up + 1 == hands && !told(&FIRST_TO_BED) {
                        said.push(format!("{name} {}", FIRST_TO_BED[self.line_tonight(0xBEE)]));
                    }
                }
                // On the way to a drink from a full barrel there is nothing to
                // tell: only when there is little left.
                Some(Deed::Hungry { food, water }) => {
                    let few = 2 * hands as u32;
                    match (
                        food && self.stores.food < few,
                        water && self.stores.water < few,
                    ) {
                        (true, true) => said.push(format!("{name} is hungry and thirsty.")),
                        (true, false) => said.push(format!("{name} is hungry.")),
                        (false, true) => said.push(format!("{name} is thirsty.")),
                        _ => {}
                    }
                }
                Some(Deed::Delivered) => {
                    let at = m.world(&self.boat);
                    events.push(Event::Delivered { x: at.x, y: at.y });
                }
                Some(Deed::Hammered) => {
                    let at = m.world(&self.boat);
                    events.push(Event::Hammered { x: at.x, y: at.y });
                }
                Some(Deed::Rubbed(c)) => {
                    let at = m.world(&self.boat);
                    events.push(Event::Rubbed {
                        mop: c == chores::Chore::Scrub,
                        x: at.x,
                        y: at.y,
                    });
                    chores::tell(self, who, Job::Chore(c));
                }
                Some(Deed::Did(chore)) => {
                    if chore == chores::Chore::Eggs {
                        eggs.push((who, m.target));
                    }
                    events.push(Event::Chore { who, chore });
                    chores::tell(self, who, Job::Chore(chore));
                }
                Some(Deed::SatDown(pastime)) => {
                    events.push(Event::Pastime { who, pastime });
                    chores::tell(self, who, Job::Pastime(pastime));
                }
                Some(Deed::Stowed) => stowed.push(who),
                Some(Deed::Cooked(dish, stove)) => cooked.push((who, dish, stove)),
                Some(Deed::StruckUp) => {
                    events.push(Event::Tune { who });
                    let by = if !tree.is_empty() {
                        "tree"
                    } else if self.boat.count(Room::Lantern) > 0 {
                        "lantern"
                    } else {
                        "stove"
                    };
                    // Told once an evening, whoever takes it up again.
                    let told = |l: &LogLine| TUNES.iter().any(|t| l.text.contains(t));
                    let k = self.line_tonight(0x70E);
                    if !self.log.iter().any(told) {
                        said.push(format!("{name} {} the {by}.", TUNES[k]));
                    }
                }
                _ => {}
            }
        }
        for (who, s) in eggs {
            comforts::gather(self, who, s, events);
        }
        for who in stowed {
            fares::stowed(self, who);
        }
        for (who, dish, stove) in cooked {
            cooking::served(self, who, dish, stove, events);
        }
        // What the crew catch goes in the fish book; a new kind or the biggest
        // yet is worth a line.
        let mut weighed = Vec::new();
        for (who, name, let_go) in fished {
            let (kind, lb, line) = fish::crew_catch(self, who, &name);
            cat::caught(self, who);
            wishes::caught(self, who, kind, events);
            if let Some(mut line) = line {
                if let_go {
                    line.push_str(" It went back: the larder is full.");
                }
                events.push(Event::Caught {
                    kind,
                    lb,
                    new: self.book.page(kind).caught == 1,
                    by_rod: false,
                });
                said.push(line);
            }
            weighed.push((kind, lb, name));
        }
        for line in said {
            self.say(line);
        }
        for (kind, lb, name) in weighed {
            angling::weigh(self, kind, lb, &name);
        }
    }

    /// The day, from 1, and the hour, 0 to 24.
    pub fn clock(&self) -> (u32, f32) {
        let len = self.tuning.day.length.max(1) as f32;
        let hours = self.tuning.day.start_hour + self.tick as f32 / len * 24.0;
        (1 + (hours / 24.0) as u32, hours % 24.0)
    }

    /// The highest floor drawn in full; floors above it show as outlines.
    pub fn shown_floor(&self) -> u8 {
        if self.build.open {
            self.build.floor
        } else if self.folded() {
            0
        } else {
            self.boat.top_floor()
        }
    }

    /// Whether the stove has a fire in it.
    pub fn stove_lit(&self) -> bool {
        let (_, hour) = self.clock();
        let mealtime = (6.5..8.5).contains(&hour) || (17.5..20.5).contains(&hour);
        let busy = |m: &Member| matches!(m.job, crew::Job::Eat | crew::Job::Cook);
        mealtime || self.night() || self.aboard().any(busy)
    }

    /// Holds the boat at a closed lock gate until the lock has filled.
    /// Holds the boat at a lock while it fills, or at the ferry's rope while
    /// the ferry crosses.
    fn hold_at_lock(&mut self, events: &mut Vec<Event>) {
        let right = self.boat.hull_rect().right();
        let Some((n, kind, lx)) = self.landmarks.hold_ahead(right) else {
            return;
        };
        let stop = landmarks::stop_x(kind, lx);
        if right <= stop {
            return;
        }
        self.boat.pos.x -= right - stop;
        self.boat.vx = 0.0;
        self.landmarks.lock_wait += 1;
        if self.landmarks.lock_wait == 1 {
            self.say(match kind {
                Landmark::Lock => "The lock gates close. We wait while it fills.",
                _ => "The ferry's rope is across the river. We wait while it crosses.",
            });
        }
        if self.landmarks.lock_wait >= landmarks::hold_steps(kind) {
            self.landmarks.lock_wait = 0;
            self.landmarks.lock_passed = Some(n);
            if kind == Landmark::Lock {
                events.push(Event::LockOpened { n });
                tolls::pay(self, Toll::Lock, events);
                self.say("The gates swing open. On we go.");
            } else {
                events.push(Event::FerryCrossed { n });
                tolls::pay(self, Toll::Ferry, events);
                self.say("The ferry lands and drops its rope. On we go.");
            }
        }
    }

    /// Whether the boat is under a low bridge, with its upper floors folded down.
    pub fn folded(&self) -> bool {
        let hull = self.boat.hull_rect();
        landmarks::between(hull.x - 80.0, hull.right() + 80.0)
            .iter()
            .any(|&(_, k, lx)| {
                k == Landmark::Bridge && hull.right() > lx - 34.0 && hull.x < lx + 34.0
            })
    }

    fn step_landmarks(&mut self, events: &mut Vec<Event>) {
        let x = self.boat.center().x;
        loop {
            let n = self.landmarks.next;
            let (kind, lx) = landmarks::at(n);
            if x < lx - kind.reached_before() {
                break;
            }
            self.landmarks.next += 1;
            events.push(Event::Landmark { n, kind });
            self.reach_landmark(n, kind, lx, events);
        }
        // At the market, the crew trade what there is plenty of for what is short.
        if landmarks::in_span(Landmark::Market, x).is_some() {
            if self.landmarks.trade_wait > 0 {
                self.landmarks.trade_wait -= 1;
            } else {
                self.landmarks.trade_wait = 240;
                self.trade(events);
            }
        }
    }

    fn reach_landmark(&mut self, n: u32, kind: Landmark, lx: f32, events: &mut Vec<Event>) {
        let lap = if n >= landmarks::COUNT { " again" } else { "" };
        match kind {
            Landmark::Landing => {
                if n < landmarks::COUNT || self.crew.len() < self.crew_room() {
                    let who = self.add_crew();
                    events.push(Event::Joined { who });
                    let name = self.member(who).map(|m| m.name()).unwrap_or("Someone");
                    self.say(format!(
                        "{name}, a fisher stranded at the landing, comes aboard."
                    ));
                } else {
                    self.say("A fisher at the landing waves: no bed spare, so they wait for the next boat.");
                }
            }
            Landmark::Barge => {
                let half = self.river.half_width(lx);
                let side = if landmarks::top_side(n) { -1.0 } else { 1.0 };
                let pieces = 12 + 4 * landmarks::lap(n).min(3);
                for i in 0..pieces {
                    let k = match i % 6 {
                        0 => flotsam::Kind::Crate,
                        3 => flotsam::Kind::Barrel,
                        _ => flotsam::Kind::Scrap,
                    };
                    let px = lx - 120.0
                        + i as f32 * 480.0 / pieces as f32
                        + self.rng.range_f32(-10.0, 10.0);
                    let py = self.river.center(px) + side * half * self.rng.range_f32(0.1, 0.6);
                    let roll = self.rng.u32();
                    self.flotsam.put(k, vec2(px, py), roll);
                }
                self.say(format!(
                    "We pass the sunken barge{lap}. Scrap in the water!"
                ));
            }
            Landmark::Market => {
                self.say(format!(
                    "The floating market{lap}. We trade what we have spare."
                ));
                if self.angling.is_none() {
                    let m = angling::open(self, landmarks::lap(n));
                    self.say(format!(
                        "An angling match is on till the market bell. Heaviest fish wins; {} leads with a {:.1} lb {}.",
                        m.rival.who,
                        m.rival.lb,
                        m.rival.kind.name()
                    ));
                    self.angling = Some(m);
                }
            }
            Landmark::Lock => self.say(format!("The old lock{lap} ahead.")),
            Landmark::Bridge => {
                let line = if self.boat.top_floor() > 0 {
                    "The low bridge! The top floors fold down and everyone ducks."
                } else {
                    "Under the low bridge. Everyone ducks."
                };
                self.say(line);
                tolls::pay(self, Toll::Bridge, events);
            }
            Landmark::Herons => {
                self.say(format!("The heron colony{lap}: calm water, full of fish."))
            }
            Landmark::Lighthouse => {
                let caps = stores::caps(&self.boat);
                // Each lap the keeper knows us better, and the parcel grows.
                let more = 2 + landmarks::lap(n).min(3);
                let gift = [
                    (Good::Food, 5 * more),
                    (Good::Water, 5 * more),
                    (Good::Cloth, 3 * more),
                    (Good::Scrap, 3 * more),
                ];
                let at = self.boat.center();
                for (k, (g, n)) in gift.into_iter().enumerate() {
                    let got = self.stores.add(g, n, &caps);
                    if got > 0 {
                        self.flotsam.popups.push(flotsam::Popup {
                            pos: at + vec2(0.0, -10.0 * k as f32),
                            good: g,
                            amount: got,
                            age: 0,
                        });
                    }
                }
                events.push(Event::Gift);
                if n >= landmarks::COUNT {
                    self.say(
                        "The lighthouse keeper rows out again, with a bigger parcel this time.",
                    );
                } else {
                    self.say("The lighthouse keeper rows out with a parcel for us.");
                }
            }
            Landmark::Mill => {
                // The miller grinds our spare wood's worth into flour: food for wood.
                let caps = stores::caps(&self.boat);
                let room = caps
                    .get(Good::Food)
                    .saturating_sub(self.stores.get(Good::Food));
                let wood = self.stores.get(Good::Wood).min(12).min(room);
                if wood >= 2 {
                    *self.stores.get_mut(Good::Wood) -= wood;
                    let got = self.stores.add(Good::Food, wood, &caps);
                    let at = self.boat.center();
                    for (k, (good, amount)) in [(Good::Wood, wood), (Good::Food, got)]
                        .into_iter()
                        .enumerate()
                    {
                        self.flotsam.popups.push(flotsam::Popup {
                            pos: at + vec2(0.0, -10.0 * k as f32),
                            good,
                            amount,
                            age: 0,
                        });
                    }
                    events.push(Event::Traded {
                        gave: Good::Wood,
                        got: Good::Food,
                    });
                    self.say(format!(
                        "The old mill{lap}: the miller swaps flour for {wood} wood."
                    ));
                } else {
                    self.say(format!(
                        "The old mill{lap}. The miller waves; we have no wood to spare."
                    ));
                }
            }
            Landmark::Ferry => self.say(format!("The rope ferry{lap} ahead.")),
            Landmark::Lanterns => {
                for m in &mut self.crew {
                    m.rest = (m.rest + 0.25).min(1.0);
                }
                events.push(Event::Festival);
                let line = match landmarks::lap(n) % 3 {
                    0 => "The lantern festival{lap}! Lanterns drift past and the crew cheer.",
                    1 => "The lantern festival{lap}! This year the lanterns are blue and silver.",
                    _ => "The lantern festival{lap}! This year the lanterns are green and gold.",
                };
                self.say(line.replace("{lap}", lap));
                if self.night() {
                    self.say("Fireworks go up from the bank.");
                }
            }
        }
    }

    /// One trade at the market: two of the fullest good for one of the emptiest.
    fn trade(&mut self, events: &mut Vec<Event>) {
        let caps = stores::caps(&self.boat);
        let full = |g: Good| self.stores.get(g) as f32 / caps.get(g).max(1) as f32;
        // Food and water are kept unless nearly full; they and cloth are wanted most.
        let vital = |g: Good| matches!(g, Good::Food | Good::Water);
        let give = Good::ALL
            .into_iter()
            .filter(|&g| self.stores.get(g) >= 4 && full(g) > if vital(g) { 0.9 } else { 0.5 })
            .max_by(|a, b| full(*a).total_cmp(&full(*b)));
        let want = |g: Good| {
            full(g)
                - if vital(g) || g == Good::Cloth {
                    0.25
                } else {
                    0.0
                }
        };
        let get = Good::ALL
            .into_iter()
            .filter(|&g| full(g) < 0.6 && Some(g) != give)
            .min_by(|a, b| want(*a).total_cmp(&want(*b)));
        let (Some(give), Some(get)) = (give, get) else {
            return;
        };
        if give == get {
            return;
        }
        let back = if get == Good::Cloth { 1 } else { 2 };
        *self.stores.get_mut(give) -= 3;
        let got = self.stores.add(get, back, &caps);
        events.push(Event::Traded {
            gave: give,
            got: get,
        });
        let at = self.boat.center() + vec2(0.0, -12.0);
        self.flotsam.popups.push(flotsam::Popup {
            pos: at,
            good: get,
            amount: got,
            age: 0,
        });
        self.say(format!(
            "Traded 3 {} for {} {}.",
            give.name(),
            back,
            get.name()
        ));
    }

    /// The mile the boat is at, with its fraction.
    pub fn mile(&self) -> f32 {
        River::mile(self.boat.center().x)
    }
}

impl Game for World {
    const NAME: &'static str = "house_boat";
    const TITLE: &'static str = "House Boat";
    const MENU: MenuLook = menu::LOOK;
    const ICON: Option<&'static [u8]> = Some(include_bytes!("../icon.png"));
    const CANVAS_SIZE: (u32, u32) = (640, 360);
    const POINTER: bool = true;
    const KEYS: bool = true;
    const TOUCH_SHIFT: bool = true;
    const SLOTS: u32 = 3;
    const SAVE_ANYWHERE: bool = true;
    const ACTIONS: &'static [Action] = &[Action::new("sleep", "Sleep till dawn")
        .key(Bind::Q)
        .pad(Bind::PadNorth)];

    const ASSETS: &'static [AssetFile<'static>] = &[
        AssetFile {
            name: "palette.txt",
            bytes: include_bytes!("../assets/palette.txt"),
        },
        AssetFile {
            name: "art.png",
            bytes: include_bytes!("../assets/art.png"),
        },
        AssetFile {
            name: "art.sprites",
            bytes: include_bytes!("../assets/art.sprites"),
        },
        AssetFile {
            name: "sounds.toml",
            bytes: include_bytes!("../assets/sounds.toml"),
        },
        AssetFile {
            name: "gull.wav",
            bytes: include_bytes!("../assets/gull.wav"),
        },
        AssetFile {
            name: "rain.wav",
            bytes: include_bytes!("../assets/rain.wav"),
        },
        AssetFile {
            name: "dawn.wav",
            bytes: include_bytes!("../assets/dawn.wav"),
        },
        AssetFile {
            name: "ship_bell.wav",
            bytes: include_bytes!("../assets/ship_bell.wav"),
        },
    ];

    type Tuning = Tuning;
    type Event = Event;
    type Frame = DrawList;

    fn new(seed: u64, tuning: Tuning) -> Self {
        let mut rng = Rng::new(seed);
        let river = River::new(
            rng.u32(),
            tuning.river.base_half_width,
            tuning.river.meander,
        );
        let boat = Boat::starter(vec2(
            120.0 - 6.0 * boat::CELL,
            river.center(150.0) - 4.5 * boat::CELL,
        ));
        let mut world = World {
            rng,
            tuning,
            ids: Ids::default(),
            tick: 0,
            river,
            boat,
            camera: Vec2::ZERO,
            camera_y: 0.0,
            idle: 0,
            hauled: 0,
            mile_at_dawn: None,
            thrown: 0,
            anchor: Anchor::default(),
            pet: None,
            cat: None,
            dog_mile: pet::FIRST_MILE,
            shore: shore::Shore::default(),
            ice: ice::Ice::default(),
            dressed: 0,
            notes: 0,
            gull: None,
            milestones: None,
            landed_sound: 0,
            growth: growth::Growth::default(),
            friends: friends::Friends::default(),
            tales: tales::Tales::default(),
            wishes: wishes::Wishes::default(),
            kitchen: cooking::Kitchen::default(),
            pairs: None,
            wedding: None,
            rod: fish::Rod::default(),
            book: fish::Book::default(),
            page: BookPage::default(),
            picks: Vec::new(),
            fork_told: 0,
            fork_in: 0,
            fork_way: 0,
            fork_found: 0,
            angling: None,
            matches_won: 0,
            purse: towns::Purse::default(),
            fares: fares::Fares::default(),
            plans: Vec::new(),
            plan_ids: 0,
            asks: Vec::new(),
            asks_past: Vec::new(),
            moor: None,
            moor_wait: 0,
            stops: 0,
            journal: false,
            woke: 0,
            idle_told: 0,
            journal_skip: 0,
            steamer: None,
            steamer_mile: traffic::FIRST_MILE,
            lessons: Lessons::default(),
            miles: 0,
            prev_input: Input::NONE,
            flotsam: Flotsam::new(0.0),
            stores: stores::START,
            crew: Vec::new(),
            next_crew: 0,
            log: Vec::new(),
            day: 1,
            build: BuildMode::new(),
            landmarks: landmarks::Landmarks::default(),
            plan_wait: 0,
        };
        world.add_crew();
        world.camera_y = world.boat.center().y - VIEW_H * 0.5;
        world.step_camera();
        let start = world.tuning.start.clone();
        if start != "voyage" {
            scenarios::build(&mut world, &start);
        }
        world
    }

    fn step(&mut self, input: &Input, events: &mut Vec<Event>) {
        let pressed = input.newly_pressed(&self.prev_input);
        if self.journal && !self.build.open {
            // Left and right turn the pages of the open book.
            if pressed.right {
                self.page = self.page.turn(1);
            } else if pressed.left {
                self.page = self.page.turn(-1);
            }
        }
        // One step a frame, always: the river keeps its own easy pace.
        self.step_once(input, events);
    }

    fn draw(&self, d: &mut DrawList) {
        draw::world(self, d);
        draw::hud(self, d);
    }

    fn draw_menu(&self, _seat: u32, menu: &MenuView, d: &mut DrawList) {
        menu::draw(self, menu, d);
    }

    fn sound(event: &Event) -> Option<&'static str> {
        Some(match event {
            Event::Landed { quiet: true, .. } => return None,
            Event::Landed { .. } => "landed",
            Event::Hooked { .. } => "hook",
            Event::Built { .. } => "built",
            Event::Planned { .. } => "planned",
            Event::Delivered { .. } => "delivered",
            Event::Hammered { .. } => "hammer",
            Event::Rubbed { mop: true, .. } => "mop",
            Event::Rubbed { mop: false, .. } => "broom",
            Event::Knocked { .. } => "knocked",
            Event::Iced { .. } => "iced",
            Event::Fish { .. } => "fish",
            Event::Refused { .. } => "refused",
            Event::Cleared { .. } => "cleared",
            Event::Dawn { .. } => "dawn",
            Event::Joined { .. } => "joined",
            Event::Traded { .. } => "traded",
            Event::Gift => "gift",
            Event::Found { .. } => "traded",
            Event::MatchOver { won: true } => "gift",
            Event::MatchOver { won: false } => "landmark",
            Event::Town { bell: true, .. } => "ship_bell",
            Event::Town { bell: false, .. } => "landmark",
            Event::Sold { .. } | Event::Restocked { .. } => "coins",
            Event::SetDown { .. } | Event::HandedIn { .. } => "coins",
            Event::Boarded { .. } | Event::Friends { .. } => "joined",
            Event::Grew { .. } | Event::Recipe { .. } | Event::Paired { .. } => "traded",
            Event::Cooked { .. } => "supper",
            Event::Loaded { .. } => "delivered",
            Event::Egg { .. } => "picked",
            Event::Bought => "bought",
            Event::Fireworks => "gift",
            Event::Toll { paid: true } => "coins",
            Event::Toll { paid: false } => return None,
            Event::Landmark { .. } => "landmark",
            Event::LockOpened { .. } | Event::FerryCrossed { .. } => "lock",
            Event::Festival | Event::Milestone { .. } | Event::Wedding | Event::Birthday => "gift",
            Event::Picked {
                growth: shore::Growth::Timber,
                ..
            } => "chop",
            Event::Picked { .. } => "picked",
            Event::Moored { tied: true, .. } => "moored",
            Event::Moored { tied: false, .. } => "anchor_up",
            Event::Thunder { near: true } => "thunder_near",
            Event::Thunder { near: false } => "thunder_far",
            Event::Steamer { .. } => "whistle",
            Event::Dog => "joined",
            Event::Gull { .. } => "gull",
            Event::Anchor { down: true } => "anchor_down",
            Event::Anchor { down: false } => "anchor_up",
            Event::Slept => "dawn",
            Event::Cast => "cast",
            Event::Plop { .. } => "plop",
            Event::Bite { .. } => "bite",
            Event::Run { .. } => "reel_run",
            Event::Snapped => "snapped",
            Event::Caught { new: true, .. } => "caught_new",
            // The crew's own catch already flaps on the boards as `Fish`.
            Event::Caught { by_rod: false, .. } => return None,
            Event::Caught { .. } => "fish",
            Event::Mile { .. }
            | Event::Repaired { .. }
            | Event::Harvested { .. }
            | Event::Chore { .. }
            | Event::Pastime { .. }
            | Event::Read { .. }
            | Event::Tale { .. }
            | Event::Tune { .. } => return None,
            Event::Post { .. } => "picked",
            Event::Cat { .. } | Event::Wished { .. } => "joined",
        })
    }

    fn sound_at(event: &Event) -> Option<(f32, f32)> {
        match *event {
            Event::Knocked { x, y, .. }
            | Event::Iced { x, y }
            | Event::Landed { x, y, .. }
            | Event::Picked { x, y, .. }
            | Event::Moored { x, y, .. }
            | Event::Loaded { x, y }
            | Event::Egg { x, y }
            | Event::Cat { x, y }
            | Event::Paired { x, y }
            | Event::Steamer { x, y }
            | Event::Plop { x, y }
            | Event::Bite { x, y }
            | Event::Run { x, y }
            | Event::Gull { x, y }
            | Event::Delivered { x, y }
            | Event::Rubbed { x, y, .. }
            | Event::Hammered { x, y } => Some((x, y)),
            _ => None,
        }
    }

    fn ear(&self, _seat: u32) -> Option<(f32, f32)> {
        Some((self.camera.x + VIEW_W * 0.5, self.camera.y + 180.0))
    }

    fn voices(&self, _seat: u32, voices: &mut Voices) {
        voices.play("river").level(0.5);
        // Snow falls quietly: only a storm's wind is heard in winter.
        let winter = self.season() == weather::Season::Winter;
        let rain = match self.weather() {
            Weather::Rain if !winter => 0.5,
            Weather::Storm if winter => 0.4,
            Weather::Storm => 0.9,
            _ => 0.0,
        };
        if rain > 0.0 {
            voices.play("rain").level(rain);
        }
        // A tune by the lantern while the crew are gathered.
        if self
            .aboard()
            .any(|m| m.job == crew::Job::Gather && m.path.is_empty())
        {
            // Softly under a tale.
            let told = self.tales.telling.is_some();
            voices.play("fiddle").level(if told { 0.25 } else { 0.6 });
        }
    }

    fn saves(event: &Event) -> bool {
        matches!(
            event,
            Event::Dawn { .. }
                | Event::Landmark { .. }
                | Event::LockOpened { .. }
                | Event::FerryCrossed { .. }
        )
    }

    fn save(&self) -> Option<Save> {
        Some(Save::of(&save::Kept::of(self)))
    }

    fn summary(&self) -> Option<String> {
        let (day, _) = self.clock();
        Some(format!(
            "Mile {:.1}, crew {}, day {day}",
            self.mile(),
            self.crew.len()
        ))
    }

    fn load(seed: u64, tuning: Tuning, save: &Save) -> Result<Self, String> {
        let kept: save::Kept = save.read()?;
        let mut world = World::new(seed, tuning);
        kept.put_into(&mut world);
        Ok(world)
    }

    fn set_tuning(&mut self, tuning: Tuning) {
        self.river.base_half_width = tuning.river.base_half_width;
        self.river.meander = tuning.river.meander;
        self.tuning = tuning;
    }

    fn check_invariants(&self) -> Result<(), String> {
        self.lessons.check(lessons::LESSONS)?;
        if self.boat.hull_count() == 0 {
            return Err("the boat has no hull cells".into());
        }
        for c in &self.boat.cells {
            if !(0..boat::GRID_W).contains(&c.col)
                || !(0..boat::GRID_H).contains(&c.row)
                || c.floor >= boat::FLOORS
            {
                return Err(format!(
                    "boat cell {},{} on floor {} is off the grid",
                    c.col, c.row, c.floor
                ));
            }
            if c.floor > 0 && !self.boat.has(c.floor - 1, c.col, c.row) {
                return Err(format!(
                    "boat cell {},{} on floor {} has nothing under it",
                    c.col, c.row, c.floor
                ));
            }
        }
        let caps = stores::caps(&self.boat);
        for g in Good::ALL {
            if self.stores.get(g) > caps.get(g) {
                return Err(format!(
                    "{} is {} over its cap of {}",
                    g.name(),
                    self.stores.get(g),
                    caps.get(g)
                ));
            }
        }
        if !self.boat.connected(0) {
            return Err("the hull is in two pieces".into());
        }
        fares::check(self)?;
        let larder: u32 = self.kitchen.larder.iter().sum();
        // An old save, or a new game, is only counted at its first step.
        if larder != self.stores.food && self.kitchen != cooking::Kitchen::default() {
            return Err(format!(
                "the larder holds {larder} and the stores {} food",
                self.stores.food
            ));
        }
        Ok(())
    }

    fn goals(&self, goals: &mut Goals) {
        goals.reach("mile_1", self.miles >= 1);
        goals.reach("mile_3", self.miles >= 3);
        self.lessons.goals(lessons::LESSONS, goals);
    }
}

/// The button that opens the voyage log, over the anchor button.
pub fn journal_rect() -> Rect {
    let a = anchor_rect();
    Rect::new(a.x, a.y - a.h - 3.0, a.w, a.h)
}

/// The button that casts and reels the rod, over the book's.
pub fn rod_rect() -> Rect {
    let a = journal_rect();
    Rect::new(a.x, a.y - a.h - 3.0, a.w, a.h)
}

/// The button that sleeps the night through at anchor, over the rod's.
pub fn sleep_rect() -> Rect {
    let a = rod_rect();
    Rect::new(a.x, a.y - a.h - 3.0, a.w, a.h)
}

/// Sleeps the night through, at anchor.
pub const SLEEP: Act = Act::of(World::ACTIONS, "sleep");

/// How long the screen takes to come out of the dark after a night slept.
pub const WAKE_STEPS: u32 = 90;

/// The button that drops and weighs the anchor, over the build button.
pub fn anchor_rect() -> Rect {
    let b = build::button_rect();
    Rect::new(b.x, b.y - b.h - 3.0, b.w, b.h)
}
