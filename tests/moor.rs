//! Stops at the bank: {b} ties the boat up beside berries, trees or reeds, the
//! crew cross a plank to pick, chop or cut and carry it back, and the boat
//! holds still until all are aboard; left alone, the helm does it by itself.
use engine::prelude::*;
use house_boat::crew::{Job, Trip};
use house_boat::shore::Growth;
use house_boat::{Event, Tuning, World, moor};

fn idle(w: &mut World, events: &mut Vec<Event>) {
    w.step(&Input::default(), events);
}

fn press_b(w: &mut World, events: &mut Vec<Event>) {
    w.step(
        &Input {
            b: true,
            ..Input::default()
        },
        events,
    );
    w.step(&Input::default(), events);
}

/// Drifts on, with the helm kept from tying up by itself, until a patch is
/// beside the hull.
fn drift_to_a_patch(w: &mut World, events: &mut Vec<Event>) {
    for _ in 0..200_000 {
        w.moor_wait = 1000;
        if moor::spot(w).is_some() {
            return;
        }
        idle(w, events);
    }
    panic!("no patch came within reach");
}

#[test]
fn b_ties_up_beside_a_patch_and_calls_everyone_back() {
    let mut w = World::new(1, Tuning::default());
    let mut events = Vec::new();
    drift_to_a_patch(&mut w, &mut events);
    let mut d = DrawList::default();
    w.draw(&mut d);
    assert!(
        d.tagged("hud")
            .any(|c| matches!(&c.op, Op::Text { text, .. } if text.starts_with("MOOR"))),
        "the anchor button offers to moor"
    );
    let anchor = w.anchor;
    press_b(&mut w, &mut events);
    let m = w.moor.expect("tied up");
    assert!(!m.auto);
    assert_eq!(w.stops, 1);
    assert_eq!(w.anchor, anchor, "the anchor stayed as it was");
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Moored { tied: true, .. }))
    );
    let held = w.boat.pos;
    // Someone crosses the plank and gets to work.
    let mut ashore = false;
    let mut working = false;
    for _ in 0..3000 {
        idle(&mut w, &mut events);
        assert_eq!(w.boat.pos, held, "the boat holds still, tied up");
        ashore |= w.crew.iter().any(|c| c.land.is_some());
        working |= w.crew.iter().any(|c| c.trip == Trip::Work);
        if working {
            break;
        }
    }
    assert!(ashore && working, "nobody went ashore to work");
    let mut d = DrawList::default();
    w.draw(&mut d);
    assert!(d.tagged("plank").count() > 0, "a plank to the bank");
    assert!(
        d.tagged("stop_bar").count() > 0,
        "a bar of how far along the stop is"
    );
    assert!(
        d.tagged("hud")
            .any(|c| matches!(&c.op, Op::Text { text, .. } if text.starts_with("LEAVE"))),
        "the button now calls them back"
    );
    // {b} again: everyone back aboard, then the boat casts off.
    press_b(&mut w, &mut events);
    assert!(w.moor.is_some_and(|m| m.leaving));
    for _ in 0..3000 {
        idle(&mut w, &mut events);
        if w.moor.is_none() {
            break;
        }
        assert_eq!(w.boat.pos, held, "the boat holds until all are aboard");
    }
    assert!(w.moor.is_none(), "the boat cast off");
    assert!(
        w.crew
            .iter()
            .all(|c| c.land.is_none() && c.job != Job::Ashore)
    );
    assert!(w.shore.is_picked(m.slot), "a patch is left picked");
    for _ in 0..120 {
        idle(&mut w, &mut events);
    }
    assert!(w.boat.pos.x > held.x, "the river carries the boat on");
}

