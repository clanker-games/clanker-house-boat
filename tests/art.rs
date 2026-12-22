//! What the drawing keeps to: things stand where they belong, the lamps come
//! on after dark, and the words along the top never run into each other.

use engine::prelude::*;
use house_boat::{Tuning, World};

fn world(seed: u64, start: &str, hour: f32) -> World {
    let mut t = Tuning {
        start: start.into(),
        ..Tuning::default()
    };
    t.day.start_hour = hour;
    let mut w = World::new(seed, t);
    for _ in 0..30 {
        w.step(&Input::default(), &mut Vec::new());
    }
    w
}

fn drawn(w: &World) -> DrawList {
    let mut d = DrawList::default();
    w.draw(&mut d);
    d
}

#[test]
fn windows_are_lit_after_dark_and_not_by_day() {
    let lit = |hour: f32| drawn(&world(1, "near9", hour)).tagged("lit_window").count();
    assert!(lit(21.0) > 10, "a dark town at nine in the evening");
    assert_eq!(lit(12.0), 0, "lamps lit at noon");
}

#[test]
fn what_grows_on_the_banks_keeps_out_of_the_water() {
    let mut seen = 0;
    for start in ["near0", "near1", "near2", "near4", "near5", "fork1"] {
        let w = world(3, start, 12.0);
        for tag in ["growth", "tree"] {
            for c in drawn(&w).tagged(tag) {
                let Op::Sprite { pos, .. } = &c.op else {
                    continue;
                };
                assert!(!w.river.in_water(*pos), "{start}: a {tag} in the river");
                seen += 1;
            }
        }
    }
    assert!(seen > 300, "bare banks: {seen}");
}

#[test]
fn the_top_bar_has_room_for_the_fullest_stores_and_the_longest_name() {
    // A finished boat with a long purse, on its way to the lantern festival.
    let mut w = world(1, "near9", 12.0);
    w.purse.coins = 9999;
    let d = drawn(&w);
    let mut row: Vec<(f32, f32, String)> = d
        .commands()
        .iter()
        .filter(|c| {
            c.tag
                .is_some_and(|t| t.kind == "hud" || t.kind == "hud_coins")
        })
        .filter_map(|c| match &c.op {
            Op::Text { pos, text, .. } if pos.y == 14.0 => {
                Some((pos.x, pos.x + 8.0 * text.len() as f32, text.clone()))
            }
            _ => None,
        })
        .collect();
    row.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert!(
        row.len() >= 7,
        "five stores, the coins and what is next: {row:?}"
    );
    for (a, b) in row.iter().zip(&row[1..]) {
        // The marks before the numbers take ten pixels.
        assert!(a.1 <= b.0, "{} runs into {}", a.2, b.2);
    }
    assert!(row.last().unwrap().1 <= 640.0);
}

#[test]
fn the_bow_and_the_near_side_go_with_the_hull_wherever_it_is_built() {
    let w = world(1, "near1", 12.0);
    let d = drawn(&w);
    let hull = w.boat.hull_rect();
    let mut bow = 0;
    for c in d.tagged("prow") {
        if let Op::Rect { rect, .. } = &c.op {
            assert!(rect.x >= hull.right() - 2.0 && rect.right() < hull.right() + 12.0);
            bow += 1;
        }
    }
    assert!(bow > 20, "no bow: {bow}");
    assert_eq!(
        d.tagged("hull_side").count(),
        3 * w
            .boat
            .hull()
            .filter(|c| !w.boat.has(0, c.col, c.row + 1))
            .count()
    );
}
