//! Milestones are told once in the log when first reached, what a new world or
//! an old save already has is marked without a word, and the voyage log lists
//! them.
use engine::prelude::*;
use house_boat::boat::Room;
use house_boat::{Event, Tuning, World, milestones};

fn tuning(start: &str) -> Tuning {
    let mut t = Tuning::default();
    t.day.weather = "clear".into();
    t.start = start.into();
    t
}

fn told(w: &World) -> usize {
    w.log
        .iter()
        .filter(|l| l.text.starts_with("Milestone"))
        .count()
}

#[test]
fn a_bed_is_told_once_and_stays_reached() {
    let mut w = World::new(3, tuning("voyage"));
    let mut events = Vec::new();
    w.step(&Input::NONE, &mut events);
    assert_eq!(told(&w), 0);
    let had = w.milestones.expect("marked on the first look");
    if had & 1 != 0 {
        // This boat starts with a bed; take it off to see the milestone come.
        for c in w.boat.cells.iter_mut().filter(|c| c.room == Room::Bed) {
            c.room = Room::Deck;
        }
        w.milestones = Some(had & !1);
    }
    let (col, row) = {
        let c = w.boat.hull().next().expect("a hull cell");
        (c.col, c.row)
    };
    w.boat.set_room(0, col, row, Room::Bed);
    let mut events = Vec::new();
    w.step(&Input::NONE, &mut events);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Milestone { n: 0 }))
    );
    assert!(w.log.iter().any(|l| l.text == "Milestone: a bed aboard."));
    for c in w.boat.cells.iter_mut().filter(|c| c.room == Room::Bed) {
        c.room = Room::Deck;
    }
    for _ in 0..10 {
        w.step(&Input::NONE, &mut events);
    }
    assert_eq!(told(&w), 1);
    assert!(milestones::reached(&w).contains(&"A bed aboard"));
}

#[test]
fn a_big_boat_far_down_at_the_start_tells_nothing() {
    let mut w = World::new(4, tuning("near6"));
    let mut events = Vec::new();
    for _ in 0..30 {
        w.step(&Input::NONE, &mut events);
    }
    assert!(!events.iter().any(|e| matches!(e, Event::Milestone { .. })));
    assert_eq!(told(&w), 0);
    let got = milestones::reached(&w);
    assert!(got.contains(&"A bed aboard"), "{got:?}");
    assert!(got.contains(&"Ten miles down"), "{got:?}");
}

#[test]
fn an_old_save_marks_what_it_has_without_a_word() {
    let t = tuning("homestead");
    let mut w = World::new(6, t.clone());
    let mut events = Vec::new();
    w.step(&Input::NONE, &mut events);
    let save = w.save().expect("a save");
    let mut loaded = World::load(6, t.clone(), &save).expect("it loads");
    assert_eq!(loaded.milestones, w.milestones);
    loaded.milestones = None;
    let mut events = Vec::new();
    loaded.step(&Input::NONE, &mut events);
    assert!(!events.iter().any(|e| matches!(e, Event::Milestone { .. })));
    assert_eq!(loaded.milestones, w.milestones);
}

#[test]
fn the_voyage_log_lists_them_and_the_next() {
    let mut w = World::new(3, tuning("homestead"));
    let mut events = Vec::new();
    w.step(&Input::NONE, &mut events);
    w.journal = true;
    w.page = house_boat::BookPage::Log;
    let mut d = DrawList::default();
    w.draw(&mut d);
    let text: Vec<String> = d
        .tagged("journal")
        .filter_map(|c| match &c.op {
            Op::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    let all = text.join(" ");
    assert!(all.contains("MILESTONES"), "{all}");
    assert!(all.contains("Next:"), "{all}");
}

#[test]
fn the_first_milestones_come_on_an_idle_voyage() {
    // An idle start: ten miles come in the first half hour, stops at the
    // bank and all; a bed only once the player has marked one out.
    let mut w = World::new(9, tuning("voyage"));
    let mut events = Vec::new();
    for _ in 0..(60 * 60 * 30) {
        w.step(&Input::NONE, &mut events);
    }
    let got = milestones::reached(&w);
    assert!(got.contains(&"Ten miles down"), "{got:?}");
    assert!(!got.contains(&"A bed aboard"), "{got:?}");
    let mut w = World::new(9, tuning("queued"));
    for _ in 0..(60 * 60 * 30) {
        w.step(&Input::NONE, &mut events);
    }
    let got = milestones::reached(&w);
    assert!(got.contains(&"A bed aboard"), "{got:?}");
    assert!(got.contains(&"Ten miles down"), "{got:?}");
}

#[test]
fn the_long_milestones_come_last_and_in_order_of_the_voyage() {
    let names: Vec<&str> = house_boat::milestones::ALL.iter().map(|m| m.0).collect();
    let at = |n: &str| names.iter().position(|x| *x == n).unwrap();
    assert!(at("A hundred miles down") < at("Two hundred miles down"));
    assert!(at("A whole year afloat") < at("Two whole years afloat"));
    assert!(at("Two whole years afloat") < at("A passenger seen safely home"));
}
