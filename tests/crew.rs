//! The crew: they walk the deck and the stairs, keep themselves fed and
//! watered on a good boat, fix leaks, pick planters, and when there is
//! nothing to eat they slow down but nothing breaks.

use engine::prelude::*;
use house_boat::crew;
use house_boat::{Event, Tuning, World};

fn run(start: &str, steps: u32, seed: u64) -> (World, Vec<Event>) {
    let script = Script::parse_inline(&format!("wait:{steps}")).unwrap();
    let tuning = Tuning {
        start: start.into(),
        ..Tuning::default()
    };
    let run = Run::<World>::new(seed, tuning, script);
    let mut runner = run.runner();
    for i in 0..steps {
        runner.step();
        if i % 300 == 0 {
            runner.state().check_invariants().unwrap();
        }
    }
    let events = runner.events().iter().map(|e| e.event.clone()).collect();
    (runner.into_state(), events)
}

#[test]
fn a_walk_goes_up_the_stairs_to_the_floor_above() {
    let tuning = Tuning {
        start: "homestead".into(),
        ..Tuning::default()
    };
    let w = World::new(1, tuning);
    let path = crew::walk_to(&w.boat, (0, 7, 3), |s| s == (1, 8, 3)).expect("a way up");
    assert!(
        path.contains(&(0, 8, 2)) && path.contains(&(1, 8, 2)),
        "by the stairs: {path:?}"
    );
    assert_eq!(*path.last().unwrap(), (1, 8, 3));
    assert!(crew::walk_to(&w.boat, (0, 7, 3), |s| s == (1, 14, 3)).is_none());
}

#[test]
fn someone_left_standing_on_a_planter_climbs_down_onto_open_boards() {
    let tuning = Tuning {
        start: "homestead".into(),
        ..Tuning::default()
    };
    let mut w = World::new(1, tuning);
    // Boxed in: a planter with planters all round it.
    let (c, r) = (8, 4);
    for (dc, dr) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
        if w.boat.has(0, c + dc, r + dr) {
            w.boat
                .set_room(0, c + dc, r + dr, house_boat::boat::Room::Planter);
        }
    }
    let m = &mut w.crew[0];
    m.floor = 0;
    m.at = vec2(c as f32 + 0.5, r as f32 + 0.5);
    m.path.clear();
    m.job = crew::Job::Free;
    let mut events = Vec::new();
    for _ in 0..600 {
        w.step(&Input::default(), &mut events);
    }
    assert!(
        crew::standable(&w.boat, w.crew[0].cell()),
        "still on {:?}",
        w.crew[0].cell()
    );
}

#[test]
fn a_crew_left_alone_for_two_days_on_a_good_boat_stays_fed() {
    let day = Tuning::default().day.length;
    for seed in [1, 5] {
        let (w, events) = run("homestead", day * 2, seed);
        assert!(w.crew.len() >= 3, "crew {}", w.crew.len());
        for m in &w.crew {
            assert!(
                m.food > 0.05 && m.water > 0.05,
                "seed {seed}: {} has food {} water {}",
                m.name(),
                m.food,
                m.water
            );
        }
        let fish = events
            .iter()
            .filter(|e| matches!(e, Event::Fish { .. }))
            .count();
        let picked = events
            .iter()
            .filter(|e| matches!(e, Event::Harvested { .. }))
            .count();
        assert!(
            fish > 3 && picked > 0,
            "seed {seed}: {fish} fish, {picked} harvests"
        );
    }
}

#[test]
fn the_crew_fix_leaks_with_wood() {
    let (w, events) = run("leaky", 6000, 2);
    let fixed = events
        .iter()
        .filter(|e| matches!(e, Event::Repaired { .. }))
        .count();
    assert!(fixed >= 15, "only {fixed} points of leak fixed");
    assert!(
        w.boat.leaks() + fixed as u32 >= 56 - 2,
        "leaks are fixed one point at a time"
    );
}

