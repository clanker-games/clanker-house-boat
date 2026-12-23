//! The cat: up the plank at a town one day, and then wherever it likes.

use engine::prelude::*;
use house_boat::boat::Room;
use house_boat::cat::{self, Mood};
use house_boat::crew::Job;
use house_boat::{Event, Tuning, World};

fn world(seed: u64, start: &str) -> World {
    World::new(
        seed,
        Tuning {
            start: start.into(),
            ..Tuning::default()
        },
    )
}

/// A boat at the third town, with the cat just aboard.
fn with_cat(seed: u64) -> (World, Vec<Event>) {
    let mut w = world(seed, "fares4");
    let mut events = Vec::new();
    for _ in 0..6000 {
        w.step(&Input::NONE, &mut events);
        if w.cat.as_ref().is_some_and(|c| c.land.is_none()) {
            return (w, events);
        }
    }
    panic!("no cat by mile {:.1}", w.mile());
}

#[test]
fn it_walks_up_the_plank_at_the_third_town_and_not_before() {
    let mut w = world(1, "fares0");
    let mut events = Vec::new();
    for _ in 0..5000 {
        w.step(&Input::NONE, &mut events);
        assert!(w.cat.is_none());
    }
    // On its own feet: along the quay, then aboard.
    let mut w = world(1, "fares4");
    let mut ashore = 0;
    for _ in 0..6000 {
        w.step(&Input::NONE, &mut events);
        match &w.cat {
            Some(c) if c.land.is_some() => {
                ashore += 1;
                assert_eq!(c.mood, Mood::Coming);
                if ashore == 60 {
                    let mut d = DrawList::default();
                    w.draw(&mut d);
                    assert_eq!(d.tagged("cat").count(), 1);
                }
            }
            Some(_) => break,
            None => {}
        }
    }
    assert!(ashore > 100, "{ashore} steps along the quay");
    assert!(events.iter().any(|e| matches!(e, Event::Cat { .. })));
    let name = cat::name(w.river.seed);
    assert!(w.log.iter().any(|l| l.text.contains(name)));
}

#[test]
fn it_goes_by_cells_it_fits_in_and_finds_things_to_do() {
    let (mut w, mut events) = with_cat(2);
    let mut moods = Vec::new();
    let mut on_feet = 0;
    for _ in 0..4 * 14_400 {
        w.step(&Input::NONE, &mut events);
        let c = w.cat.as_ref().unwrap();
        let (f, x, y) = c.cell();
        let room = w.boat.cell(f, x, y).map(|c| c.room);
        assert!(room.is_some(), "off the boat at {:?}", c.at);
        if c.there() {
            assert!(
                !matches!(room, Some(Room::Stove | Room::Barrel | Room::Planter)),
                "{:?} on a {room:?}",
                c.mood
            );
            if !moods.contains(&c.mood) {
                moods.push(c.mood);
            }
            if c.mood == Mood::Nap
                && w.aboard()
                    .any(|m| m.job == Job::Sleep && m.path.is_empty() && m.cell() == c.cell())
            {
                on_feet += 1;
            }
        }
    }
    for m in [
        Mood::Nap,
        Mood::Stretch,
        Mood::Sit,
        Mood::Fish,
        Mood::Company,
    ] {
        assert!(moods.contains(&m), "never {m:?}: {moods:?}");
    }
    assert!(on_feet > 600, "on somebody's feet for {on_feet} steps");
    w.check_invariants().unwrap();
}

#[test]
fn the_angler_throws_it_a_fish() {
    let (mut w, mut events) = with_cat(3);
    let mut fed = false;
    for _ in 0..5 * 14_400 {
        w.step(&Input::NONE, &mut events);
        fed |= w.cat.as_ref().is_some_and(|c| c.treat > 0);
        if fed {
            break;
        }
    }
    assert!(fed);
    let mut d = DrawList::default();
    w.draw(&mut d);
    assert!(d.tagged("cat_heart").count() > 0);
}

#[test]
fn it_stalks_a_gull_that_sits_down() {
    let (mut w, mut events) = with_cat(5);
    let mut stalked = false;
    for _ in 0..8 * 14_400 {
        w.step(&Input::NONE, &mut events);
        stalked |= w.cat.as_ref().is_some_and(|c| c.mood == Mood::Stalk);
        if stalked {
            break;
        }
    }
    assert!(stalked);
}

#[test]
fn a_save_keeps_it() {
    let (w, _) = with_cat(1);
    let save = w.save().expect("a save");
    let back = World::load(1, w.tuning.clone(), &save).expect("it loads");
    assert_eq!(back.cat, w.cat);
}
