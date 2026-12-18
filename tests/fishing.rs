//! The rod: hold {a} to wind the cast, let go to cast, strike when the float
//! goes under, then reel while the fish rests and ease off while it runs.
use engine::prelude::*;
use house_boat::fish::{self, Book, Entry, Fight, Kind, Phase, Water};
use house_boat::river::Region;
use house_boat::weather::Season;
use house_boat::{Event, Tuning, World, rod_rect};

fn world() -> World {
    let mut t = Tuning::default();
    t.day.weather = "clear".into();
    World::new(3, t)
}

fn a(held: bool) -> Input {
    Input {
        a: held,
        ..Input::default()
    }
}

fn step(w: &mut World, input: Input, events: &mut Vec<Event>) {
    w.step(&input, events);
}

/// Holds {a} for `n` steps, then lets go.
fn cast(w: &mut World, n: u32, events: &mut Vec<Event>) {
    for _ in 0..n {
        step(w, a(true), events);
    }
    step(w, a(false), events);
}

/// Steps with nothing pressed until the float goes under.
fn wait_for_bite(w: &mut World, events: &mut Vec<Event>) {
    for _ in 0..4000 {
        if matches!(w.rod.phase, Phase::Bite { .. }) {
            return;
        }
        step(w, a(false), events);
    }
    panic!("no bite in 4000 steps: {:?}", w.rod.phase);
}

#[test]
fn holding_winds_the_meter_and_letting_go_casts_onto_the_water() {
    let mut w = world();
    let mut events = Vec::new();
    step(&mut w, a(true), &mut events);
    assert!(matches!(w.rod.phase, Phase::Winding { .. }));
    cast(&mut w, fish::WIND_STEPS - 4, &mut events);
    assert!(
        matches!(w.rod.phase, Phase::Flying { .. }),
        "{:?}",
        w.rod.phase
    );
    assert!(events.contains(&Event::Cast));
    for _ in 0..fish::FLY_STEPS + 2 {
        step(&mut w, a(false), &mut events);
    }
    assert!(
        matches!(w.rod.phase, Phase::Waiting { .. }),
        "{:?}",
        w.rod.phase
    );
    assert!(
        w.river.in_water(fish::float_at(&w)),
        "the float is not on the water"
    );
    assert!(
        events.iter().any(|e| matches!(e, Event::Plop { .. })),
        "no plop"
    );
    assert_eq!(w.rod.casts, 1);
}

#[test]
fn the_meter_fills_and_falls_back() {
    assert_eq!(fish::meter(0), 0.0);
    assert_eq!(fish::meter(fish::WIND_STEPS), 1.0);
    assert!(fish::meter(fish::WIND_STEPS + fish::WIND_STEPS / 2) < 0.6);
    assert_eq!(fish::meter(fish::WIND_STEPS * 2), 0.0);
    assert!(fish::cast_reach(1.0) > fish::cast_reach(0.2));
}

/// Reels while it rests and eases off while it runs, as a player would.
fn play_the_fight(w: &mut World, events: &mut Vec<Event>) {
    for _ in 0..20_000 {
        let Phase::Fighting(f) = w.rod.phase else {
            return;
        };
        let reel = f.run == 0 && f.tension < 0.75;
        step(w, a(reel), events);
    }
    panic!("the fight never ended");
}

#[test]
fn a_strike_on_the_bite_and_a_patient_fight_land_the_fish() {
    let mut landed = 0;
    for seed in 1..8 {
        let mut t = Tuning::default();
        t.day.weather = "clear".into();
        let mut w = World::new(seed, t);
        let mut events = Vec::new();
        cast(&mut w, 30, &mut events);
        wait_for_bite(&mut w, &mut events);
        assert!(events.iter().any(|e| matches!(e, Event::Bite { .. })));
        step(&mut w, a(true), &mut events);
        assert!(
            matches!(w.rod.phase, Phase::Fighting(_)),
            "{:?}",
            w.rod.phase
        );
        step(&mut w, a(false), &mut events);
        let food = w.stores.get(house_boat::stores::Good::Food);
        play_the_fight(&mut w, &mut events);
        assert_eq!(w.rod.phase, Phase::Idle);
        if let Some(Event::Caught { kind, by_rod, .. }) = events
            .iter()
            .find(|e| matches!(e, Event::Caught { by_rod: true, .. }))
            .cloned()
        {
            assert!(by_rod);
            assert!(w.rod.card.is_some(), "no card for the catch");
            if kind.is_fish() {
                landed += 1;
                assert_eq!(w.book.page(kind).caught, 1);
                assert!(w.stores.get(house_boat::stores::Good::Food) >= food);
            }
        }
    }
    assert!(landed >= 4, "a patient player landed only {landed} of 7");
}

