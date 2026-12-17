//! House Boat: a houseboat that only drifts downstream. See docs/design.md.
//!
//! `World` holds the whole state; each system is a module with its own step and
//! draw, called in a fixed order from `step` and `draw` here.

pub mod boat;
pub mod boat_draw;
pub mod build;
pub mod colors;
pub mod crew;
pub mod draw;
pub mod flotsam;
pub mod river;
pub mod scenarios;
pub mod stores;
pub mod weather;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use boat::{Boat, BoatTuning, Knock, Room};
use build::{BuildMode, BuildTuning, Refusal, Tool};
use crew::{CrewTuning, Deed, Member};
use flotsam::{Flotsam, FlotsamTuning, Kind};
use weather::Weather;
use stores::{Good, Stores};
use river::River;

/// The canvas: 640 by 360, shown ×2 in a 1280 by 720 window.
pub const VIEW_W: f32 = 640.0;
pub const VIEW_H: f32 = 360.0;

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
    /// Weather to hold all day, for testing and screenshots: clear, cloudy, rain,
    /// storm or fog. Empty lets each day pick its own.
    #[serde(default)]
    pub weather: String,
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
    /// The hull hit a bank or a rock and a cell sprang a leak.
    Knocked { col: i32, row: i32, rock: bool, x: f32, y: f32 },
    /// The boat passed a mile.
    Mile { mile: u32 },
    /// A hook was thrown at a floating thing.
    Hooked { item: u32 },
    /// A floating thing came aboard.
    Landed { kind: Kind, wood: u32, scrap: u32, cloth: u32, food: u32, water: u32, x: f32, y: f32 },
    /// A crew member caught a fish.
    Fish { who: u32 },
    /// A crew member fixed a point of leak.
    Repaired { who: u32 },
    /// A crew member picked a planter.
    Harvested { who: u32 },
    /// A new crew member came aboard.
    Joined { who: u32 },
    /// A new day began, with its weather.
    Dawn { day: u32, weather: Weather },
    /// A piece was built, by the player or by the crew's own plan.
    Built { tool: Tool, floor: u8, col: i32, row: i32, by_crew: bool },
    /// A build was refused.
    Refused { reason: Refusal },
    /// A room was cleared back to deck.
    Cleared { floor: u8, col: i32, row: i32 },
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
    /// Steps until the crew's next build of their own.
    pub plan_wait: u32,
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
            let want = self.flotsam.wanted_ahead(&self.boat, &self.stores, &caps);
            boat::autopilot(&self.boat, &self.river, 220.0, want)
        } else {
            0.0
        }
    }

    /// Whether the autopilot has the helm.
    pub fn helm_is_auto(&self) -> bool {
        self.build.open || self.idle >= self.tuning.camera.idle_helm
    }

    /// Whether the crew build by their plan now: the boat is left to itself.
    pub fn crew_builds(&self) -> bool {
        self.tuning.build.auto && !self.build.open && self.idle >= self.tuning.camera.idle_helm
    }

    fn try_build(&mut self, tool: Tool, floor: u8, col: i32, row: i32, by_crew: bool, events: &mut Vec<Event>) -> bool {
        match build::can_build(&self.boat, &self.river, &self.stores, tool, floor, col, row) {
            Ok(()) => {
                build::build(&mut self.boat, &mut self.stores, tool, floor, col, row);
                events.push(Event::Built { tool, floor, col, row, by_crew });
                true
            }
            Err(reason) => {
                if !by_crew {
                    self.build.refused = Some((reason, 120));
                    events.push(Event::Refused { reason });
                }
                false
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
        let on_button = at.is_some_and(|p| build::button_rect().contains(p));
        if pressed.start || (pressed.mouse_left && on_button) {
            self.build.open = !self.build.open;
            self.build.refused = None;
            if self.build.open {
                let (c0, r0, c1, r1) = self.boat.hull_cells_box();
                self.build.cursor = ((c0 + c1) / 2, (r0 + r1) / 2);
            }
            return;
        }
        if !self.build.open {
            if self.crew_builds() {
                if self.plan_wait > 0 {
                    self.plan_wait -= 1;
                } else {
                    self.plan_wait = self.tuning.build.auto_every;
                    if let Some((tool, f, col, row)) = build::next_by_plan(&self.boat, &self.river, &self.stores) {
                        self.try_build(tool, f, col, row, true, events);
                    }
                }
            }
            return;
        }
        let digits = pressed.digits();
        for (n, &down) in digits.iter().enumerate() {
            if down {
                self.build.tool = if n == 0 { 9 } else { n - 1 };
            }
        }
        if input.wheel != 0 {
            let len = build::BAR.len() as i32;
            self.build.tool = (self.build.tool as i32 + input.wheel.signum()).rem_euclid(len) as usize;
        }
        if pressed.b {
            let floors = (self.boat.top_floor() + 2).min(boat::FLOORS);
            self.build.floor = (self.build.floor + 1) % floors;
        }
        let (mut col, mut row) = self.build.cursor;
        if pressed.left {
            col -= 1;
        }
        if pressed.right {
            col += 1;
        }
        if pressed.up {
            row -= 1;
        }
        if pressed.down {
            row += 1;
        }
        let on_bar = at.is_some_and(|p| p.y >= build::BAR_Y);
        if let Some(p) = at
            && !on_bar
            && input.pointer != self.prev_input.pointer
        {
            let world = p + self.camera + vec2(0.0, boat_draw::lift(self.build.floor));
            (col, row) = self.boat.grid_at(world);
        }
        self.build.cursor = (col.clamp(0, boat::GRID_W - 1), row.clamp(0, boat::GRID_H - 1));
        if pressed.mouse_left && on_bar {
            if let Some(p) = at
                && let Some(i) = (0..build::BAR.len()).find(|&i| build::slot_rect(i).contains(p))
            {
                self.build.tool = i;
            }
            return;
        }
        let (col, row) = self.build.cursor;
        if pressed.a || pressed.mouse_left {
            self.try_build(self.build.tool(), self.build.floor, col, row, false, events);
        }
        if pressed.mouse_right {
            let caps = stores::caps(&self.boat);
            match build::clear(&mut self.boat, &mut self.stores, &caps, self.build.floor, col, row) {
                Ok(_) => events.push(Event::Cleared { floor: self.build.floor, col, row }),
                Err(reason) => {
                    self.build.refused = Some((reason, 120));
                    events.push(Event::Refused { reason });
                }
            }
        }
    }

    fn step_camera(&mut self) {
        let c = self.boat.center();
        let ahead = self.river.center(c.x + 260.0);
        let aim = c.y * 0.65 + ahead * 0.35 - VIEW_H * 0.5;
        self.camera_y += (aim - self.camera_y) * self.tuning.camera.follow;
        self.camera = vec2((c.x - self.tuning.camera.boat_at).floor(), self.camera_y.floor());
    }

    /// How many hooks can be out at once: one, and one more per fishing spot.
    pub fn max_hooks(&self) -> usize {
        1 + self.boat.count(Room::Fishing)
    }

    /// The pointer in world pixels, if it is over the canvas.
    pub fn pointer(input: &Input, camera: Vec2) -> Option<Vec2> {
        input.pointer.map(|(x, y)| vec2(x as f32, y as f32) + camera)
    }

    /// How far a hook reaches: further with a lookout to spot from.
    pub fn reach(&self) -> f32 {
        let lookouts = self.boat.count(Room::Lookout).min(2) as f32;
        self.tuning.flotsam.reach * (1.0 + 0.4 * lookouts)
    }

    fn step_flotsam(&mut self, input: &Input, pressed: &Input, events: &mut Vec<Event>) {
        let mut t = self.tuning.flotsam.clone();
        t.reach = self.reach();
        let t = &t;
        self.flotsam.spawn(&mut self.rng, &self.river, self.camera.x, VIEW_W, t);
        self.flotsam.drift(&self.river, self.tuning.river.current, t);
        let caps = stores::caps(&self.boat);
        let max_hooks = self.max_hooks();
        if pressed.mouse_left
            && !self.build.open
            && let Some(at) = World::pointer(input, self.camera)
            && let Some(item) = self.flotsam.throw_at(&self.boat, at, max_hooks, t)
        {
            events.push(Event::Hooked { item });
        }
        if self.helm_is_auto() {
            self.flotsam.auto_throw(&self.boat, &self.stores, &caps, max_hooks, t);
        }
        for l in self.flotsam.haul(&self.boat, &mut self.stores, &caps, t) {
            let g = l.got;
            events.push(Event::Landed {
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
        self.crew.push(crew::new_member(id, name, look, &self.boat));
        id
    }

    /// How many crew the boat has room for: one more than its beds.
    pub fn crew_room(&self) -> usize {
        self.boat.count(Room::Bed) + 1
    }

    pub fn say(&mut self, text: impl Into<String>) {
        self.log.push(LogLine { tick: self.tick, text: text.into() });
        if self.log.len() > 6 {
            self.log.remove(0);
        }
    }

    pub fn member(&self, id: u32) -> Option<&Member> {
        self.crew.iter().find(|m| m.id == id)
    }

    pub fn weather(&self) -> Weather {
        Weather::ALL
            .into_iter()
            .find(|k| k.name() == self.tuning.day.weather)
            .unwrap_or_else(|| weather::of_day(self.river.seed, self.clock().0))
    }

    pub fn night(&self) -> bool {
        weather::is_night(self.clock().1)
    }

    fn step_living(&mut self, events: &mut Vec<Event>) {
        let (day, _) = self.clock();
        if day != self.day {
            self.day = day;
            let w = self.weather();
            events.push(Event::Dawn { day, weather: w });
            let line = match w {
                Weather::Clear => format!("Day {day}: a clear morning."),
                Weather::Cloudy => format!("Day {day}: grey skies."),
                Weather::Rain => format!("Day {day}: rain. The barrels will fill."),
                Weather::Storm => format!("Day {day}: a storm is coming in."),
                Weather::Fog => format!("Day {day}: thick fog on the water."),
            };
            self.say(line);
        }
        let weather = self.weather();
        let t = &self.tuning.day;
        // Planters grow, faster up in the sun.
        for c in &mut self.boat.cells {
            if c.room == Room::Planter && c.fill < crew::GROWN {
                let sun = if c.floor > 0 { 2 } else { 1 };
                let rain = if weather.wet() { 1 } else { 0 };
                let per = crew::GROWN as f32 / t.grow_steps.max(1) as f32;
                c.fill = (c.fill + ((sun + rain) as f32 * per).ceil() as u32).min(crew::GROWN);
            }
        }
        // Rain fills the barrels.
        if weather.wet() && self.tick.is_multiple_of(u64::from(t.rain_every.max(1))) {
            let caps = stores::caps(&self.boat);
            let barrels = self.boat.count(Room::Barrel) as u32;
            self.stores.add(Good::Water, barrels, &caps);
        }
        // A storm knocks the hull now and then.
        if weather == Weather::Storm && self.tick.is_multiple_of(u64::from(t.storm_every.max(1))) {
            let hull: Vec<(i32, i32)> = self.boat.hull().map(|c| (c.col, c.row)).collect();
            if !hull.is_empty() {
                let (c, r) = hull[self.rng.index(hull.len())];
                if let Some(cell) = self.boat.cell_mut(0, c, r) {
                    cell.leak = (cell.leak + 1).min(3);
                }
                self.say("A wave slaps the hull. A leak!");
            }
        }
        // The crew.
        let caps = stores::caps(&self.boat);
        let night = self.night();
        let mut said: Vec<String> = Vec::new();
        for i in 0..self.crew.len() {
            let others: Vec<Member> = self.crew.iter().filter(|o| o.id != self.crew[i].id).cloned().collect();
            let mut ship = crew::Ship {
                boat: &mut self.boat,
                stores: &mut self.stores,
                caps,
                night,
                rng: &mut self.rng,
                day_len: self.tuning.day.length,
                tick: self.tick,
            };
            let m = &mut self.crew[i];
            let who = m.id;
            let name = m.name();
            match crew::step(m, &others, &mut ship, &self.tuning.crew) {
                Some(Deed::Fished) => {
                    events.push(Event::Fish { who });
                    let at = m.world(&self.boat) + vec2(10.0, 6.0);
                    self.flotsam.popups.push(flotsam::Popup { pos: at, good: Good::Food, amount: 1, age: 0 });
                }
                Some(Deed::Repaired) => {
                    events.push(Event::Repaired { who });
                    said.push(format!("{name} patched a leak."));
                }
                Some(Deed::Harvested) => {
                    events.push(Event::Harvested { who });
                    said.push(format!("{name} picked the planter."));
                }
                Some(Deed::WentToBed) if night => said.push(format!("{name} turned in for the night.")),
                Some(Deed::Hungry) => said.push(format!("{name} is hungry and thirsty.")),
                _ => {}
            }
        }
        for line in said {
            self.say(line);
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
        if self.build.open { self.build.floor } else { self.boat.top_floor() }
    }

    /// Whether the stove has a fire in it.
    pub fn stove_lit(&self) -> bool {
        let (_, hour) = self.clock();
        let mealtime = (6.5..8.5).contains(&hour) || (17.5..20.5).contains(&hour);
        mealtime || self.night() || self.crew.iter().any(|m| m.job == crew::Job::Eat)
    }

    /// The mile the boat is at, with its fraction.
    pub fn mile(&self) -> f32 {
        River::mile(self.boat.center().x)
    }
}

impl Game for World {
    const NAME: &'static str = "house_boat";
    const TITLE: &'static str = "House Boat";
    const CANVAS_SIZE: (u32, u32) = (640, 360);
    const POINTER: bool = true;
    const KEYS: bool = true;

    const ASSETS: &'static [AssetFile<'static>] =
        &[AssetFile { name: "palette.txt", bytes: include_bytes!("../assets/palette.txt") }];

    type Tuning = Tuning;
    type Event = Event;
    type Frame = DrawList;

    fn new(seed: u64, tuning: Tuning) -> Self {
        let mut rng = Rng::new(seed);
        let river = River::new(rng.u32(), tuning.river.base_half_width, tuning.river.meander);
        let boat = Boat::starter(vec2(120.0 - 6.0 * boat::CELL, river.center(150.0) - 4.5 * boat::CELL));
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
            miles: 0,
            prev_input: Input::NONE,
            flotsam: Flotsam::new(0.0),
            stores: stores::START,
            crew: Vec::new(),
            next_crew: 0,
            log: Vec::new(),
            day: 1,
            build: BuildMode::new(),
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
        self.tick += 1;
        let pressed = input.newly_pressed(&self.prev_input);
        let touched = input.axis_y() != 0.0
            || input.axis_x() != 0.0
            || pressed.a
            || pressed.b
            || pressed.start
            || pressed.mouse_left
            || pressed.mouse_right;
        self.idle = if touched { 0 } else { self.idle.saturating_add(1) };

        let steer = self.steer(input);
        let knock = boat::drift(&mut self.boat, &self.river, steer, self.tuning.river.current, &self.tuning.boat);
        if let Knock::Hit { col, row, rock } = knock
            && let Some((c, r)) = boat::nearest_hull_cell(&self.boat, col, row)
        {
            if let Some(cell) = self.boat.cell_mut(0, c, r) {
                cell.leak = (cell.leak + 1).min(3);
            }
            let at = self.boat.cell_rect(c, r).center();
            events.push(Event::Knocked { col: c, row: r, rock, x: at.x, y: at.y });
        }
        self.step_build(input, &pressed, events);
        self.step_flotsam(input, &pressed, events);
        self.step_living(events);
        for m in &mut self.crew {
            crew::settle(m, &self.boat);
        }
        let mile = self.mile().floor() as u32;
        if mile > self.miles {
            self.miles = mile;
            events.push(Event::Mile { mile });
        }
        self.step_camera();
        self.prev_input = *input;
    }

    fn draw(&self, d: &mut DrawList) {
        draw::world(self, d);
        draw::hud(self, d);
    }

    fn set_tuning(&mut self, tuning: Tuning) {
        self.river.base_half_width = tuning.river.base_half_width;
        self.river.meander = tuning.river.meander;
        self.tuning = tuning;
    }

    fn check_invariants(&self) -> Result<(), String> {
        if self.boat.hull_count() == 0 {
            return Err("the boat has no hull cells".into());
        }
        for c in &self.boat.cells {
            if !(0..boat::GRID_W).contains(&c.col) || !(0..boat::GRID_H).contains(&c.row) || c.floor >= boat::FLOORS {
                return Err(format!("boat cell {},{} on floor {} is off the grid", c.col, c.row, c.floor));
            }
            if c.floor > 0 && !self.boat.has(c.floor - 1, c.col, c.row) {
                return Err(format!("boat cell {},{} on floor {} has nothing under it", c.col, c.row, c.floor));
            }
        }
        let caps = stores::caps(&self.boat);
        for g in Good::ALL {
            if self.stores.get(g) > caps.get(g) {
                return Err(format!("{} is {} over its cap of {}", g.name(), self.stores.get(g), caps.get(g)));
            }
        }
        if !self.boat.connected(0) {
            return Err("the hull is in two pieces".into());
        }
        Ok(())
    }

    fn goals(&self, goals: &mut Goals) {
        goals.reach("mile_1", self.miles >= 1);
        goals.reach("mile_3", self.miles >= 3);
    }
}
