//! A long boat on auto comes through the rapids without grinding on rock after
//! rock: the helm finds a lane clear of every rock alongside and ahead.
use engine::prelude::*;
use house_boat::boat::{BoatCell, Room};
use house_boat::river::{REACH, ReachKind};
use house_boat::{Event, Tuning, World};

/// A boat of `cols` by `rows` hull cells, placed a reach before rapids.
fn long_boat_before_rapids(seed: u64, cols: i32, rows: i32) -> Option<World> {
    let mut t = Tuning::default();
    t.day.weather = "clear".into();
    let mut w = World::new(seed, t);
    let n = (4..200).find(|&n| w.river.reach_kind(n) == ReachKind::Rapids)?;
    w.boat
        .cells
        .retain(|c| c.floor == 0 && c.col < 6 + cols && c.row < 3 + rows);
    for col in 6..6 + cols {
        for row in 3..3 + rows {
            if !w.boat.has(0, col, row) {
                w.boat.cells.push(BoatCell {
                    floor: 0,
                    col,
                    row,
                    room: Room::Deck,
                    leak: 0,
                    fill: 0,
                });
            }
        }
    }
    w.boat.cells.retain(|c| c.floor == 0);
    let x = (n - 1) as f32 * REACH;
    let hull = w.boat.hull_rect();
    let y = w.river.center(x) - hull.h * 0.5;
    w.boat.pos += vec2(x - hull.x, y - hull.y);
    w.camera = vec2(x - 100.0, y - 180.0);
    Some(w)
}

/// The rock knocks over eight runs of rapids, the worst and the total.
fn knocks(cols: i32, rows: i32) -> (usize, usize) {
    let mut worst = 0;
    let mut total = 0;
    for seed in 1..=8 {
        let Some(mut w) = long_boat_before_rapids(seed, cols, rows) else {
            continue;
        };
        let end = w.boat.hull_rect().x + REACH * 3.0;
        let mut events = Vec::new();
        let mut knocks = 0;
        for _ in 0..12_000 {
            w.step(&Input::default(), &mut events);
            knocks += events
                .iter()
                .filter(|e| matches!(e, Event::Knocked { rock: true, .. }))
                .count();
            events.clear();
            if w.boat.hull_rect().x > end {
                break;
            }
        }
        println!("{cols}x{rows} seed {seed}: {knocks} rock knocks");
        worst = worst.max(knocks);
        total += knocks;
    }
    (worst, total)
}

#[test]
fn a_long_boat_threads_the_rapids() {
    let (worst, total) = knocks(14, 4);
    assert!(worst <= 4, "a run of rapids took {worst} knocks");
    assert!(total <= 10, "{total} knocks over eight runs of rapids");
}

#[test]
fn a_wide_boat_takes_one_knock_a_rock_at_most() {
    // Six rows is wider than the lane between the rocks: it bumps, but each
    // rock it grinds past knocks it once.
    let (worst, total) = knocks(14, 6);
    // Rapids come one or two reaches together, of five to eight rocks each.
    assert!(worst <= 16, "a run of rapids took {worst} knocks");
    assert!(total <= 50, "{total} knocks over eight runs of rapids");
}