#[test]
fn striking_on_a_nibble_scares_the_fish() {
    let mut w = world();
    let mut events = Vec::new();
    cast(&mut w, 30, &mut events);
    for _ in 0..fish::FLY_STEPS + 2 {
        step(&mut w, a(false), &mut events);
    }
    w.rod.phase = Phase::Waiting {
        wait: 50,
        nibbles: 1,
        dip: 10,
        long: false,
    };
    step(&mut w, a(true), &mut events);
    assert_eq!(w.rod.phase, Phase::Idle);
    assert!(w.log.last().unwrap().text.contains("Too soon"));
}

#[test]
fn too_slow_a_strike_loses_the_bait() {
    let mut w = world();
    let mut events = Vec::new();
    cast(&mut w, 30, &mut events);
    wait_for_bite(&mut w, &mut events);
    for _ in 0..fish::BITE_STEPS + 2 {
        step(&mut w, a(false), &mut events);
    }
    assert_eq!(w.rod.phase, Phase::Idle);
    assert!(w.log.last().unwrap().text.contains("Too slow"));
}

fn hooked(w: &mut World, kind: Kind, lb: f32) {
    let mut events = Vec::new();
    cast(w, 30, &mut events);
    for _ in 0..fish::FLY_STEPS + 2 {
        step(w, a(false), &mut events);
    }
    w.rod.phase = Phase::Fighting(Fight {
        kind,
        lb,
        line: 80.0,
        tension: 0.5,
        run: 0,
        rest: 400,
        runs_left: 3,
        slack: 0,
        swing: 1.0,
        along: 30.0,
    });
}

#[test]
fn reeling_through_a_run_snaps_the_line() {
    let mut w = world();
    let mut events = Vec::new();
    hooked(&mut w, Kind::Pike, 12.0);
    if let Phase::Fighting(f) = &mut w.rod.phase {
        f.run = 400;
    }
    for _ in 0..200 {
        step(&mut w, a(true), &mut events);
        if w.rod.phase == Phase::Idle {
            break;
        }
    }
    assert_eq!(w.rod.phase, Phase::Idle);
    assert!(events.contains(&Event::Snapped));
}

#[test]
fn a_slack_line_lets_the_fish_shake_the_hook() {
    let mut w = world();
    let mut events = Vec::new();
    hooked(&mut w, Kind::Trout, 2.0);
    for _ in 0..fish::SLACK_STEPS + 40 {
        step(&mut w, a(false), &mut events);
    }
    assert_eq!(w.rod.phase, Phase::Idle);
    assert!(w.log.last().unwrap().text.contains("shook the hook"));
}

#[test]
fn build_mode_puts_the_rod_away() {
    let mut w = world();
    let mut events = Vec::new();
    hooked(&mut w, Kind::Trout, 2.0);
    step(
        &mut w,
        Input {
            start: true,
            ..Input::default()
        },
        &mut events,
    );
    step(&mut w, a(false), &mut events);
    assert!(w.build.open);
    assert_eq!(w.rod.phase, Phase::Idle);
}

#[test]
fn the_rod_button_casts_with_a_held_click() {
    let mut w = world();
    let mut events = Vec::new();
    let p = rod_rect().center();
    let at = Some((p.x as i32, p.y as i32));
    for _ in 0..20 {
        step(
            &mut w,
            Input {
                mouse_left: true,
                pointer: at,
                ..Input::default()
            },
            &mut events,
        );
    }
    step(
        &mut w,
        Input {
            pointer: at,
            ..Input::default()
        },
        &mut events,
    );
    assert!(
        matches!(w.rod.phase, Phase::Flying { .. }),
        "{:?}",
        w.rod.phase
    );
    assert_eq!(w.thrown, 0, "the click on the button threw a hook");
}

