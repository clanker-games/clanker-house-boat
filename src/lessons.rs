//! The first trip's lesson: hook something, open build mode, build a bed, then
//! leave the boat to itself; and the first stop at the bank. And the first
//! time up a floor: stairs on the deck, up a floor, floor over the stairs.
//! Their lines show under the stores row.

use crate::World;
use crate::boat::Room;
use crate::build::{self, Tool};
use engine::prelude::*;

type Step = LessonStep<World>;

/// The nearest floating thing ahead that is not on a hook, in the world.
fn nearest_item(w: &World) -> Option<Marker> {
    let c = w.boat.center();
    w.flotsam
        .items
        .iter()
        .filter(|i| {
            !i.hooked && i.pos.x > c.x - 40.0 && i.pos.x < w.camera.x + crate::VIEW_W - 10.0
        })
        .min_by(|a, b| a.pos.distance(c).total_cmp(&b.pos.distance(c)))
        .map(|i| Marker::Over(i.pos - vec2(0.0, 6.0)))
}

/// A screen rect as a rect in the world, for a marker drawn with the camera on.
fn on_screen(w: &World, r: Rect) -> Rect {
    Rect::new(r.x + w.camera.x, r.y + w.camera.y, r.w, r.h)
}

fn bed_slot(w: &World) -> Option<Marker> {
    if !w.build.open {
        return Some(Marker::Around(on_screen(w, build::button_rect())));
    }
    let i = build::BAR
        .iter()
        .position(|&t| t == Tool::Room(Room::Bed))?;
    // Nor when what is picked is something the crew have asked for.
    let picked = w.build.tool();
    if picked == Tool::Room(Room::Bed) || crate::asks::for_tool(w, picked).is_some() {
        return None;
    }
    Some(Marker::Around(on_screen(w, build::slot_rect(i))))
}

/// A bed aboard, or any piece ever marked out for the crew to build, which
/// only the player does: who picks another first has learned as much.
fn marked_out(w: &World) -> bool {
    w.boat.count(Room::Bed) > 0 || w.plan_ids > 0
}

const FIRST_TRIP: Lesson<World> = Lesson::new(
    "first_trip",
    |w| w.tuning.start == "voyage" && w.miles == 0,
    &[
        Step::new(
            "first_hook",
            "Tap or click wood in the water to hook it",
            |w| w.thrown > 0,
        )
        .marker(nearest_item),
        Step::new("first_build_mode", "or BUILD opens build mode", |w| {
            w.build.open
        })
        .key(buttons::START)
        .marker(|w| Some(Marker::Around(on_screen(w, build::button_rect())))),
        Step::new(
            "first_bed",
            "Pick a piece, say the bed, then tap or click deck to mark it out",
            marked_out,
        )
        .marker(bed_slot),
        Step::new(
            "first_leave_it",
            "Now leave it be: the crew steer, fish and build it",
            |w| marked_out(w) && !w.build.open && w.idle >= w.tuning.camera.idle_helm,
        ),
    ],
);

/// The first time the boat drifts close beside something to gather on the bank.
const FIRST_STOP: Lesson<World> = Lesson::new(
    "first_stop",
    |w| w.tuning.start == "voyage" && w.stops == 0 && crate::moor::spot(w).is_some(),
    &[
        Step::new(
            "first_stop_tie_up",
            "by berries, trees or reeds on the bank to tie up",
            |w| w.stops > 0,
        )
        .key(buttons::B)
        .marker(|w| crate::moor::spot(w).map(|p| Marker::Over(p.pos - vec2(0.0, 8.0)))),
        Step::new(
            "first_stop_ashore",
            "The crew go ashore and bring it back; {b} calls them early",
            |w| w.stops > 0 && w.moor.is_none(),
        ),
    ],
);

/// How long the lesson of the guest bunk waits before it lets the boat be.
const BUNK_STEPS: u64 = 60 * 90;

/// The first time folk on a quay have no guest bunk to ride in, or were left
/// behind for want of one.
const FIRST_FARES: Lesson<World> = Lesson::new(
    "first_fares",
    |w| w.tuning.start == "voyage" && (w.fares.left_at > 0 || crate::fares::wants_bunk(w)),
    &[Step::new(
        "first_bunk",
        "Folk on the quays pay for a ride: mark out a GUEST BUNK",
        |w| {
            w.fares.no_riders
                || w.planned_boat().count(Room::Bunk) > 0
                || (w.fares.left_at > 0 && w.tick > w.fares.left_tick + BUNK_STEPS)
        },
    )
    .marker(|w| slot_of(w, Tool::Room(Room::Bunk)))],
);

