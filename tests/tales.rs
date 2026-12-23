//! Tales by the lantern: one a night, shown as pictures over whoever tells it.
use engine::prelude::*;
use house_boat::tales::{self, Tale};
use house_boat::{Event, Tuning, World};
use std::collections::BTreeSet;

fn world(seed: u64, start: &str) -> World {
    let mut t = Tuning {
        start: start.into(),
        ..Tuning::default()
    };
    t.day.weather = "clear".into();
    t.day.start_hour = 16.0;
    World::new(seed, t)
}

fn drawn(w: &World, tag: &str) -> usize {
    let mut d = DrawList::default();
    w.draw(&mut d);
    d.tagged(tag).count()
}

#[test]
fn one_tale_a_night_with_its_pictures_and_what_they_think() {
    let (mut kinds, mut told, mut heard) = (BTreeSet::new(), 0, 0);
    for seed in 1..=4 {
        let mut w = world(seed, "homestead");
        let mut events = Vec::new();
        let mut nights = BTreeSet::new();
        for _ in 0..14_400 * 4 {
            events.clear();
            w.step(&Input::NONE, &mut events);
            for e in &events {
                if let Event::Tale { who } = e {
                    told += 1;
                    assert!(nights.insert(w.clock().0), "two in one night");
                    let t = w.tales.telling.unwrap();
                    assert_eq!(t.who, *who);
                    kinds.insert(format!("{:?}", t.tale));
                    let new = w.log.iter().rev().take(3);
                    assert!(new.into_iter().any(|l| l.text.contains(" tells of ")));
                }
            }
            if let Some(t) = w.tales.telling {
                let age = (w.tick - t.since) as u32;
                if age == 60 {
                    assert!(drawn(&w, "tale") > 0);
                    let who = w.member(t.who).unwrap();
                    assert_eq!(tales::verb(&w, who), Some("telling a tale"));
                }
                if age == tales::LONG - 20 {
                    heard += usize::from(drawn(&w, "tale_heard") > 0);
                }
            }
        }
    }
    assert!(told >= 8, "{told} tales in 16 nights");
    assert_eq!(heard, told, "cut short");
    assert!(kinds.len() >= 4, "{kinds:?}");
}

#[test]
fn the_fish_gains_weight_and_a_tale_is_kept_in_a_save() {
    let mut w = world(2, "homestead");
    let mut events = Vec::new();
    // On until a tale is under way.
    for _ in 0..14_400 * 6 {
        w.step(&Input::NONE, &mut events);
        if w.tales.telling.is_some() {
            break;
        }
    }
    let t = w.tales.telling.expect("no tale in six days");
    let save = Game::save(&w).unwrap();
    let back = World::load(2, w.tuning.clone(), &save).unwrap();
    assert_eq!(back.tales, w.tales);
    for tale in [Tale::Old(3), Tale::Dog, Tale::Midwinter, Tale::Guest(9)] {
        assert_eq!(tale.pictures().len(), 3);
    }
    assert_eq!(w.tales.last, w.clock().0);
    assert!(w.tick - t.since < 2);
}
