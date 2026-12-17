//! Of an evening the crew gather by a lantern or the stove for a tune, and turn
//! in when night falls.
use engine::prelude::*;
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
