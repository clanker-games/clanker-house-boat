//! The book opens on {shift} or its button at the river map; left and right,
//! or a tap on a tab, turn to the voyage log and the fish book. It shuts on
//! another press or a click anywhere else.
use engine::prelude::*;
use house_boat::{Tuning, World, journal_rect};

fn world() -> World {
    let mut t = Tuning::default();
    t.day.weather = "clear".into();
    World::new(3, t)
}

fn press(w: &mut World, input: Input) {
    let mut events = Vec::new();
    w.step(&input, &mut events);
    let rest = Input {
        pointer: input.pointer,
        ..Input::default()
    };
    w.step(&rest, &mut events);
}

/// Opens the book and turns to the voyage log.
fn open_log(w: &mut World) {
    press(
        w,
        Input {
            shift: true,
            ..Input::default()
        },
    );
    press(
        w,
        Input {
            right: true,
            ..Input::default()
        },
    );
    assert_eq!(w.page, house_boat::BookPage::Log);
}

fn texts(w: &World) -> Vec<String> {
    let mut d = DrawList::default();
    w.draw(&mut d);
    d.tagged("journal")
        .filter_map(|c| match &c.op {
            Op::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn the_log_opens_and_shuts_on_its_key() {
    let mut w = world();
    assert!(texts(&w).is_empty());
    press(
        &mut w,
        Input {
            shift: true,
            ..Input::default()
        },
    );
    assert!(w.journal);
    assert_eq!(
        w.page,
        house_boat::BookPage::Map,
        "the book opens at the map"
    );
    let mut d = DrawList::default();
    w.draw(&mut d);
    assert_eq!(d.tagged("map_foot").count(), 1, "no map drawn");
    press(
        &mut w,
        Input {
            right: true,
            ..Input::default()
        },
    );
    let lines = texts(&w);
    assert!(lines.iter().any(|t| t == "LOG"));
    assert!(lines.iter().any(|t| t.contains("aboard")));
    assert!(lines.iter().any(|t| t.contains("None found yet")));
    press(
        &mut w,
        Input {
            shift: true,
            ..Input::default()
        },
    );
    assert!(!w.journal);
}

#[test]
fn the_button_opens_it_and_a_click_elsewhere_shuts_it_without_a_hook() {
    let mut w = world();
    let b = journal_rect().center();
    press(
        &mut w,
        Input {
            mouse_left: true,
            pointer: Some((b.x as i32, b.y as i32)),
            ..Input::default()
        },
    );
    assert!(w.journal);
    // A click on the water shuts it, and throws nothing.
    let thrown = w.thrown;
    let anchored = w.anchor.down;
    let item = *w.flotsam.items.first().expect("something afloat");
    let p = item.pos - w.camera;
    press(
        &mut w,
        Input {
            mouse_left: true,
            pointer: Some((p.x as i32, p.y as i32)),
            ..Input::default()
        },
    );
    assert!(!w.journal);
    assert_eq!(w.thrown, thrown);
    assert_eq!(w.anchor.down, anchored);
}

#[test]
fn the_notes_found_show_latest_first() {
    let mut w = world();
    w.notes = 3;
    open_log(&mut w);
    let lines = texts(&w);
    assert!(lines.iter().any(|t| t.contains("3 OF 12")));
    let first = lines
        .iter()
        .position(|t| t.contains("herons"))
        .expect("third note");
    let second = lines
        .iter()
        .position(|t| t.contains("fiddle string"))
        .expect("second note");
    assert!(first < second);
}

#[test]
fn it_shuts_in_build_mode_and_when_left_to_watch() {
    let mut w = world();
    press(
        &mut w,
        Input {
            shift: true,
            ..Input::default()
        },
    );
    press(
        &mut w,
        Input {
            start: true,
            ..Input::default()
        },
    );
    assert!(!w.journal);
    press(
        &mut w,
        Input {
            start: true,
            ..Input::default()
        },
    );
    press(
        &mut w,
        Input {
            shift: true,
            ..Input::default()
        },
    );
    assert!(w.journal);
    let mut events = Vec::new();
    for _ in 0..w.tuning.camera.watch_after + 5 {
        w.step(&Input::default(), &mut events);
    }
    assert!(!w.journal);
}

#[test]
fn up_and_down_page_through_the_notes_when_they_do_not_all_fit() {
    let mut w = world();
    let all = house_boat::flotsam::NOTES.len();
    w.notes = all as u32;
    open_log(&mut w);
    let newest = &house_boat::flotsam::NOTES[all - 1][..12];
    let more = |w: &World| {
        let mut d = DrawList::default();
        w.draw(&mut d);
        d.tagged("journal_more").count()
    };
    assert!(
        texts(&w).iter().any(|t| t.contains(newest)),
        "newest note not first"
    );
    assert_eq!(more(&w), 1, "no hint that more notes wait below");
    let down = Input {
        down: true,
        ..Input::default()
    };
    for _ in 0..3 {
        press(&mut w, down);
    }
    assert_eq!(w.journal_skip, 3);
    assert!(
        !texts(&w).iter().any(|t| t.contains(newest)),
        "paged but newest still shown"
    );
    for _ in 0..all + 5 {
        press(&mut w, down);
    }
    assert_eq!(
        w.journal_skip as usize,
        all - 1,
        "paged past the oldest note"
    );
    press(
        &mut w,
        Input {
            up: true,
            ..Input::default()
        },
    );
    assert_eq!(w.journal_skip as usize, all - 2);
    // Shut and open again: back at the newest.
    for _ in 0..2 {
        press(
            &mut w,
            Input {
                shift: true,
                ..Input::default()
            },
        );
    }
    assert_eq!(w.journal_skip, 0);
}

#[test]
fn left_and_right_turn_to_the_fish_book_and_leave_the_pace_be() {
    let mut w = world();
    open_log(&mut w);
    let speed = w.speed;
    press(
        &mut w,
        Input {
            right: true,
            ..Input::default()
        },
    );
    assert_eq!(w.page, house_boat::BookPage::Fish);
    assert_eq!(w.speed, speed, "turning a page changed the pace");
    let lines = texts(&w);
    assert!(lines.iter().any(|t| t == "FISH"));
    let mut d = DrawList::default();
    w.draw(&mut d);
    assert_eq!(
        d.tagged("fish_page")
            .filter(|c| matches!(c.op, Op::Text { .. }))
            .count(),
        house_boat::fish::Kind::FISH.len() * 2 + 1,
        "every kind has a line, even those not caught"
    );
    press(
        &mut w,
        Input {
            left: true,
            ..Input::default()
        },
    );
    assert_eq!(w.page, house_boat::BookPage::Log);
    // {a} shuts the book without casting.
    press(
        &mut w,
        Input {
            a: true,
            ..Input::default()
        },
    );
    assert!(!w.journal);
    assert_eq!(w.rod.phase, house_boat::fish::Phase::Idle);
}

#[test]
fn a_tap_on_a_tab_turns_to_its_page_and_keeps_the_book_open() {
    let mut w = world();
    press(
        &mut w,
        Input {
            shift: true,
            ..Input::default()
        },
    );
    for (i, page) in house_boat::BookPage::ALL.iter().enumerate().rev() {
        let mut d = DrawList::default();
        w.draw(&mut d);
        let tab = d
            .tagged("book_tab_hit")
            .find_map(|c| match c.op {
                Op::Rect { rect, .. } if c.tag.is_some_and(|t| t.id == i as u32) => Some(rect),
                _ => None,
            })
            .expect("a tab for every page");
        let p = tab.center();
        press(
            &mut w,
            Input {
                mouse_left: true,
                pointer: Some((p.x as i32, p.y as i32)),
                ..Input::default()
            },
        );
        assert!(w.journal, "a tap on the {page:?} tab shut the book");
        assert_eq!(w.page, *page);
    }
}
