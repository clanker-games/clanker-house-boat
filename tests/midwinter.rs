//! Midwinter: once a year a tree on deck, the crew round it of an evening,
//! and a present for each.
use engine::prelude::*;
use house_boat::crew::Job;
use house_boat::{Event, Tuning, World, midwinter};

fn world(start: &str, hour: f32) -> World {
    let mut t = Tuning {
        start: start.into(),
        ..Tuning::default()
    };
    // The start's day is the first: so many hours on, it is midwinter.
    let days = 2 * t.day.season_days + t.day.season_days / 2;
    t.day.start_hour = days as f32 * 24.0 + hour;
    t.day.weather = "clear".into();
    World::new(4, t)
}

fn drawn(w: &World, tag: &str) -> usize {
    let mut d = DrawList::default();
    w.draw(&mut d);
    d.tagged(tag).count()
}

#[test]
fn a_tree_goes_up_in_the_morning_and_everyone_has_a_present_at_seven() {
    let mut w = world("homestead", 7.5);
    assert!(midwinter::today(&w) && midwinter::tree(&w).is_none());
    let mut events = Vec::new();
    let (mut told, mut presents, mut round) = (0, 0, 0);
    // To the end of the next day.
    for _ in 0..14400 * 40 / 24 {
        events.clear();
        w.step(&Input::NONE, &mut events);
        let new = w.log.iter().filter(|l| l.tick == w.tick);
        for l in new {
            told += usize::from(l.text.starts_with("Midwinter."));
            presents += usize::from(l.text.contains(" gives "));
            assert!(
                !l.text.contains(" gives ") || l.text.len() <= 60,
                "{}",
                l.text
            );
        }
        let hour = w.clock().1;
        if midwinter::today(&w)
            && hour > 18.5
            && let Some(t) = midwinter::tree(&w)
        {
            let by = midwinter::around(&w, t);
            let sat = (w.crew.iter())
                .filter(|m| m.job == Job::Gather && m.path.is_empty() && by.contains(&m.cell()))
                .count();
            round = round.max(sat);
        }
    }
    assert_eq!(told, 1);
    assert_eq!(presents, w.crew.len().min(3));
    assert!(round >= 2, "{round} by the tree");
    assert!(midwinter::given(&w) && drawn(&w, "midwinter_tree") > 0);
    // And the day after that it is gone.
    for _ in 0..14400 * 12 / 24 {
        w.step(&Input::NONE, &mut events);
    }
    assert!(midwinter::tree(&w).is_none());
    assert_eq!(drawn(&w, "midwinter_tree"), 0);
}

#[test]
fn nobody_goes_without_and_nobody_gives_to_themselves() {
    let w = world("homestead", 12.0);
    let round = midwinter::round(&w);
    assert_eq!(round.len(), w.crew.len());
    for m in &w.crew {
        assert_eq!(round.iter().filter(|g| g.0 == m.id).count(), 1);
        assert_eq!(round.iter().filter(|g| g.1 == m.id).count(), 1);
    }
    assert!(round.iter().all(|g| g.0 != g.1));
}

#[test]
fn alone_or_with_no_bare_deck_the_day_still_goes_by() {
    let mut w = world("homestead", 7.5);
    w.crew.truncate(1);
    let mut events: Vec<Event> = Vec::new();
    for _ in 0..14400 * 14 / 24 {
        w.step(&Input::NONE, &mut events);
    }
    assert!(w.crew[0].glad > 0);
}
