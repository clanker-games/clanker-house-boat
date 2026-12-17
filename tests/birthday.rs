//! Each of the crew has a birthday in the year of four seasons: told once at
//! noon, with a party hat until night and a line on their card.
use engine::prelude::*;
use house_boat::{Event, Tuning, World, birthday};

fn world(start_hour: f32) -> World {
    let mut t = Tuning {
        start: "homestead".into(),
        ..Tuning::default()
    };
    t.day.start_hour = start_hour;
    t.day.weather = "clear".into();
    World::new(4, t)
}

#[test]
fn a_birthday_is_told_once_at_noon_with_a_party_hat() {
    let probe = world(8.0);
    let m = probe.crew[0].clone();
    let day = birthday::day_of(&probe, &m);
    let mut w = world(day as f32 * 24.0 + 11.5);
    assert!(birthday::today(&w, &w.crew[0]));
    assert!(!birthday::hat(&w, &w.crew[0]), "a hat before noon");
    let mut events = Vec::new();
    let mut told = 0;
    let mut hat_drawn = false;
    // From half past eleven to the next morning.
    for _ in 0..(14400 * 3 / 4) {
        events.clear();
        w.step(&Input::NONE, &mut events);
        told += events
            .iter()
            .filter(|e| matches!(e, Event::Birthday))
            .count();
        let (_, hour) = w.clock();
        if (12.5..13.0).contains(&hour) && !hat_drawn {
            assert!(birthday::hat(&w, &w.crew[0]));
            let mut d = DrawList::default();
            w.draw(&mut d);
            hat_drawn = d.tagged("party_hat").count() > 0;
        }
    }
    let others = w
        .crew
        .iter()
        .skip(1)
        .filter(|o| birthday::day_of(&w, o) == day)
        .count();
    assert_eq!(told, 1 + others, "told {told} times");
    assert!(hat_drawn, "no party hat");
    assert!(
        !birthday::hat(&w, &w.crew[0]),
        "still a hat the next morning"
    );
}

#[test]
fn birthdays_fall_on_days_of_the_year() {
    let w = world(8.0);
    let year = birthday::year(&w);
    assert_eq!(year, 4 * w.tuning.day.season_days);
    for m in &w.crew {
        assert!(birthday::day_of(&w, m) < year);
    }
}
