# House Boat

A game on Clanker Engine, a 2D engine in Rust made for AI agents: everything is code or plain data, and every frame can be run, read, drawn and checked headless. A houseboat drifts down an endless river, top down; docs/design.md is the design and docs/plan.md the milestones and their status.

## Tools

- Clanker Engine, at `../clanker-engine`, used by path. Its guide, `../clanker-engine/docs/guide.md`, is how to make a game with it: read it first. The reference docs it links, and the source of its crates, are there too. Nothing else in that repository is about making a game.
- `cargo sim`, `cargo play` and `cargo ship`, the engine's tools for this game, in `tools/`.
- Rust 1.99.0, pinned by `rust-toolchain.toml`.
- No other crates in the game: a test fails if `[dependencies]` holds anything but `engine` and `serde`.

## The project

- The canvas is 640×360. The window scales it ×2. The river flows left to right: +x is downstream.
- The origin is top-left, +x is right, +y is down. Units are pixels and seconds.
- The game steps at a fixed 60 Hz. Frame 0 is the state after `new`, frame N the state after N steps.
- `src/lib.rs` is the game, a `World` that implements the engine's `Game`, whose `NAME` is `house_boat` and `TITLE` `House Boat`. `tuning.toml` holds its tuning.
- Project map: `river.rs` the river from the seed (reaches, regions, rocks, current); `boat.rs` the boat as a grid of cells on floors, its drift and the autopilot; `draw.rs` land, water, weather and the HUD; `nature_draw.rs` trees, rocks, what grows on the banks, the banks' edges and the river's depths; `country_draw.rs` houses, their lit windows and the fields; `boat_draw.rs` the boat; `figure_draw.rs` how a person looks, aboard or ashore; `flotsam.rs` floating things, hooks and popups; `stores.rs` goods and their caps; `build.rs` costs, where pieces may go, build mode and the crew's building plan; `plans.rs` pieces marked out and not yet built: the goods set aside for them, what the crew have carried and done, and where to stand to work on one; `crew.rs` the crew: needs, jobs, walking on the grid and up stairs; `chores.rs` what they do when nothing presses, chores from the state of the cells and pastimes, and `chores_draw.rs` how those look; `weather.rs` the day's weather and the light of the hour; `landmarks.rs` where the landmarks stand and their state; `landmarks_draw.rs` how they look; `menu.rs` the menu Esc opens, the boat cut open which the owner picked on 2026-12-31 (the engine's A201): a floor for each row, the lamp lit on the one chosen, floors of barrels under fewer rows, and the log's page (`menu::log`) on a landing, which with the bar and the water hides the HUD's words in the dimmed frame under it (`cargo sim run --menu --shot end` pictures it, `--menu settings` its settings); `save.rs` what a save keeps and how it loads; `lessons.rs` the first-trip lesson; `wildlife.rs` ducks, deer, sheep, fish, birds, fireflies and moonlight, drawn from the seed and kept nowhere; `pet.rs` the ship's dog; `cat.rs` the boat's cat, what it likes at which hour and how it looks; `shore.rs` berry bushes and reed beds on the banks, from the seed, and which were picked; `fares.rs` passengers and parcels: who waits at each town from the seed, coming aboard, living there, what they do for the boat and what they pay, and `fares_draw.rs` how they and their page look; `friends.rs` old passengers: their letters, how those look, coming back and staying for good; `growth.rs` what each of the crew has practiced, who does what best, and friendships, and `growth_draw.rs` the bubbles of a talk and the crew's page; `cooking.rs` what the food is made of, the dishes and the good they do, the potful and who comes for a bowl, and `cooking_draw.rs` the pot, the bowls and the page; `wishes.rs` what each of the crew would love, how it comes true and the thought it shows in; `comforts.rs` the coop, the bookshelf, the bath and the flowers: whose plans which town sells, what they do, the hens and the butterflies; `tales.rs` the tales told by the lantern and their pictures; `midwinter.rs` the tree on deck once a year and the presents round it; `pairs.rs` rooms that work together, worked out from where the pieces stand, and `pairs_draw.rs` the chains in build mode and the boat's page; `traffic.rs` the paddle steamer that overtakes: when it may come, its lane past the boat, and how it looks; `assets/sounds.toml` the sounds; `scenarios.rs` starts for tests (`--set start=auto|homestead|comforts|leaky|hungry|town0|fares0|near0..near9`, or any landmark number for later laps, and `--set day.weather=storm` to hold a weather); `colors.rs` the colors, `assets/palette.txt` the ground ramps (at most 32 colors).
- The sprites are `assets/art.png` and `assets/art.sprites`, both made by `python tools/art/make.py` (nothing but Python): trees and rocks worked out from noise, the boat's rooms in `tools/art/rooms.txt`, small things aboard in `tools/art/things.txt` and what grows on the ground in `tools/art/ground.txt` as rows of keys. Change the art there and run it, never the made files. Its colors come from `src/colors.rs`. The light falls from the top left, and things show their near side, to the south, under their top.
- The buttons are `left`, `right`, `up`, `down`, `a`, `b` and `start`. In the window: arrows or WASD, Space or Z for `a`, X for `b`, Enter for `start`. Game code reads `Input`, never keys. Name a button in the game's text as `{a}`, `{b}` or `{start}`, never as a key, so a player on a gamepad reads its own buttons; a line of what the buttons do is the engine's `HintBar` ("Teaching the controls" in the engine's docs/guide.md). A tutorial is the engine's `Lesson` steps and `Lessons` in the state ("Lessons" there), never hand-made flags.
- The mouse is read only by a game that sets `Game::POINTER`: then `Input` has the left, right and middle buttons and the pointer in canvas pixels, and scripts write it as `mouse_left@120,40`. A game that turns its view with the mouse sets `Game::LOOK` instead, never both: the window holds the mouse, `input.look` is how far it moved in the step, there is no pointer, and scripts write a move as `~dx,dy`. The guide has the rest.
- `tests/menu.rs` checks the menu's words, its numbers and what it covers: a new panel or button of the HUD goes where the menu hides it.
- `tests/dependencies.rs` checks the dependencies, and `tests/world.rs` the assets, the palette, determinism, restore, the downstream-only rule and the autopilot.
- `Cargo.toml` pins the engine's commit in `[workspace.metadata.engine] rev`, and `.github/workflows/ship.yml` builds the game on GitHub for Windows, Linux and the browser from it.
- `NOTES.md` is what changed for the players, which each release carries and the launcher and the games page show: a draft under `# Next`, then each release's notes, newest first. The guide's "Release notes" has its shape.

## Working rules

- Change only this folder. The engine is read-only.
- Check the engine's API against its guide and source, not memory.
- Ground drawn by `ground` lines starts from one main tone that covers about three quarters of each kind, as the guide's "Ground" shows: `JOO` or `JOa`, not `JO`, which splits it half and half and reads as camouflage.
- Write tests with the code. A feature without a headless test is not finished.
- Keep tool output short by default, because it lands in an agent's context. Write full dumps to files.
- `cargo test` and `cargo lint` both pass when the work is done.
- Stage files by name and never throw away changes that are not yours: another session may be working here. `.claude/settings.json` denies the commands that would, `git add -A` and `git reset --hard` among them, and the reads of the owner's sign-in tokens.
- A change a player would notice adds its line under `# Next` in `NOTES.md`, in the player's words, in the commit that makes it. Before a release is tagged, `cargo ship notes TAG` makes the draft that tag's notes: commit it, then tag.

## Environment

- Windows 11. The default shell is PowerShell.
- The folder is a git repository on branch `main`.

## Commands

- `cargo test`: every test of the game.
- `cargo lint`: clippy on the game and its tools with warnings as errors. It enforces the bans that keep game code deterministic.
- `cargo sim run --input "right:40 right+a:20"`: run a script headless. It prints the frames and the hash, and writes the state, the events and the replay in `out/sim`. `--get PATH` prints one field of the end state, `--events all` the events.
- `cargo sim run --input "right:40" --shot end`: the same with a ×2 PNG of the end frame in `out/sim`. `--sheet every:10` puts up to 16 frames on one sheet, and `--pick X,Y` names every draw command that wrote that pixel.
- `cargo play`: the window, to play. R resets, F12 bookmarks the frame on screen, Esc quits. It applies edits to `tuning.toml` and the asset files as they are saved. An agent that opens it gives it `--out out/test/NAME`.
- Saving: when the game first saves, set `const SLOTS: u32 = 3;` and give `fn summary`, so the shipped player opens on a title screen with `Continue`, `New game`, `Load` and `Delete` (the engine's A147, "Save slots and the title screen" in its guide).
- `cargo sim assets` draws every sprite and map on one sheet, `cargo sim sound NAME` writes a sound as a WAV and a picture, `cargo sim check` and `cargo sim fuzz` check runs, and `cargo sim search` finds input that reaches a goal. `cargo sim run --help` lists every flag, and the guide has the rest.
- `cargo ship`: the game for people without Rust, in `out/ship`: a zip for this machine and a zip of the web page for itch.io. `cargo ship serve` plays the web page on localhost, and `cargo ship pin` pins the engine's commit for CI. The guide's "Shipping" has the rest.
- `python ../clanker-engine/scripts/sound_pick.py "a big dog barking once" --animal dog`: an animal's sound, cut from the engine's library of recordings that are free to use and ordered by the ear; `open` gives the owner a page to click each clip and pick one; `take CLIP ASSET` puts one in the game with its credit in `CREDITS.txt`, which `cargo ship` ships. An animal is a recording, never layers or sfxr. The guide's "Sound" has the rest.
