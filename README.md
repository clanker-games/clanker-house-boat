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
- **Click** something floating: throw a hook at it.
- **Point** at one of the crew: a card shows what they are doing and how fed, watered and rested they are. Point at something afloat to see what it is.
- **Enter**, or the BUILD button: build mode. Pick a piece from the bar (digit keys, the wheel or a click), click the boat to mark a piece out (or move with the arrows and press **Z**), right click to take a piece off, **X** to change floor. To go up, put STAIRS on the deck, press **X** (or click the FLOOR 1 tab) and lay FLOOR over the stairs, then out from there. Shut build mode and the crew carry the goods from the crates to each outline and build it up bit by bit.
- **Z** outside build mode, or the ROD button: fishing. Hold to wind up the cast and let go; wait through the nibbles for the bite, press to strike, then hold to reel and let go when the line runs tight. The fish book keeps every kind and the biggest of each.
- **Shift**, or the BOOK button: the voyage book. It opens on the river map, the next eight miles with each fork's two ways; up and down (or a tap on a way) pick the way round the next island. Left and right turn to the log, with the milestones and the notes from bottles, the fish book, and the TOWN page with what the next town pays and what it sells (the chandler's looks, the shipwright's fittings, a supper and fireworks), where up and down pick and Z or a tap buys at the quay, and the FARES page with the passengers and parcels aboard and waiting, the CREW page with how good each is at what and their friends, the COOK page with the larder and the recipes, where Z or a tap asks for a dish, and the BOAT page with the rooms that work together; the tabs take a click or a tap. Shift again or a click outside shuts it.
- **X** outside build mode, or the ANCHOR button: drop the anchor and hold still for up to a minute. Beside berry bushes, a stand of trees or a reed bed the button reads MOOR: X ties up, and the crew go ashore to pick, chop or cut and carry it back; X again (LEAVE) calls them back, and the boat casts off once all are aboard.
- **On a phone**, the engine draws a controller: the d-pad, A for the rod, B for the anchor, Start for build mode and a Shift button for the book. A tap points and clicks, so it hooks a floating thing or shows a crew card.
- Leave it for 30 seconds and a panel shows who is aboard and what each is doing; the crew steer, fish, hook, stop at the bank to gather, walk into town to sell, and build what you marked out. They ask for what the boat lacks; growing it is yours.

## Along the river

- **Landmarks:** ten in a lap of 20 miles, then round again further apart: the landing, a sunken barge, the floating market, the old lock, a low bridge, the heron colony, the lighthouse, the old mill, the rope ferry and the lantern festival, with fireworks after dark.
- **Forks:** five times a lap the river splits round a long wooded island and meets again below it. Each way favors one good (a timber run, a wreck channel, an orchard reach, a reed cut, a spring channel or a fishing hole), and halfway down it something waits that comes aboard once.
- **Towns:** five a lap on the banks between the forks, each paying three times the going rate for two goods. The boat ties up at the quay and the crew walk in to sell what is spare, and your coins buy looks at the chandler's (a bell, a weathervane, lanterns, a swan and hull paint), fittings at the shipwright's in three grades (rods, hook ropes, copper on the hull, rain canvas), a supper for the crew and fireworks for the next fine night.
- **Passengers and parcels:** folk on the quays want a ride to a town further down, and parcels want carrying there. Each passenger needs a guest bunk and each parcel a crate; they come aboard by themselves, live with the crew, help a little by their trade, and pay on arrival with a tip for a good trip. After a good trip they write a letter, come again, and may even stay as crew if a bed is free.
- **Tolls:** the lock, the low bridge, the ferry and one way round most forks take dues priced by the size of the hull. The map shows the toll way. A purse too short to pay is waved through; nothing holds the boat for want of coins.
- **The angling match:** at the floating market every fish caught aboard for six hours, by the rod or the crew, is weighed against the market's best, for sailcloth and tools.
- **Afloat:** castaways and bottles with notes in them float by now and then, a dog is in the water around mile 6, and a paddle steamer overtakes every few miles. A cat walks up the plank at a town from the third one on.
- **Life along the way:** folk on the banks wave as you pass or fly kites, children swim on summer afternoons, ducks, deer, sheep, otters, kingfishers, summer dragonflies, lily pads and frogs by the water, bats at dusk, gulls drop onto the top floor's rail, and on fine days a hot air balloon may drift over or a regatta of little sailboats race past. Rainbows follow rain, shooting stars cross clear nights, and anglers sit out by lantern in little boats.
- **Seasons:** every four days. Summer storms bring lightning, autumn brings geese going south, leaves on the water, morning mist and bonfires on the banks at dusk, winter brings ice floes, slower fishing, scarves and woolly hats, a snowman on deck, skaters on frozen ponds, and on some clear nights the northern lights, and spring rain floods the river high, fast and brown.
- **The crew grow:** each gets better at what they do, most of all what they take to by nature, and whoever is best at a job tends to do it. They make friends over cards, talks and work, and friends work faster side by side.
- **Wishes:** each of the crew would love something, such as a bath, a quiet bed or a pike on their line. It shows in a thought over them, and when it comes true they are glad for days.
- **Meals:** twice a day someone cooks a potful of what there is, and everyone sits down with a bowl. Each of the twelve dishes does them some good for half a day; recipes come from the towns, from cooks who ride along, and from a crew member who gets good at the stove.
- **Rooms that work together:** twelve pairs of pieces do more side by side: a stove by a table, a planter by a barrel, a workbench by a woodpile, and beds away from the noise. Build mode draws a chain between them.
- **Pieces from plans:** the towns' shipwrights sell the plans of a hen coop, a bookshelf, a bath and a flower box. After that the crew can build them.
- **The crew's own life:** of an evening they gather by a lantern for a fiddle tune, and once the stores are full they dress the boat with bunting, flower boxes, paint, a towed rowboat, a flag and a string of lights. Once a voyage, with six aboard and a second floor, two of them are wed on deck of a fine evening. Late in the evening one of them tells a tale, in pictures over their head. Each has a birthday once a year, with cake and a party hat, and at midwinter there is a small tree on deck with a present for everyone.

## For a look without playing

```
cargo sim run --set start=homestead --input "wait:3000" --shot end
```

Starts: `voyage` (the default), `homestead`, `auto`, `leaky`, `hungry`, `town0` for a boat just before the first town and `fares0` for one with two guest bunks, and `near0` to `near9` for a boat just before each landmark (`near10` and up for the later laps). `--set day.weather=storm` and `--set day.start_hour=22` hold the weather and set the hour; `--set day.start_hour=200` starts on day 9, in winter. docs/design.md is the design, docs/plan.md what is built, and NOTES.md what changed for players.
