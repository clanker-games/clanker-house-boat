# House Boat

A casual survival game on Clanker Engine: a houseboat drifts down an endless river, top down, and never goes back. Hook what floats by, build the boat wider and taller, keep the crew fed and rested, and pass the moments along the river. Leave it alone and it plays itself.

## Play

```
cargo play
```

`cargo play --resume` picks the voyage up where the window was closed.

To jump three hours into a voyage left to itself (mile 140, day 46, eight aboard, the boat grown and dressed), put the saved state where `--resume` looks:

```
mkdir -p out/live && cp saves/three-hours-in.json out/live/autosave.json && cargo play --resume
```

It was saved by this build; a later change to the world's shape may stop it loading.

Numbers for the pace, the crew and the boat are in `tuning.toml`.

## Controls

- **Up and down** (or W and S): steer across the river. Let go for 10 seconds and the helm goes to auto.
- **Right and left** (or D and A): speed the river up to two, four or eight times, and slow it down again. Build mode goes at the plain pace.
- **Click** something floating: throw a hook at it.
- **Point** at one of the crew: a card shows what they are doing and how fed, watered and rested they are. Point at something afloat to see what it is.
- **Enter**, or the BUILD button: build mode. Pick a piece from the bar (digit keys, the wheel or a click), click the boat to build (or move with the arrows and press **Z**), right click to take a piece off, **X** to change floor.
- **Z** outside build mode, or the LOG button: the voyage log, with the milestones reached and the notes found in bottles; up and down page through the notes. Z again or a click shuts it.
- **X** outside build mode, or the ANCHOR button: drop the anchor and hold still for up to a minute.
- Leave it for 30 seconds and a panel shows who is aboard and what each is doing; the crew steer, fish, hook and build by their own plan.

## Along the river

- **Landmarks:** ten in a lap of 20 miles, then round again further apart: the landing, a sunken barge, the floating market, the old lock, a low bridge, the heron colony, the lighthouse, the old mill, the rope ferry and the lantern festival, with fireworks after dark.
- **Afloat:** castaways and bottles with notes in them float by now and then, a dog is in the water around mile 6, and a paddle steamer overtakes every few miles.
- **Life along the way:** folk on the banks wave as you pass or fly kites, children swim on summer afternoons, ducks, deer, sheep, otters, kingfishers, summer dragonflies, lily pads and frogs by the water, bats at dusk, gulls drop onto the top floor's rail, and on fine days a hot air balloon may drift over or a regatta of little sailboats race past. Rainbows follow rain, shooting stars cross clear nights, and anglers sit out by lantern in little boats.
- **Seasons:** every four days. Summer storms bring lightning, autumn brings geese going south, leaves on the water, morning mist and bonfires on the banks at dusk, winter brings ice floes, slower fishing, scarves and woolly hats, a snowman on deck, skaters on frozen ponds, and on some clear nights the northern lights, and spring rain floods the river high, fast and brown.
- **The crew's own life:** of an evening they gather by a lantern for a fiddle tune, and once the stores are full they dress the boat with bunting, flower boxes, paint, a towed rowboat, a flag and a string of lights. Once a voyage, with six aboard and a second floor, two of them are wed on deck of a fine evening. Each has a birthday once a year, with cake and a party hat.

## For a look without playing

```
cargo sim run --set start=homestead --input "wait:3000" --shot end
```

Starts: `voyage` (the default), `homestead`, `auto`, `leaky`, `hungry`, and `near0` to `near9` for a boat just before each landmark (`near10` and up for the later laps). `--set day.weather=storm` and `--set day.start_hour=22` hold the weather and set the hour; `--set day.start_hour=200` starts on day 9, in winter. docs/design.md is the design, docs/plan.md what is built, and NOTES.md what changed for players.
