//! Saving: a save loads to the same boat, crew, stores and place on the river,
//! and the game goes on from it.

use engine::prelude::*;
use house_boat::{Tuning, World};

#[test]
fn a_save_loads_to_the_same_boat_and_goes_on() {
    let tuning = Tuning {
        start: "auto".into(),
        ..Tuning::default()
    };
    let run = Run::<World>::new(
        4,
        tuning.clone(),
        Script::parse_inline("wait:20000").unwrap(),
    );
    let mut runner = run.runner();
    for _ in 0..20000 {
        runner.step();
    }
    let w = runner.state();
    let save = w.save().expect("a save");
    let loaded = World::load(4, tuning.clone(), &save).expect("it loads");
    assert_eq!(loaded.boat, w.boat);
    assert_eq!(loaded.crew, w.crew);
    assert_eq!(loaded.stores, w.stores);
    assert_eq!(loaded.tick, w.tick);
    assert_eq!(loaded.landmarks, w.landmarks);
    assert_eq!(
        loaded.save().unwrap(),
        save,
        "saving the loaded game gives the same save"
    );
    assert!(loaded.summary().unwrap().starts_with("Mile "));

    // And it goes on from there.
    let mut go = loaded;
    let mut events = Vec::new();
    let before = go.boat.center().x;
    for _ in 0..3000 {
        go.step(&Input::default(), &mut events);
    }
    go.check_invariants().unwrap();
    assert!(go.boat.center().x > before + 200.0);
}

#[test]
fn a_save_from_another_game_is_refused_in_a_sentence() {
    let save = Save::of(&"not a house boat");
    let got = World::load(1, Tuning::default(), &save);
    assert!(got.is_err());
}

#[test]
fn a_save_keeps_the_dressing_the_notes_and_the_pace() {
    let tuning = Tuning::default();
    let mut w = World::new(5, tuning.clone());
    w.dressed = 2;
    w.notes = 7;
    w.speed = 4;
    let save = w.save().expect("a save");
    let loaded = World::load(5, tuning, &save).expect("it loads");
    assert_eq!(loaded.dressed, 2);
    assert_eq!(loaded.notes, 7);
    assert_eq!(loaded.speed, 4);
}

#[test]
fn the_voyage_three_hours_in_still_loads() {
    // README points at it to resume from; a new field without a default would
    // stop it loading.
    let text = include_str!("../saves/three-hours-in.json");
    let back = restore::<World>(text);
    assert!(back.is_ok(), "{:?}", back.err().map(|e| e.to_string()));
}
