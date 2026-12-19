//! The first trip's lesson: hook something, open build mode, build a bed, then
//! leave the boat to itself; and the first stop at the bank. Their line shows
//! under the stores row.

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
    if w.build.tool() == Tool::Room(Room::Bed) {
        return None;
    }
    Some(Marker::Around(on_screen(w, build::slot_rect(i))))
}

/// A bed aboard, or one marked out for the crew to build.
fn has_bed(w: &World) -> bool {
    w.boat.count(Room::Bed) > 0 || w.plans.iter().any(|p| p.tool == Tool::Room(Room::Bed))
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
            "Pick the bed, then tap or click deck to mark it out",
            has_bed,
        )
        .marker(bed_slot),
        Step::new(
            "first_leave_it",
            "Now leave it be: the crew steer, fish and build",
            |w| has_bed(w) && !w.build.open && w.idle >= w.tuning.camera.idle_helm,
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

pub const LESSONS: &[Lesson<World>] = &[FIRST_TRIP, FIRST_STOP];

/// The bar the lesson's line shows in, under the stores row.
pub const BAR: HintBar = HintBar::new(Rect::new(0.0, 24.0, crate::VIEW_W, 11.0));

pub const STYLE: MarkerStyle = MarkerStyle::DEFAULT;
