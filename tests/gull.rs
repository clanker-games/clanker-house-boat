//! Now and then a gull glides onto the top floor's rail, sits, and flies off
//! when its time is up or someone walks too close.
use engine::prelude::*;
use house_boat::gull::{Flight, SHY};
use house_boat::{Tuning, World};

fn world(seed: u64) -> World {
    let mut t = Tuning {
        start: "homestead".into(),
        ..Tuning::default()
    };
    t.day.weather = "clear".into();
    t.day.start_hour = 8.0;
    World::new(seed, t)
}

fn count(w: &World, tag: &str) -> usize {
    let mut d = DrawList::default();
    w.draw(&mut d);
    d.tagged(tag).count()
}

/// Steps until a gull sits on the boat, and the events on the way.
fn until_sitting(w: &mut World) -> Vec<house_boat::Event> {
    let mut events = Vec::new();
    for _ in 0..20000 {
        w.step(&Input::default(), &mut events);
        if w.gull.as_ref().is_some_and(|g| g.flight == Flight::Sitting) {
            return events;
        }
    }
    panic!("no gull sat down");
}

#[test]
fn a_gull_lands_on_the_top_floor_sits_and_flies_off() {
    let mut w = world(4);
    let cried = until_sitting(&mut w)
        .iter()
        .filter(|e| matches!(e, house_boat::Event::Gull { .. }))
        .count();
    assert_eq!(cried, 1, "one cry as it lands");
    let g = w.gull.clone().expect("gull");
    assert_eq!(g.floor, w.boat.top_floor());
    assert!(w.boat.has(g.floor, g.col, g.row));
    assert!(count(&w, "gull") > 0);
    // It goes in the end, and is gone.
    let mut events = Vec::new();
    let mut gone = false;
    for _ in 0..4000 {
        w.step(&Input::default(), &mut events);
        if w.gull.is_none() {
            gone = true;
            break;
        }
    }
    assert!(gone, "the gull never left");
    assert_eq!(count(&w, "gull"), 0);
}

#[test]
fn someone_walking_close_puts_the_gull_up() {
    let mut w = world(9);
    until_sitting(&mut w);
    let g = w.gull.clone().expect("gull");
    let perch = house_boat::gull::perch(&w.boat, &g);
    w.moor = None;
    let m = &mut w.crew[0];
    m.land = None;
    m.job = house_boat::crew::Job::Free;
    m.floor = g.floor;
    m.at = vec2(g.col as f32 + 0.5, g.row as f32 + 0.5);
    m.path.clear();
    assert!(w.crew[0].world(&w.boat).distance(perch) < SHY);
    let mut events = Vec::new();
    w.step(&Input::default(), &mut events);
    assert_eq!(w.gull.expect("gull").flight, Flight::Going);
}

#[test]
fn no_gulls_come_at_night() {
    let mut t = Tuning {
        start: "homestead".into(),
        ..Tuning::default()
    };
    t.day.weather = "clear".into();
    t.day.start_hour = 23.0;
    let mut w = World::new(4, t);
    let mut events = Vec::new();
    for _ in 0..3600 {
        w.step(&Input::default(), &mut events);
        assert!(w.gull.is_none());
    }
}

#[test]
fn the_dog_barks_at_some_gulls_and_not_before_there_is_a_dog() {
    let bark = "Biscuit barks at the gull on the rail. The gull doesn't care.";
    for with_dog in [true, false] {
        let mut w = world(4);
        w.pet = with_dog.then(|| house_boat::pet::Pet::new(&w.boat));
        let mut events = Vec::new();
        let mut gulls = 0;
        let mut barks = 0;
        let mut dogless_barks = 0;
        for _ in 0..200_000 {
            let dogless = w.pet.is_none();
            events.clear();
            w.step(&Input::default(), &mut events);
            gulls += events
                .iter()
                .filter(|e| matches!(e, house_boat::Event::Gull { .. }))
                .count();
            barks += w
                .log
                .iter()
                .filter(|l| l.tick == w.tick && l.text == bark)
                .count();
            if dogless {
                dogless_barks = barks;
            }
        }
        assert!(gulls >= 3, "only {gulls} gulls");
        if with_dog {
            assert!(
                barks >= 1 && barks < gulls,
                "{barks} barks at {gulls} gulls"
            );
        }
        // No bark before a dog is aboard (one may be found in the river).
        if !with_dog {
            assert_eq!(dogless_barks, 0);
        }
    }
}
