//! The boat drawn steady while it drifts: the camera keeps it at one place on
//! the screen, and all that is drawn on it (the deck, the outlines of pieces
//! marked out, the crew) keeps its place on the deck, never a pixel back and
//! forth.

use engine::prelude::*;
use house_boat::boat::Room;
use house_boat::build::{BAR, Tool};
use house_boat::{Tuning, World};

/// Where the engine puts a world x on the screen: both rounded, as rule 21.
fn screen_x(x: f32, camera: Vec2) -> i64 {
    (x + 0.5).floor() as i64 - (camera.x + 0.5).floor() as i64
}

/// The screen x of the first rect of `tag`, if one is drawn.
fn first_x(d: &DrawList, tag: &str, id: Option<u32>, camera: Vec2) -> Option<i64> {
    d.tagged(tag)
        .filter(|c| id.is_none_or(|id| c.tag.is_some_and(|t| t.id == id)))
        .find_map(|c| match c.op {
            Op::Rect { rect, .. } => Some(screen_x(rect.x, camera)),
            _ => None,
        })
}

#[test]
fn the_boat_and_what_is_on_it_hold_still_on_the_screen_as_it_drifts() {
    let mut t = Tuning {
        start: "homestead".into(),
        ..Tuning::default()
    };
    t.shore.auto = false;
    t.day.start_hour = 23.0;
    let mut w = World::new(2, t);
    w.step(&Input::default(), &mut Vec::new());
    // A piece marked out by hand, off the deck, so its outline shows.
    w.build.open = true;
    w.build.tool = BAR
        .iter()
        .position(|&t| t == Tool::Room(Room::Lantern))
        .unwrap();
    let at = w
        .boat
        .cells
        .iter()
        .find(|c| c.floor == 0 && c.room == Room::Deck)
        .map(|c| (c.col, c.row))
        .unwrap();
    w.build.cursor = at;
    let a = Input {
        a: true,
        ..Input::default()
    };
    w.step(&a, &mut Vec::new());
    w.step(&Input::default(), &mut Vec::new());
    assert_eq!(w.plans.len(), 1);
    let id = w.plans[0].id;
    // Build mode stays open, so nobody starts on it while it is watched.
    let mut first: Option<(i64, i64)> = None;
    let x0 = w.boat.pos.x;
    for _ in 0..600 {
        w.step(&Input::default(), &mut Vec::new());
        let mut d = DrawList::default();
        w.draw(&mut d);
        let rim = first_x(&d, "rim", None, w.camera).expect("no rim");
        let outline = first_x(&d, "plan_outline", Some(id), w.camera).expect("no outline");
        match first {
            None => first = Some((rim, outline - rim)),
            Some((r, o)) => {
                assert_eq!(rim, r, "the boat moved on the screen at step {}", w.tick);
                assert_eq!(
                    outline - rim,
                    o,
                    "the outline moved on the deck at step {}",
                    w.tick
                );
            }
        }
    }
    assert!(w.boat.pos.x > x0 + 5.0, "the boat did not drift");
}

#[test]
fn the_crew_asleep_keep_their_place_on_the_deck_as_it_drifts() {
    let mut t = Tuning {
        start: "homestead".into(),
        ..Tuning::default()
    };
    t.shore.auto = false;
    t.day.start_hour = 23.0;
    let mut w = World::new(2, t);
    for _ in 0..600 {
        w.step(&Input::default(), &mut Vec::new());
    }
    let mut seen: Vec<(u32, i64)> = Vec::new();
    let mut checked = 0;
    for _ in 0..600 {
        w.step(&Input::default(), &mut Vec::new());
        let mut d = DrawList::default();
        w.draw(&mut d);
        let rim = first_x(&d, "rim", None, w.camera).unwrap();
        for m in &w.crew {
            let asleep = m.job == house_boat::crew::Job::Sleep && m.path.is_empty();
            let Some(x) = first_x(&d, "crew", Some(m.id), w.camera).filter(|_| asleep) else {
                seen.retain(|s| s.0 != m.id);
                continue;
            };
            match seen.iter().find(|s| s.0 == m.id) {
                Some(&(_, o)) => {
                    assert_eq!(x - rim, o, "{} moved on the deck in their sleep", m.name());
                    checked += 1;
                }
                None => seen.push((m.id, x - rim)),
            }
        }
    }
    assert!(checked > 100, "nobody slept to be watched: {checked}");
}
