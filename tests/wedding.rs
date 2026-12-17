//! Once a voyage, on a fine evening with six aboard and a second floor, two of
//! the crew are wed on deck: told in the log, confetti over the boat, kept in
//! the voyage log and the save, and never a second time.
use engine::prelude::*;
use house_boat::boat::Room;
use house_boat::{Event, Tuning, World, crew};

fn world(start_hour: f32) -> World {
    let mut t = Tuning {
        start: "homestead".into(),
        ..Tuning::default()
    };
    t.day.start_hour = start_hour;
    t.day.weather = "clear".into();
    let mut w = World::new(4, t);
    while w.crew.len() < 6 {
        let id = 40 + w.crew.len() as u32;
        let m = crew::new_member(id, (id % 12) as u8, id, &w.boat);
        w.crew.push(m);
    }
    if w.boat.top_floor() < 1 {
        let (col, row) = {
            let c = w.boat.hull().next().expect("a hull cell");
            (c.col, c.row)
        };
        w.boat.set_room(1, col, row, Room::Deck);
    }
    w
}

#[test]
fn two_are_wed_once_with_confetti_and_it_is_kept() {
    let mut w = world(17.5);
    let mut events = Vec::new();
    let mut weds = 0;
    let mut confetti = false;
    // From half past five to the next evening's end.
    for _ in 0..(14400 + 1800) {
        events.clear();
        w.step(&Input::NONE, &mut events);
        weds += events
            .iter()
            .filter(|e| matches!(e, Event::Wedding))
            .count();
        if !confetti && w.wedding.is_some() {
            let mut d = DrawList::default();
            w.draw(&mut d);
            confetti = d.tagged("confetti").count() > 10;
        }
    }
    assert_eq!(weds, 1);
    assert!(confetti, "no confetti");
    let wed = w.wedding.clone().expect("a wedding");
    assert_ne!(wed.names.0, wed.names.1);
    let (_, hour) = {
        let mut at = w.clone();
        at.tick = wed.tick;
        at.clock()
    };
    assert!((18.0..19.0).contains(&hour), "at {hour}");
    let mut d = DrawList::default();
    w.draw(&mut d);
    assert_eq!(d.tagged("confetti").count(), 0, "confetti long after");

    let save = w.save().expect("a save");
    let loaded = World::load(4, w.tuning.clone(), &save).expect("it loads");
    assert_eq!(loaded.wedding, w.wedding);
    assert!(house_boat::milestones::reached(&loaded).contains(&"A wedding on deck"));
}

#[test]
fn no_wedding_in_winter_or_with_few_aboard() {
    let mut w = world(200.0 + 10.0); // winter, six in the evening
    let mut events = Vec::new();
    for _ in 0..1800 {
        w.step(&Input::NONE, &mut events);
    }
    assert!(w.wedding.is_none());

    let mut w = world(17.5);
    w.crew.truncate(5);
    for _ in 0..1800 {
        w.step(&Input::NONE, &mut events);
    }
    assert!(w.wedding.is_none());
}
