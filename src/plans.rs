//! Pieces marked out to build. A piece placed in build mode, or picked by the
//! crew's own plan, is an outline on the boat until the crew have carried its
//! cost from the crates and put it up, a few goods a trip.

use serde::{Deserialize, Serialize};

use crate::boat::Boat;
use crate::build::{self, BuildTuning, Refusal, Tool};
use crate::crew::{Member, Spot};
use crate::river::River;
use crate::stores::{Good, Stores};

/// The most pieces marked out at once: a long line of them for the crew to
/// work through while the boat is left alone, but not without end.
pub const MOST: usize = 40;

/// A piece marked out, waiting for its goods and the crew's work.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Plan {
    /// Its own number, from 1, for the crew who carry to it and work on it.
    pub id: u32,
    /// The hull or a room; never Remove.
    pub tool: Tool,
    pub floor: u8,
    pub col: i32,
    pub row: i32,
    /// What has been carried to it so far.
    pub brought: Stores,
    /// Steps of work put in once all its goods are there.
    pub work: u32,
    /// Steps of work it takes.
    pub need: u32,
    /// Whether the crew's own plan picked it, not the player.
    pub by_crew: bool,
    /// Steps since it was marked out.
    pub age: u32,
}

impl Plan {
    pub fn new(id: u32, tool: Tool, spot: Spot, by_crew: bool, t: &BuildTuning) -> Plan {
        Plan {
            id,
            tool,
            floor: spot.0,
            col: spot.1,
            row: spot.2,
            brought: Stores::default(),
            work: 0,
            need: t.work_steps + t.work_per_good * total(&tool.cost()),
            by_crew,
            age: 0,
        }
    }

    pub fn spot(&self) -> Spot {
        (self.floor, self.col, self.row)
    }

    /// What is still to be carried to it.
    pub fn owed(&self) -> Stores {
        minus(&self.tool.cost(), &self.brought)
    }

    /// Whether all its goods are there, so the work can start.
    pub fn all_there(&self) -> bool {
        total(&self.owed()) == 0
    }

    /// How far along it is, 0 to 1: the goods carried count for half, the work
    /// for the other half.
    pub fn progress(&self) -> f32 {
        let cost = total(&self.tool.cost()).max(1) as f32;
        let goods = total(&self.brought) as f32 / cost;
        let work = self.work as f32 / self.need.max(1) as f32;
        (goods * 0.5 + work.min(1.0) * 0.5).clamp(0.0, 1.0)
    }

    pub fn done(&self) -> bool {
        self.all_there() && self.work >= self.need
    }
}

/// The goods in `s`, all kinds together.
pub fn total(s: &Stores) -> u32 {
    Good::ALL.iter().map(|&g| s.get(g)).sum()
}

/// `a` less `b`, kind by kind, never below none.
pub fn minus(a: &Stores, b: &Stores) -> Stores {
    let mut out = Stores::default();
    for g in Good::ALL {
        *out.get_mut(g) = a.get(g).saturating_sub(b.get(g));
    }
    out
}

/// `a` and `b` together.
pub fn plus(a: &Stores, b: &Stores) -> Stores {
    let mut out = *a;
    for g in Good::ALL {
        *out.get_mut(g) += b.get(g);
    }
    out
}

/// Whether `tool` fits at the spot on `boat`, the banks aside: a piece marked
/// out near the bank waits for open water rather than being dropped.
fn fits(boat: &Boat, river: &River, tool: Tool, s: Spot) -> bool {
    match build::place_ok(boat, river, tool, s.0, s.1, s.2) {
        Ok(()) | Err(Refusal::OnLand) => true,
        Err(_) => false,
    }
}

/// The boat as it will be once every plan is up, in the order they were
/// marked out, and the indexes of the plans that no longer fit it.
pub fn planned(boat: &Boat, river: &River, plans: &[Plan]) -> (Boat, Vec<usize>) {
    let mut b = boat.clone();
    let mut bad = Vec::new();
    for (i, p) in plans.iter().enumerate() {
        if fits(&b, river, p.tool, p.spot()) {
            build::put(&mut b, p.tool, p.floor, p.col, p.row);
        } else {
            bad.push(i);
        }
    }
    (b, bad)
}

/// Whether a piece could be marked out there on the boat as planned, stores aside.
pub fn place_ok(
    boat: &Boat,
    river: &River,
    plans: &[Plan],
    tool: Tool,
    s: Spot,
) -> Result<(), Refusal> {
    let (b, _) = planned(boat, river, plans);
    build::place_ok(&b, river, tool, s.0, s.1, s.2)
}

/// The ids of the plans the crew can work on now: the piece fits the boat as
/// it stands, in open water, and nothing marked out earlier waits on the
/// same column and row (a stair before the floor over it).
pub fn ready(boat: &Boat, river: &River, plans: &[Plan]) -> Vec<u32> {
    let mut out = Vec::new();
    for (i, p) in plans.iter().enumerate() {
        let earlier = plans[..i].iter().any(|q| q.col == p.col && q.row == p.row);
        if !earlier && build::place_ok(boat, river, p.tool, p.floor, p.col, p.row).is_ok() {
            out.push(p.id);
        }
    }
    out
}

/// What the plans still need from the stores: what is owed to them, less what
/// the crew already carry to them.
pub fn committed(plans: &[Plan], crew: &[Member]) -> Stores {
    let owed = plans
        .iter()
        .fold(Stores::default(), |acc, p| plus(&acc, &p.owed()));
    let carried = crew
        .iter()
        .filter(|m| m.site != 0)
        .fold(Stores::default(), |acc, m| plus(&acc, &m.carry));
    minus(&owed, &carried)
}

/// Where someone stands to carry goods to a piece at `site` or work on it: on
/// the cell itself or within two of it on the same floor, reaching over the
/// rail or past a crate, or by it on the floor below (the stairs to a new floor).
pub fn access(site: Spot) -> impl Fn(Spot) -> bool {
    access_within(site, 2)
}

/// Where someone stands within `reach` cells of a piece at `site` on the same
/// floor, or by it on the floor below. A reach of 1 is right beside it.
pub fn access_within(site: Spot, reach: i32) -> impl Fn(Spot) -> bool {
    move |s: Spot| {
        let (f, c, r) = site;
        if s.0 == f {
            (s.1 - c).abs() <= reach && (s.2 - r).abs() <= reach
        } else {
            s.0 + 1 == f && (s.1 - c).abs() <= 1 && (s.2 - r).abs() <= 1
        }
    }
}

/// Whether anyone could stand to work on a piece at `site`: some open cell
/// of the boat is in reach of it.
pub fn reachable(boat: &Boat, site: Spot) -> bool {
    let near = access(site);
    boat.cells
        .iter()
        .any(|c| c.room.walkable() && near((c.floor, c.col, c.row)))
}

/// The ids of the pieces still waiting in line for goods the stores do not
/// hold yet: in the order marked out, each one takes what it is owed from
/// what the stores spare, and a piece that cannot be paid for in full waits.
pub fn waiting(plans: &[Plan], stores: &Stores, keep: &Stores) -> Vec<u32> {
    let mut pool = minus(stores, keep);
    let mut out = Vec::new();
    for p in plans {
        let owed = p.owed();
        if pool.has(&owed) {
            pool = minus(&pool, &owed);
        } else {
            out.push(p.id);
        }
    }
    out
}

/// What the stores keep back from the building whatever is marked out.
pub fn keep(t: &BuildTuning) -> Stores {
    Stores::new(t.keep_wood, 0, 0, 0, 0)
}
