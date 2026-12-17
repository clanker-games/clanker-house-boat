//! The game as a whole: assets, palette, determinism, saving and restoring, and
//! the river's one rule: the boat only ever goes downstream.

use std::path::Path;

use engine::assets::check_folder;
use engine::prelude::*;
use house_boat::{Tuning, World};

fn tuning(start: &str) -> Tuning {
    Tuning {
        start: start.into(),
        ..Tuning::default()
    }
}

fn run(seed: u64, start: &str, script: &str) -> World {
    let script = Script::parse_inline(script).expect("a valid inline script");
    let run = Run::<World>::new(seed, tuning(start), script);
    let mut runner = run.runner();
    runner.run_to(run.end());
    runner.into_state()
}

#[test]
fn the_assets_folder_is_the_asset_list_and_it_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    if let Err(problems) = check_folder(&folder, World::ASSETS) {
        panic!("assets:\n{problems}");
    }
}

#[test]
fn colors_rs_matches_the_palette_file() {
    let palette = include_str!("../assets/palette.txt");
    let colors = include_str!("../src/colors.rs");
    for line in palette.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        if words.len() != 3 || line.starts_with('#') || words[0] == "ramp" {
            continue;
        }
        let name = words[1].to_uppercase();
        let hex = words[2].trim_start_matches('#').to_lowercase();
        let want = format!("pub const {name}: Color = Color::hex(0x{hex});");
        assert!(
            colors.contains(&want),
            "colors.rs lacks `{want}`; regenerate it from palette.txt"
        );
    }
}

#[test]
fn a_run_is_deterministic_and_restores() {
    let script = Script::parse_inline("wait:200 down:40 wait:300 up:60 wait:400").unwrap();
    let run = Run::<World>::new(3, tuning("voyage"), script);
    check_determinism(&run).expect("same seed and input, same world");
    check_restore(&run).expect("a saved state restores to the same run");
}

#[test]
fn the_boat_never_moves_upstream() {
    let script = Script::parse_inline("wait:100 down:200 up:300 wait:2000").unwrap();
    let run = Run::<World>::new(5, tuning("voyage"), script);
    let mut runner = run.runner();
    let mut last = runner.state().boat.pos.x;
    for _ in 0..2600 {
        runner.step();
        let x = runner.state().boat.pos.x;
        assert!(x >= last, "the boat went upstream: {last} -> {x}");
        last = x;
    }
}

#[test]
fn the_autopilot_keeps_the_boat_in_the_water_for_twenty_minutes() {
    for seed in [1, 2, 7, 11] {
        let script = Script::parse_inline("wait:72000").unwrap();
        let run = Run::<World>::new(seed, tuning("auto"), script);
        let mut runner = run.runner();
        let mut worst = 0usize;
        for i in 0..72000 {
            runner.step();
            if i % 30 == 0 {
                let w = runner.state();
                let outside = w
                    .boat
                    .hull()
                    .filter(|c| !w.river.in_water(w.boat.cell_rect(c.col, c.row).center()))
                    .count();
                worst = worst.max(outside);
            }
        }
        let w = runner.state();
        assert!(worst == 0, "seed {seed}: a hull cell went onto land");
        assert!(
            w.miles >= 6,
            "seed {seed}: only {} miles in twenty minutes",
            w.miles
        );
    }
}

#[test]
fn the_first_frame_draws_without_panicking() {
    let world = run(1, "voyage", "wait:2");
    let _ = render(&world, Overlay::Off);
}
