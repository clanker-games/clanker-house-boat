//! Of an evening the crew gather by a lantern or the stove for a tune, and turn
//! in when night falls.
use engine::prelude::*;
use house_boat::boat::Room;
use house_boat::crew::Job;
use house_boat::{Event, Tuning, World};

#[test]
fn the_crew_gather_for_a_tune_of_an_evening_and_turn_in_at_dark() {
    for seed in [1, 2, 3] {
        let mut tuning = Tuning {
            start: "homestead".into(),
            ..Tuning::default()
        };
        tuning.day.start_hour = 17.5;
        let script = Script::parse_inline("wait:6000").unwrap();
        let run = Run::<World>::new(seed, tuning, script);
        let mut runner = run.runner();
        let (mut most, mut fiddled, mut gathered_at_night) = (0, false, 0);
        for _ in 0..6000 {
            runner.step();
            let w = runner.state();
            let (_, hour) = w.clock();
            let here = w
                .crew
                .iter()
                .filter(|m| m.job == Job::Gather && m.path.is_empty())
                .count();
            if (18.0..20.5).contains(&hour) {
                most = most.max(here);
                if here > 0 && w.tick.is_multiple_of(120) {
                    let mut d = DrawList::default();
                    w.draw(&mut d);
                    fiddled |= d.tagged("fiddle").count() > 0 && d.tagged("note").count() > 0;
                }
            } else if hour >= 21.0 {
                gathered_at_night += here;
            }
        }
        let events: Vec<Event> = runner.events().iter().map(|e| e.event.clone()).collect();
        assert!(
            events.iter().any(|e| matches!(e, Event::Tune { .. })),
            "seed {seed}: no tune"
        );
        assert!(most >= 2, "seed {seed}: only {most} gathered");
        assert!(fiddled, "seed {seed}: no fiddle drawn");
        assert_eq!(
            gathered_at_night, 0,
            "seed {seed}: still gathered after dark"
        );
    }
}

#[test]
fn the_log_names_no_lantern_on_a_boat_without_one() {
    let (mut tunes, mut last) = (0, 0);
    for seed in [1, 2, 3] {
        let mut tuning = Tuning::default();
        tuning.day.start_hour = 17.5;
        let script = Script::parse_inline("wait:20000").unwrap();
        let mut runner = Run::<World>::new(seed, tuning, script).runner();
        let mut told: Vec<String> = Vec::new();
        for _ in 0..20_000 {
            runner.step();
            let w = runner.state();
            assert_eq!(w.boat.count(Room::Lantern), 0, "seed {seed}: a lantern");
            for l in &w.log {
                if !told.contains(&l.text) {
                    told.push(l.text.clone());
                }
            }
        }
        for t in &told {
            assert!(!t.contains("by the lantern"), "seed {seed}: {t}");
            assert!(!t.contains("blows out the lantern"), "seed {seed}: {t}");
        }
        tunes += told.iter().filter(|t| t.ends_with("by the stove.")).count();
        last += (told.iter())
            .filter(|t| t.contains("river and turns in") || t.contains("last"))
            .count();
    }
    assert!(tunes > 0, "nobody played");
    assert!(last > 0, "nobody was last to bed");
}

#[test]
fn no_night_begins_with_the_words_of_the_night_before() {
    let tuning = Tuning {
        start: "homestead".into(),
        ..Tuning::default()
    };
    let script = Script::parse_inline("wait:100000").unwrap();
    let mut runner = Run::<World>::new(4, tuning, script).runner();
    // The end of the line that says who was first to bed, by day.
    let mut said: Vec<(u32, String)> = Vec::new();
    for _ in 0..100_000 {
        runner.step();
        let w = runner.state();
        let ends = [
            "turn in.",
            "go to bed.",
            "anybody else.",
            "goodnight first.",
        ];
        let Some(l) = w.log.last() else { continue };
        let first = ends.iter().any(|e| l.text.ends_with(e));
        if first && said.last().is_none_or(|(day, _)| *day != w.day) {
            let words = l.text.split_once(' ').unwrap().1;
            said.push((w.day, words.to_string()));
        }
    }
    assert!(said.len() >= 4, "only {} nights", said.len());
    for two in said.windows(2) {
        let next = two[1].0 == two[0].0 + 1;
        assert!(!next || two[0].1 != two[1].1, "the same on {two:?}");
    }
}