#[test]
fn a_fish_on_the_line_holds_the_plain_pace_and_keeps_the_camera_from_watching() {
    let mut w = world();
    let mut events = Vec::new();
    w.speed = 4;
    hooked(&mut w, Kind::Carp, 6.0);
    let tick = w.tick;
    step(&mut w, a(false), &mut events);
    assert_eq!(w.tick, tick + 1, "a fight ran at the fast pace");
    w.rod.phase = Phase::Waiting {
        wait: 100_000,
        nibbles: 0,
        dip: 0,
        long: false,
    };
    for _ in 0..w.tuning.camera.watch_after + 60 {
        step(&mut w, a(false), &mut events);
    }
    assert!(!w.watching(), "the camera went to watching with a line out");
    assert!(matches!(w.rod.phase, Phase::Waiting { .. }));
}

fn water(region: Region, season: Season, night: bool) -> Water {
    Water {
        region,
        season,
        night,
        hole: false,
    }
}

#[test]
fn what_bites_depends_on_the_water() {
    let count = |c: Water, kind: Kind| {
        (0..4000u32)
            .filter(|&h| fish::roll(h.wrapping_mul(2_654_435_761), &c, false).0 == kind)
            .count()
    };
    assert!(count(water(Region::Highland, Season::Summer, false), Kind::Trout) > 300);
    assert_eq!(
        count(water(Region::Delta, Season::Summer, false), Kind::Trout),
        0
    );
    assert!(count(water(Region::Delta, Season::Summer, true), Kind::Eel) > 300);
    assert_eq!(
        count(water(Region::Farmland, Season::Summer, true), Kind::Salmon),
        0
    );
    assert!(count(water(Region::Highland, Season::Autumn, false), Kind::Salmon) > 100);
    assert!(count(water(Region::Delta, Season::Spring, false), Kind::Sturgeon) > 0);
    let gold = count(water(Region::Town, Season::Summer, false), Kind::GoldenCarp);
    assert!(gold > 10 && gold < 150, "golden carp {gold} in 4000");
    for h in 0..4000u32 {
        let (kind, lb) = fish::roll(h, &water(Region::Marsh, Season::Winter, true), true);
        let (lo, hi) = kind.weights();
        assert!(lb >= lo - 0.05 && lb <= hi + 0.05, "{kind:?} at {lb} lb");
    }
}

#[test]
fn the_book_marks_new_kinds_and_records() {
    let mut b = Book::default();
    assert_eq!(b.add(Kind::Perch, 1.0), Entry::New);
    assert_eq!(b.add(Kind::Perch, 0.5), Entry::Plain);
    assert_eq!(b.add(Kind::Perch, 1.5), Entry::Record);
    assert_eq!(b.add(Kind::Boot, 1.5), Entry::Plain);
    assert_eq!(b.page(Kind::Perch).caught, 3);
    assert_eq!(b.page(Kind::Perch).best, 1.5);
    assert_eq!(b.kinds(), 1);
    assert_eq!(b.total(), 3);
}

#[test]
fn bigger_fish_feed_more() {
    assert_eq!(fish::food_of(Kind::Minnow, 0.2), 1);
    assert!(fish::food_of(Kind::Carp, 20.0) > fish::food_of(Kind::Perch, 1.0));
    assert_eq!(fish::food_of(Kind::Boot, 2.0), 0);
}

#[test]
fn the_crew_fill_the_book_too_and_it_is_kept() {
    let mut t = Tuning::default();
    t.day.weather = "clear".into();
    t.start = "homestead".into();
    let mut w = World::new(5, t);
    let mut events = Vec::new();
    for _ in 0..20_000 {
        w.step(&Input::default(), &mut events);
    }
    assert!(w.book.total() > 0, "the crew caught nothing in 20000 steps");
    let save = engine::prelude::Game::save(&w).expect("a save");
    let back = <World as engine::prelude::Game>::load(5, w.tuning.clone(), &save).unwrap();
    assert_eq!(back.book, w.book);
}
