//! What the crew do when nothing presses: chores that come from the state of
//! the boat, and pastimes. Both give way to what matters more, and neither
//! builds or spends.

use engine::prelude::*;
use house_boat::boat::Room;
use house_boat::chores::{self, Chore, DIRTY, Pastime};
use house_boat::crew::Job;
use house_boat::{Event, Tuning, World};

fn world(start: &str, seed: u64, hour: f32, weather: &str) -> World {
    let mut t = Tuning {
        start: start.into(),
        ..Tuning::default()
    };
    t.day.start_hour = hour;
    t.day.weather = weather.into();
    t.shore.auto = false;
    World::new(seed, t)
}

fn step(w: &mut World, steps: u32) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..steps {
        w.step(&Input::NONE, &mut events);
    }
    events
}

fn fill_the_larder(w: &mut World) {
    w.stores = house_boat::stores::caps(&w.boat);
}

fn dirty_the_deck(w: &mut World, by: u8) {
    for c in &mut w.boat.cells {
        if c.room == Room::Deck {
            c.dirt = by;
        }
    }
}

fn dirt(w: &World) -> u32 {
    w.boat
        .cells
        .iter()
        .filter(|c| c.room == Room::Deck)
        .map(|c| u32::from(c.dirt))
        .sum()
}

fn tagged(w: &World, tag: &str) -> usize {
    let mut d = DrawList::default();
    w.draw(&mut d);
    d.tagged(tag).count()
}

#[test]
fn a_dirty_deck_gets_mopped_board_by_board_and_shines_wet() {
    let mut w = world("homestead", 1, 9.0, "clear");
    fill_the_larder(&mut w);
    dirty_the_deck(&mut w, 30);
    let before = dirt(&w);
    assert!(tagged(&w, "dirt") > 0, "dirt shows");
    let (mut mops, mut wet, mut rubbed, mut scrubbed) = (0, 0, 0, 0);
    for i in 0..5400 {
        for e in step(&mut w, 1) {
            match e {
                Event::Rubbed { mop: true, .. } => rubbed += 1,
                Event::Chore {
                    chore: Chore::Scrub,
                    ..
                } => scrubbed += 1,
                _ => {}
            }
        }
        if i % 60 == 0 {
            mops += tagged(&w, "mop");
            wet += tagged(&w, "mopped");
        }
    }
    assert!(scrubbed >= 8, "only {scrubbed} boards scrubbed");
    assert!(rubbed > scrubbed && mops > 0 && wet > 0);
    assert!(dirt(&w) < before / 2, "{before} then {}", dirt(&w));
}

#[test]
fn boots_dirty_the_boards_and_rain_washes_them() {
    let mut w = world("homestead", 1, 9.0, "clear");
    assert_eq!(dirt(&w), 0);
    step(&mut w, 1200);
    assert!(dirt(&w) > 0, "nobody left a mark");
    let mut w = world("homestead", 1, 9.0, "rain");
    dirty_the_deck(&mut w, 12);
    let before = dirt(&w);
    step(&mut w, 1200);
    assert!(dirt(&w) < before, "{before} then {}", dirt(&w));
}

#[test]
fn autumn_leaves_and_winter_snow_are_swept_off() {
    // Days 5 and 9, the first of autumn and of winter.
    for day in [4.0, 8.0] {
        let mut w = world("homestead", 2, day * 24.0 + 9.0, "clear");
        fill_the_larder(&mut w);
        dirty_the_deck(&mut w, DIRTY);
        let swept = step(&mut w, 3600)
            .iter()
            .filter(|e| {
                matches!(
                    e,
                    Event::Chore {
                        chore: Chore::Sweep,
                        ..
                    }
                )
            })
            .count();
        assert!(swept >= 4, "day {}: {swept} boards swept", day + 1.0);
    }
}

#[test]
fn over_a_few_days_every_chore_and_pastime_comes_round_and_shows() {
    // From the first day of spring, through the warm half of the year.
    let mut w = world("homestead", 1, 12.0 * 24.0 + 7.0, "clear");
    w.pet = Some(house_boat::pet::Pet::new(&w.boat));
    let cells = w.boat.cells.len();
    let (mut chores_done, mut pastimes, mut shown) = (Vec::new(), Vec::new(), Vec::new());
    let props = [
        "mop", "blanket", "can", "wipe", "rake", "net", "box", "cloth", "book", "whittle", "cards",
        "table", "legs", "spyglass", "petting",
    ];
    for i in 0..9 * 14_400 {
        for e in step(&mut w, 1) {
            match e {
                Event::Chore { chore, .. } if !chores_done.contains(&chore) => {
                    chores_done.push(chore);
                }
                Event::Pastime { pastime, .. } if !pastimes.contains(&pastime) => {
                    pastimes.push(pastime);
                }
                _ => {}
            }
        }
        if i % 120 == 0 {
            let mut d = DrawList::default();
            w.draw(&mut d);
            for p in props {
                if !shown.contains(&p) && d.tagged(p).count() > 0 {
                    shown.push(p);
                }
            }
        }
    }
    for c in [
        Chore::Scrub,
        Chore::Bed,
        Chore::Water,
        Chore::Lantern,
        Chore::Stove,
        Chore::Nets,
        Chore::Stow,
        Chore::HangOut,
        Chore::TakeIn,
    ] {
        assert!(
            chores_done.contains(&c),
            "{c:?} never done: {chores_done:?}"
        );
    }
    // No bath on this boat (`tests/comforts.rs` has one).
    for p in Pastime::ALL.into_iter().filter(|&p| p != Pastime::Bath) {
        assert!(pastimes.contains(&p), "{p:?} never begun: {pastimes:?}");
    }
    for p in props {
        assert!(shown.contains(&p), "{p} never drawn: {shown:?}");
    }
    // Growth stays the player's.
    assert_eq!(w.boat.cells.len(), cells);
    assert_eq!(w.plans.len(), 0);
}