#[test]
fn a_stop_picks_a_patch_clean_and_brings_it_all_aboard() {
    let mut w = World::new(2, Tuning::default());
    let mut events = Vec::new();
    drift_to_a_patch(&mut w, &mut events);
    // Room for all of it.
    w.stores = house_boat::stores::Stores::new(0, 0, 0, 0, 8);
    press_b(&mut w, &mut events);
    let m = w.moor.expect("tied up");
    let good = m.growth.good();
    let before = w.stores.get(good);
    let mut picked = 0;
    for _ in 0..20_000 {
        idle(&mut w, &mut events);
        picked += events
            .iter()
            .filter(|e| matches!(e, Event::Picked { .. }))
            .count() as u32;
        events.clear();
        if w.moor.is_none() {
            break;
        }
    }
    assert!(w.moor.is_none(), "the stop ended");
    assert_eq!(picked, m.total, "every last one picked");
    assert!(
        w.stores.get(good) >= before + m.total.min(8),
        "{} came aboard: {} then {}",
        good.name(),
        before,
        w.stores.get(good)
    );
}

#[test]
fn left_alone_the_helm_stops_at_the_bank_for_what_is_short() {
    // A line of pieces marked out wants more wood than the stores hold.
    let mut w = World::new(
        1,
        Tuning {
            start: "queued".into(),
            ..Tuning::default()
        },
    );
    let mut events = Vec::new();
    let mut slots = Vec::new();
    let mut picked = [0u32; 3];
    for _ in 0..54_000u32 {
        idle(&mut w, &mut events);
        for e in &events {
            match e {
                Event::Moored { tied: true, .. } => {
                    let m = w.moor.expect("tied up");
                    assert!(m.auto);
                    if m.town.is_none() {
                        slots.push(m.slot);
                    }
                }
                Event::Picked { growth, .. } => {
                    picked[match growth {
                        Growth::Berries => 0,
                        Growth::Reeds => 1,
                        Growth::Timber => 2,
                    }] += 1
                }
                _ => {}
            }
        }
        events.clear();
        w.check_invariants().unwrap();
    }
    println!("{} stops, picked {picked:?}", slots.len());
    assert!(slots.len() >= 5, "only {} stops in 15 minutes", slots.len());
    let mut sorted = slots.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), slots.len(), "a patch was stopped at twice");
    assert!(picked[2] > 0, "no trees chopped");
}

#[test]
fn a_save_with_crew_ashore_loads_and_they_come_back() {
    let tuning = Tuning::default();
    let mut w = World::new(3, tuning.clone());
    let mut events = Vec::new();
    drift_to_a_patch(&mut w, &mut events);
    press_b(&mut w, &mut events);
    for _ in 0..3000 {
        idle(&mut w, &mut events);
        if w.crew.iter().any(|c| c.trip == Trip::Work) {
            break;
        }
    }
    assert!(w.crew.iter().any(|c| c.land.is_some()));
    let save = w.save().expect("a save");
    let mut loaded = World::load(3, tuning, &save).expect("it loads");
    assert_eq!(loaded.moor, w.moor, "the stop is kept");
    assert!(
        loaded.crew.iter().any(|c| c.land.is_some()),
        "and who is ashore"
    );
    for _ in 0..20_000 {
        loaded.step(&Input::default(), &mut events);
        loaded.check_invariants().unwrap();
        if loaded.moor.is_none() {
            break;
        }
    }
    assert!(loaded.moor.is_none());
    assert!(loaded.crew.iter().all(|c| c.land.is_none()));
}

#[test]
fn the_helm_waits_by_night_and_never_ties_up_twice_in_a_row_at_once() {
    let mut w = World::new(4, Tuning::default());
    let mut events = Vec::new();
    let mut last_off = None;
    let mut at_town = false;
    for i in 0..60_000u64 {
        idle(&mut w, &mut events);
        for e in &events {
            if let Event::Moored { tied, .. } = e {
                let (_, hour) = w.clock();
                // A town's quay is a stop of its own, kept by the town's hours.
                if *tied {
                    at_town = w.moor.is_some_and(|m| m.town.is_some());
                }
                if at_town {
                    if *tied {
                        assert!((6.0..20.0).contains(&hour), "tied up in town at {hour}");
                    }
                    continue;
                }
                if *tied {
                    assert!((6.0..20.0).contains(&hour), "tied up by itself at {hour}");
                    if let Some(off) = last_off {
                        assert!(
                            i - off >= u64::from(moor::AUTO_WAIT),
                            "tied up again at once"
                        );
                    }
                } else {
                    last_off = Some(i);
                }
            }
        }
        events.clear();
    }
}