/// A mile or so down, once the crew have cooked and got to know the work: what
/// is in the book. It goes by itself, for a boat that is only watched.
const FIRST_BOOK: Lesson<World> = Lesson::new(
    "first_book",
    |w| w.tuning.start == "voyage" && w.miles >= 3,
    &[
        Step::new(
            "first_book_open",
            "opens the book: the map, the crew, the dishes they know",
            |w| w.journal || w.miles >= 5,
        )
        .key(buttons::SHIFT)
        .marker(|w| Some(Marker::Around(on_screen(w, crate::journal_rect())))),
        Step::new(
            "first_book_turn",
            "{left} and {right} turn the pages; a tap on a name does too",
            |w| w.miles >= 5 || w.page != crate::BookPage::default(),
        ),
    ],
);

/// Anything above the deck, built or marked out.
fn upstairs(w: &World) -> bool {
    w.planned_boat().cells.iter().any(|c| c.floor > 0)
}

/// Stairs aboard or marked out.
fn has_stairs(w: &World) -> bool {
    w.planned_boat().count(Room::Stairs) > 0
}

/// The slot of `tool` on the bar, marked when another piece is picked.
fn slot_of(w: &World, tool: Tool) -> Option<Marker> {
    if !w.build.open {
        return Some(Marker::Around(on_screen(w, build::button_rect())));
    }
    if w.build.tool() == tool {
        return None;
    }
    let i = build::BAR.iter().position(|&t| t == tool)?;
    Some(Marker::Around(on_screen(w, build::slot_rect(i))))
}

fn stairs_slot(w: &World) -> Option<Marker> {
    if w.build.open && w.build.floor > 0 {
        return Some(Marker::Around(on_screen(w, build::floor_rect(0))));
    }
    slot_of(w, Tool::Room(Room::Stairs))
}

fn up_tab(w: &World) -> Option<Marker> {
    if !w.build.open {
        return Some(Marker::Around(on_screen(w, build::button_rect())));
    }
    Some(Marker::Around(on_screen(w, build::floor_rect(1))))
}

/// The stairs to lay the first floor over, once the floor tool is picked.
fn over_stairs(w: &World) -> Option<Marker> {
    if !w.build.open || w.build.floor == 0 {
        return up_tab(w);
    }
    if let Some(m) = slot_of(w, Tool::Hull) {
        return Some(m);
    }
    let b = w.planned_boat();
    let f = w.build.floor;
    let &(col, row) = build::ways_up(&b, f).first()?;
    let lift = crate::boat_draw::lift(f);
    Some(Marker::Over(
        b.cell_rect(col, row).center() - vec2(0.0, lift + 6.0),
    ))
}

const GOING_UP: Lesson<World> = Lesson::new(
    "going_up",
    // The first time the player looks up a floor, or picks the stairs, with
    // nothing above the deck yet.
    |w| {
        w.build.open
            && !upstairs(w)
            && (w.build.floor > 0 || w.build.tool() == Tool::Room(Room::Stairs))
    },
    &[
        Step::new(
            "up_stairs",
            "Going up: first pick STAIRS and mark them on the deck",
            has_stairs,
        )
        .marker(stairs_slot),
        Step::new("up_floor_tab", "or the FLOOR 1 tab goes up a floor", |w| {
            w.build.open && w.build.floor > 0 && has_stairs(w)
        })
        .key(buttons::B)
        .marker(up_tab),
        Step::new(
            "up_lay_floor",
            "Lay FLOOR over the stairs, then out from there",
            upstairs,
        )
        .marker(over_stairs),
        Step::new(
            "up_shut",
            "shuts build mode: the crew build the stairs, then the floor",
            |w| upstairs(w) && !w.build.open,
        )
        .key(buttons::START)
        .marker(|w| {
            w.build
                .open
                .then(|| Marker::Around(on_screen(w, build::done_rect())))
        }),
    ],
);

/// Going up comes first: it starts only when the player reaches for it.
pub const LESSONS: &[Lesson<World>] = &[GOING_UP, FIRST_TRIP, FIRST_STOP, FIRST_FARES, FIRST_BOOK];

/// The bar the lesson's line shows in, under the stores row.
pub const BAR: HintBar = HintBar::new(Rect::new(0.0, 24.0, crate::VIEW_W, 11.0));

pub const STYLE: MarkerStyle = MarkerStyle::DEFAULT;