#[test]
fn chores_and_pastimes_wait_for_a_leak_and_for_building() {
    let idle = |w: &World| {
        w.crew
            .iter()
            .filter(|m| matches!(m.job, Job::Chore(_) | Job::Pastime(_)))
            .count()
    };
    // Free hands and a deck to scrub, but every cell leaks: all go to the leaks.
    let mut w = world("leaky", 2, 9.0, "clear");
    dirty_the_deck(&mut w, 40);
    for _ in 0..600 {
        step(&mut w, 1);
        assert_eq!(idle(&w), 0, "tick {}", w.tick);
    }
    // A pastime in hand is put down for a piece marked out.
    let mut w = world("homestead", 1, 9.0, "clear");
    fill_the_larder(&mut w);
    step(&mut w, 1500);
    house_boat::scenarios::mark_out_a_line(&mut w);
    let waiting = w.plans.len();
    let mut busy = 0;
    for _ in 0..1500 {
        step(&mut w, 1);
        busy += w
            .crew
            .iter()
            .filter(|m| matches!(m.job, Job::Haul | Job::Build))
            .count();
    }
    assert!(waiting > 0 && busy > 1500, "{busy} steps of work in 1,500");
}

#[test]
fn two_sit_down_to_cards_together_and_the_panel_says_so() {
    let mut together = 0;
    // A few boats for a day each: one may take to other things.
    for seed in 1..9 {
        let mut w = world("homestead", seed, 9.0, "clear");
        for _ in 0..14_400 {
            fill_the_larder(&mut w);
            step(&mut w, 1);
            for m in &w.crew {
                if let Some(o) = chores::opponent(m, &w.crew) {
                    together += 1;
                    assert_eq!(chores::opponent(o, &w.crew).map(|x| x.id), Some(m.id));
                    assert_eq!(house_boat::moor::verb(&w, m), "playing cards");
                }
            }
        }
    }
    assert!(together > 1200, "played together for {together} steps");
}

#[test]
fn the_dog_waits_for_whoever_comes_to_pet_it() {
    let mut w = world("homestead", 1, 9.0, "clear");
    w.pet = Some(house_boat::pet::Pet::new(&w.boat));
    let mut petted = 0;
    for _ in 0..3 * 14_400 {
        step(&mut w, 1);
        for m in &w.crew {
            if m.job == Job::Pastime(Pastime::Dog) && m.path.is_empty() && m.work > 1 {
                petted += 1;
                let gap = w.pet.as_ref().map_or(9.0, |p| p.at.distance(m.at));
                assert!(gap < 1.1, "the dog is {gap} cells off");
            }
        }
    }
    assert!(petted > 100, "petted for {petted} steps");
}

#[test]
fn what_each_is_called_fits_the_crew_panel() {
    let all = [
        Chore::Scrub,
        Chore::Sweep,
        Chore::Bed,
        Chore::Water,
        Chore::Lantern,
        Chore::Stove,
        Chore::Nets,
        Chore::Stow,
        Chore::HangOut,
        Chore::TakeIn,
    ];
    let words = all
        .iter()
        .map(|&c| Job::Chore(c).verb())
        .chain(Pastime::ALL.iter().map(|&p| Job::Pastime(p).verb()));
    for v in words {
        assert!(v.len() <= 20, "`{v}` is {} letters", v.len());
    }
}

#[test]
fn a_quiet_crew_is_seldom_idle_and_still_fishes_and_plays() {
    for seed in [1, 5] {
        let mut w = world("homestead", seed, 7.0, "");
        let (mut awake, mut standing, mut idle, mut fish, mut tunes) = (0, 0, 0, 0, 0);
        for _ in 0..3 * 14_400 {
            for e in step(&mut w, 1) {
                match e {
                    Event::Fish { .. } => fish += 1,
                    Event::Tune { .. } => tunes += 1,
                    _ => {}
                }
            }
            for m in w.crew.iter().filter(|m| m.job != Job::Sleep) {
                awake += 1;
                standing += u32::from(m.job == Job::Wander);
                idle += u32::from(matches!(m.job, Job::Chore(_) | Job::Pastime(_)));
            }
        }
        assert!(
            standing * 100 < awake * 15,
            "seed {seed}: at the view {standing} of {awake}"
        );
        assert!(idle * 100 > awake * 20, "seed {seed}: {idle} of {awake}");
        assert!(
            fish >= 6 && tunes >= 2,
            "seed {seed}: {fish} fish, {tunes} tunes"
        );
    }
}

#[test]
fn a_save_keeps_the_dirt_and_the_chore_in_hand() {
    let mut w = world("homestead", 1, 9.0, "clear");
    fill_the_larder(&mut w);
    dirty_the_deck(&mut w, 40);
    while !w.crew.iter().any(|m| m.job == Job::Chore(Chore::Scrub)) {
        step(&mut w, 1);
        assert!(w.tick < 6000, "nobody took up the mop");
    }
    let save = w.save().expect("a save");
    let back = World::load(1, w.tuning.clone(), &save).expect("loads");
    assert_eq!(back.crew, w.crew);
    assert_eq!(back.boat, w.boat);
}
