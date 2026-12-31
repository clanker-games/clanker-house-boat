//! The menu Esc opens, the boat cut open (the engine's A201).

use engine::assets::Assets;
use engine::prelude::*;
use house_boat::{Tuning, World, menu};

fn at(start: &str, steps: u32) -> World {
    let start = start.to_string();
    let mut w = World::new(1, Tuning { start, ..Tuning::default() });
    for _ in 0..steps {
        w.step(&Input::NONE, &mut Vec::new());
    }
    w
}

fn drawn(w: &World, view: &MenuView) -> DrawList {
    let mut d = DrawList::new();
    w.draw_menu(0, view, &mut d);
    d
}

/// Every word drawn, and the box its letters fill.
fn words(d: &DrawList) -> Vec<(String, Rect)> {
    (d.commands().iter())
        .filter_map(|command| match &command.op {
            Op::Text { pos, text, scale, .. } => {
                // The last column of a letter is its gap.
                let scale = *scale as f32;
                let wide = (text.len() as f32 * 8.0 - 1.0) * scale;
                Some((text.clone(), Rect::new(pos.x, pos.y, wide, 7.0 * scale)))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn every_word_is_on_its_floor_the_roof_or_the_log_with_any_number_of_rows() {
    let w = at("homestead", 0);
    let rows = World::MENU.rows.unwrap();
    // The roof between its ends and the chimney.
    let roof = Rect::new(108.0, 42.0, 210.0, 38.0);
    for count in 1..=8 {
        for (title, note) in [
            ("Paused", None),
            ("Settings", Some(("Unsaved play is lost".to_string(), true))),
            ("The match goes on", Some(("Saved".to_string(), false))),
        ] {
            let all = (0..count)
                .map(|row| match row {
                    1 => ("Effects".to_string(), Some("off".to_string())),
                    2 => ("Sound".to_string(), Some("100%".to_string())),
                    _ => ("Quit to title".to_string(), None),
                })
                .collect();
            let view = menu_view(&rows, title, all, count - 1, note.clone());
            let all = words(&drawn(&w, &view));
            for (text, on) in &all {
                let on_row = view.rows.iter().any(|row| {
                    // Between the lamp and the window, and over the beam.
                    let [x, y, w, h] = row.at;
                    Rect::new(x + 30.0, y, w - 66.0, h - 4.0).contains_rect(*on)
                });
                let fits = on_row || roof.contains_rect(*on) || menu::LOG.contains_rect(*on);
                assert!(fits, "{count} rows, {title}: `{text}` is off its place at {on:?}");
                for (other, beside) in &all {
                    // A word is over its own shade and no other.
                    assert!(text == other || !on.overlaps(*beside), "{title}: `{text}` is over `{other}`");
                }
            }
            assert!(all.iter().any(|(text, _)| *text == title.to_uppercase()));
            if let Some((note, _)) = note {
                assert!(all.iter().any(|(text, _)| *text == note.to_uppercase()));
            }
        }
    }
}

#[test]
fn the_log_has_the_voyages_own_numbers() {
    let mut w = at("homestead", 300);
    w.stores.wood = 35;
    w.stores.food = 6;
    let caps = house_boat::stores::caps(&w.boat);
    let log = menu::log(&w);
    let of = |name: &str| log.iter().find(|line| line.0 == name).unwrap().1.clone();
    assert_eq!(of("MILE"), format!("{:.1}", w.mile()));
    assert_eq!(of("DAY"), w.clock().0.to_string());
    assert_eq!(of("CREW"), w.crew.len().to_string());
    assert_eq!(of("WOOD"), format!("35/{}", caps.wood));
    assert_eq!(of("FOOD"), format!("6/{}", caps.food));
    let all = words(&drawn(&w, &menu_of(&w, 0, false).unwrap()));
    for (name, value) in log {
        assert!(all.iter().any(|(text, _)| *text == name) && all.iter().any(|(text, _)| *text == value));
    }
}

/// The frame shows round the menu at half its light, but none of the words of
/// its bars, its buttons, its crew's panel and its log.
#[test]
fn no_word_of_the_hud_shows_round_the_menu() {
    for (start, steps) in [("homestead", 700), ("homestead", 2400), ("town6", 6000), ("near3", 4000)] {
        let mut w = at(start, steps);
        for watched in [w.watching(), false] {
            if !watched {
                w.step(&Input { up: true, ..Input::NONE }, &mut Vec::new());
            }
            let view = menu_of(&w, 0, false).unwrap();
            let over = |ground: Color| {
                let mut d = DrawList::new();
                d.clear(ground);
                w.draw_menu(0, &view, &mut d);
                rasterize_at(&d, Assets::of::<World>().unwrap(), World::CANVAS_SIZE, Overlay::Off)
            };
            let (dark, light) = (over(Color::BLACK), over(Color::WHITE));
            let mut frame = DrawList::new();
            w.draw(&mut frame);
            for command in frame.commands() {
                let Op::Text { pos, text, scale, .. } = &command.op else { continue };
                let hud = command.tag.as_ref().is_some_and(|tag| ["hud", "crew", "voyage", "log", "sleep_button"].contains(&tag.kind));
                if !hud {
                    continue;
                }
                let wide = text.len() as u32 * 8 * scale;
                for (x, y) in (0..7 * scale).flat_map(|y| (0..wide).map(move |x| (x, y))) {
                    let (x, y) = (pos.x as u32 + x, pos.y as u32 + y);
                    let open = x < 640 && y < 360 && dark.pixel(x, y) != light.pixel(x, y);
                    assert!(!open, "{start}: `{text}` shows at {x},{y}");
                }
            }
        }
    }
}

/// Fewer rows than the cabin has floors leave no gap down to the deck.
#[test]
fn the_cabin_is_whole_with_few_rows() {
    let w = at("homestead", 0);
    for count in 1..=8 {
        let rows = (0..count).map(|_| ("Back".to_string(), None)).collect();
        let view = menu_view(&World::MENU.rows.unwrap(), "Settings", rows, 0, None);
        let over = |ground: Color| {
            let mut d = DrawList::new();
            d.clear(ground);
            w.draw_menu(0, &view, &mut d);
            rasterize_at(&d, Assets::of::<World>().unwrap(), World::CANVAS_SIZE, Overlay::Off)
        };
        let (dark, light) = (over(Color::BLACK), over(Color::WHITE));
        for (x, y) in (82..320).flat_map(|y| (84..390).map(move |x| (x, y))) {
            assert_eq!(dark.pixel(x, y), light.pixel(x, y), "{count} rows: {x},{y} is open");
        }
    }
}