#[test]
fn with_nothing_to_eat_the_crew_slow_down_and_nothing_breaks() {
    let day = Tuning::default().day.length;
    let (w, _) = run("hungry", day, 3);
    assert!(w.crew.len() >= 3, "crew {}", w.crew.len());
    for m in &w.crew {
        assert!((0.0..=1.0).contains(&m.food) && (0.0..=1.0).contains(&m.water));
    }
}

#[test]
fn the_crew_sleep_at_night() {
    let t = Tuning::default();
    // From 7:00, midnight is 17 hours on.
    let midnight = (t.day.length as f32 * 17.0 / 24.0) as u32;
    let (w, _) = run("homestead", midnight, 4);
    let asleep = w.crew.iter().filter(|m| m.job == crew::Job::Sleep).count();
    assert!(asleep >= 2, "{asleep} asleep at midnight");
}

#[test]
fn a_castaway_stays_if_there_is_a_bed_and_goes_ashore_if_not() {
    use house_boat::flotsam::Kind;
    let mut w = World::new(8, Tuning::default());
    let mut events = Vec::new();
    let before = w.crew.len();
    assert_eq!(w.crew_room(), 1, "the starter boat has no bed");
    let at = w.boat.center();
    w.flotsam.put(Kind::Castaway, at, 1);
    w.step(&Input::default(), &mut events);
    assert_eq!(w.crew.len(), before, "no bed, so they wade ashore");
    assert!(w.log.iter().any(|l| l.text.contains("wades for the bank")));

    w.boat.set_room(0, 8, 3, house_boat::boat::Room::Bed);
    let at = w.boat.center();
    w.flotsam.put(Kind::Castaway, at, 2);
    events.clear();
    w.step(&Input::default(), &mut events);
    assert_eq!(w.crew.len(), before + 1);
    assert!(events.iter().any(|e| matches!(e, Event::Joined { .. })));
}

/// The crew panel's rows, as text.
fn panel_rows(w: &World) -> Vec<String> {
    let mut d = DrawList::default();
    w.draw(&mut d);
    d.tagged("crew")
        .filter_map(|c| match &c.op {
            Op::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .filter(|t| t != "ABOARD")
        .collect()
}

#[test]
fn the_crew_panel_shows_eight_and_counts_the_rest() {
    let mut w = World::new(3, Tuning::default());
    w.idle = w.tuning.camera.watch_after;
    let add = |w: &mut World, n: usize| {
        while w.crew.len() < n {
            let id = w.crew.len() as u32 + 50;
            let m = house_boat::crew::new_member(id, (id % 12) as u8, id, &w.boat);
            w.crew.push(m);
        }
    };
    add(&mut w, 8);
    assert_eq!(panel_rows(&w).len(), 8);
    add(&mut w, 10);
    let rows = panel_rows(&w);
    assert_eq!(rows.len(), 8, "{rows:?}");
    assert_eq!(rows.last().map(String::as_str), Some("and 3 more"));
}

#[test]
fn with_the_larder_full_one_sits_at_a_rod_of_an_afternoon_and_lets_the_catch_go() {
    let mut t = Tuning {
        start: "homestead".into(),
        ..Tuning::default()
    };
    t.day.start_hour = 14.0;
    t.day.weather = "clear".into();
    t.shore.auto = false;
    let mut w = World::new(3, t);
    let mut events = Vec::new();
    let mut fish = 0;
    let mut most_at_rods = 0;
    for _ in 0..2400 {
        let cap = house_boat::stores::caps(&w.boat).food;
        w.stores.food = cap;
        w.step(&Input::default(), &mut events);
        fish += events
            .drain(..)
            .filter(|e| matches!(e, Event::Fish { .. }))
            .count();
        let at_rods = w
            .crew
            .iter()
            .filter(|m| m.job == house_boat::crew::Job::Fish)
            .count();
        most_at_rods = most_at_rods.max(at_rods);
        assert!(w.stores.food <= cap);
    }
    assert!(fish >= 1, "nobody fished for the quiet of it");
    assert_eq!(most_at_rods, 1, "one at a time");
}
