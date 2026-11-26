# Hushfold Library

A cozy first-person "tidy the magical library" game in Rust: books lie in piles
across a moonlit library. Gather armfuls, find each book's category, series and
volume slot, and file it. Lumens earned from filing buy abilities that make the
work progressively smoother, up to folded-paper familiars that carry and shelve
books wherever you post them.

Two libraries; a new game picks one, and there can be any number of saves of either:
- **The Hall**: one storey, ~11,700 books in ~2,300 series, two wings.
- **The Great Library** (in development): three storeys round a skylit atrium,
  twelve department rooms opened one by one, each laid out and furnished in its
  own way (an observatory under a painted sky, an alchemist's workshop, a
  glasshouse herbarium, a hearth room…), ~118,000 books, about nine hours.

Prebuilt Linux and Windows binaries are on the
[releases page](https://github.com/computer-whisperer/hushfold/releases), or build it yourself:

```
cargo run --release
```

On Linux, building needs the ALSA and udev headers (`libasound2-dev` and
`libudev-dev` on Debian/Ubuntu, `alsa-lib` and `systemd-libs` on Arch).

## Controls

| | |
|---|---|
| WASD / Shift | walk / hurry |
| Space | jump |
| Mouse | look |
| Left click | tap a book to take it · hold on a pile to scoop what is inside the ring · click a series run to file · touch what the crosshair rings (push a ladder, sit in a chair, put out a candle) |
| Right mouse (hold) | charge a toss, with an arc showing where it lands; release to throw every book you carry of the group you seek, or else of the active book's group |
| X (hold) | the same for your whole armful (a tap drops it just ahead) |
| F | seek the kind of the book or shelf you aim at: scoops take only those books, from any depth (Sifting Touch), and Echo marks where they lie; F again stops |
| R | the level you seek and toss at: category, or with upgrades department or series |
| 1–5 | cast a spell you have learned (the hotbar shows each one's recharge) |
| G | tap: post the familiar riding longest at the floor you aim at; hold: choose a shelver or a courier (move the mouse toward one) and see what it would do there, then let go to post it; at a posted one: take it back |
| Scroll, Q / E | cycle the active book |
| Tab | the Grimoire (upgrades) |
| M | music on/off (remembered) |
| F3 | frame rate and timings (remembered) |
| F9 | cheats, for trying late-game situations: lumens, every skill, lifting veils, shelving the library to a fraction, going to any room (not in Steam builds, which earn achievements) |
| F11 | fullscreen (remembered) |
| F12 | screenshot to `~/Pictures` (`%USERPROFILE%\Pictures` on Windows); a note says where it went. In Steam builds it is F2, as F12 is Steam's own screenshot key |
| Esc | pause: resume, settings, save and return to the title screen, or save and quit |

A gamepad plays it all, menus too (Xbox names; PlayStation and Nintendo pads are
named by their own labels in the prompts):

| | |
|---|---|
| Left stick / click it | walk / hurry (until the stick comes back to rest) |
| Right stick | look |
| A | jump |
| RT | take, scoop, file (as the left button) |
| LT | charge a toss (as the right button) |
| B | the armful toss (as X) |
| X / Y | seek / the level you seek at (as F / R) |
| LB / RB | cycle the active book |
| D-pad ◀ ▶ / ▲ | choose a spell / cast it |
| D-pad ▼ | post a familiar, or take one back (as G; held, the right stick chooses) |
| View / Menu | the Grimoire / pause |

In the menus the D-pad or left stick moves from one thing to the next, A presses,
B goes back, and LB / RB turn the settings' tabs. The prompts name the buttons of
whatever was touched last, keys or pad; unplugging the pad mid-play pauses the game.

The game opens on a title screen over the library played last: **Continue** plays
on there, **New Game** begins a fresh save of either library, and **Load** lists
every save (its library, books home, time played, when it was last played) to
open or delete. Progress autosaves every 20 s and on pause or quit. Saves live in
`$XDG_DATA_HOME/hushfold/saves/` on Linux and `%APPDATA%\hushfold\saves\` on
Windows, one file per game; settings are in `settings.json` beside the folder.
**Settings** (on the title and pause screens) has three tabs: Video (fullscreen,
field of view, head bob, brightness, interface size, frame rate), Audio (output,
master, music on/off and its volume, effects and ambience) and Controls (look speed,
invert vertical look, and every control, the pad's while it is in hand). Each applies as it changes. The sound plays
on the system's output unless another is chosen; on Linux the game is a stream of
the sound server (PulseAudio, or PipeWire's stand-in), so a mixer lists it and can
move it too.
Saves from before the list (`save.json` for the Hall, `great.json` for the Great
Library) are copied into it the first time a version with it runs, and left where
they were.

## How filing works

- Each category owns three bookcases on one side of an aisle (in the Great
  Library four to six, laid out as its room has them: rows, wall cases, alcoves);
  the sign and lantern above the middle case name it. Where a category's cases
  stand in two parts (either side of a nave, a door or a window), each part has a
  sign of its own, giving the part's letters under the name, and the Observatory's
  ranges say at their nave ends what is down either side. With Signposts, signs of
  categories you carry show through the stacks, marked "other side" when their shelves face
  away from you; one in plain view is only marked, or named above its board when
  too far off to read. Lanterns brighten with progress and burn in the category's colour once it is
  complete.
- Within a category, series are alphabetical (ignoring leading articles), top
  shelf to bottom, left to right. Shelf edges carry their letter ranges.
- Empty slots show as faint outlines in the series' colour; with Kindred Glow,
  outlines of series you are carrying glow (at its last level with a glint
  sweeping through them). While you carry books, a quiet line below the crosshair
  says where the active book goes: its category and the start of its shelf's
  letter range ("Astronomy · Al"; its room too, when you are outside it), to read
  against the shelf you look at, whose tip gives its range. The arms card (bottom
  left) gives the same with the department. Click anywhere on a series'
  run to file a volume you carry; it flies to its exact slot.
- The Hall's East Wing is veiled until 40% of the West Wing is home. In the
  Great Library the second room is veiled until a quarter of the Observatory's
  books are home, and each room after it until half the books of the rooms opened
  before it are home (the Map Room and the Chronicle Hall open together); a
  department's books start in its own room, the atrium or rooms that open earlier.
  Colour tells a book's department there, and the spine pattern its category.
- Upstairs, and in the Bestiary, rooms ask something of their own: two open
  together, each heaped with the other's books, some of them heavy folios; one
  holds another's songs; a ward quiets magic until its room is put in order;
  stopped clocks hold books in the air until the series on their faces are filed;
  a draught bends what you toss; one room's books were left all over; and some
  books won't sit still. Each room says what it asks when you first step in.
- Books are loose: they lie where they fall, piles slump when you pull books
  out from underneath, and tossed books tumble, bounce off the furniture and
  land in a scatter. Toss a category's books toward its shelves to pre-sort a
  pile, then gather the heap you made.
- Wading through heaps slows you, more the deeper they are (knee-deep, to about
  half), and you can't jump far out of them; a chest-high heap can't be walked
  into. Clearing the heaps in your way frees your feet.

## Upgrades

The Grimoire groups them by what they help with; each library offers the ones
that fit it. A skill you've learned can be turned down to a lower level, or off,
from its entry ("In use"), and back up, freely; learning its next level puts it
all back to use.

- **Reading**: Signposts (signs of the categories you carry show through the
  stacks), Kindred Glow (the runs of series you carry glow: on the case in front
  of you, across the room, everywhere), Sort Sense (the exact slot pulses and a
  compass points the way: in the book's room, then anywhere), Wayfinding (the
  way to the book's room), the Seeker's Lens (what you seek glows). Before them,
  read the signs, the letter ranges on the shelf edges and the titles.
- **Moving**: Sifting Touch (seek a kind of book and scoop only it), Sweeping
  Hands (every scoop reaches wider), Broad Strokes and Fine Fingers (seek by
  department, by series),
  Long Toss, Homing Toss (a book you toss that lands in front of its own shelf,
  near its slot, slips into it), Lodestone Grasp (long reach).
- **Filing**: Deeper Arms (6 → 96 books, 192 in the Great Library), Swift
  Slippers, Tidy Arms (self-sorting armful, nearest home first), Series Bundle
  (file a whole series at once), Shelving Aura (books drift home as you pass in
  front of their shelves).
- **Familiars**: folded-paper birds that ride with you until you post them. A
  shelver (a crane) files the books lying near its post whose shelves are close
  by; a courier (a swift) carries books lying near its post to a shelver that can
  file them, or to their room. Familiar Wings makes them faster and stronger.
- **Spells**, each on its own recharge: Glimpse (for a few seconds every series
  you carry glows, and a marker shows each through the walls), the Gathering
  Charm (Great Library: a heap you aim at streams to the great heap in the
  atrium, where couriers can carry it on to the rooms), Echo (the heaps holding
  the kind of book you seek are marked through the walls), Summon Series (loose
  volumes of the active book's series fly to your arms, or of the series you seek,
  sorted by series, so even a series none of which you hold), Shelving Rush (for a
  few seconds, books you carry near their slots fly home as fast as you pass, from
  in front of their shelves).
- A familiar with nothing to do for two minutes comes back to your shoulder by
  itself.
- Your familiars show in the armful's panel, a crane for each shelver and a swift for
  each courier, filled while riding and outlined once posted. Holding G shows, before
  you post one, what it would do there: a ring round the spot as far as it gathers, a
  mote over each book it would take, and the case sides a shelver can reach (traced in
  its colour) or where a courier would carry them (marked, with how many), with the
  counts under the crosshair. Aim at a posted familiar for the same, and what it is
  doing now. The Grimoire gives each familiar's numbers at the Familiar Wings in use.

## Things to touch

Aim at something you can touch and the crosshair becomes a ring; a click does the
rest. Library ladders roll along their rails, reading chairs and armchairs can be sat
in, every candle and lamp within reach put out and lit again, and every room has toys of its own: the
Observatory's telescope to look through and its orrery's crank, the Map Room's globe to
spin, the Music Room's harp, harpsichord and chimes to play, a cat by the Hearth
Library's fire once its room is in order, and more. Some answer a thrown book too
(lanterns in the atrium's well, chimes, banners, armour) or a walk past. A **recall
bell** (the atrium's ground floor, the Hall's reading room) calls every posted familiar
home, and a **plan of the library** on each storey shows every room, how much of it is
home, and where you are.

## Technical notes

- wgpu 29 + winit 0.30 + egui 0.34. Everything is instanced: unit boxes, and
  meshes fitted to the box (turned, extruded or swept, made by the library as it
  is generated: gears, dials, rings, jars), with procedural materials (wood grain,
  spines with patterns and volume numerals, paper edges, planks, stone, marble,
  brass, glass, flames, mist, fretwork, a night sky) selected per instance in
  `src/shader.wgsl`. Gears turn, pendulums swing, clocks keep time, lanterns and
  candles float, banners and drapes stir and ladders roll when pushed, posed each frame
  (`src/library/motion.rs`); each department's room has its own light and fog.
- Up to 64 point lights in a forward pass (the nearest), 4× MSAA HDR, a 6-level
  bloom chain and ACES tonemapping. Held books are drawn in a second pass with
  cleared depth so they never clip into shelves.
- Books lying still and the outlines of empty slots live in chunks of space on
  the GPU, re-uploaded only when something in a chunk changes; chunks out of
  view are skipped.
  CPU frame time is ~0.15 ms in the Hall and ~0.75 ms in the Great Library
  (~360 and ~185 fps unpaced at 1864×2088 on an RX 6900 XT, measured before
  the visual pass, which added 8–19% GPU time and no CPU time).
  `HUSHFOLD_UNPACED=1` renders without compositor pacing for benchmarking.
- Signs and shelf labels are lettered in the world (`src/text.rs`): glyph quads
  from a signed-distance atlas of the faces built into the game (Cinzel for the
  library's own lettering), lit like the boards they're on. The same atlas letters
  the books, each series in a typeface of its binding's day, from Garamond and
  Caslon on calf to Victorian faces on cloth and textura or fraktur on vellum. The
  HUD is set in Libre Caslon Text.
- All audio is synthesized, nothing loaded (`src/audio.rs`, `src/audio/`): the
  effects' clips on a thread at startup, the rest as it plays. Effects that
  happen somewhere (books filed, books landing, fires, familiars' wings) are
  heard from there; each place has its own ambience, crossfaded as you walk
  (`src/game/sound.rs` tells the mixer where you are); the music is composed
  afresh piece by piece, with quiet between pieces, and chimes are played in its
  key. `HUSHFOLD_SOUND_DIR=dir cargo test --release export_sounds -- --ignored`
  writes every sound to WAV files. It reaches the speakers through the sound
  server on Linux (the game speaks its protocol itself) and through cpal elsewhere,
  or where there is no server (`src/audio/output.rs`; `HUSHFOLD_AUDIO=device`
  takes the cpal way on Linux too).
- Loose books use semi-physics (`src/loose.rs`): ballistic flight with spin,
  bounces off furniture, and a 4 cm heightfield per floor that landing books
  settle onto, sliding downhill while the support is steeper than they rest on.
- The world is deterministic from a seed, so a save is ids, counters and the
  poses of books that have moved from where they started.

## Development

- `cargo test --release`: generation invariants, pile physics (nothing floats or
  sinks after books are pulled out; tosses land in the open), save round-trip,
  audio sanity.
- Pacing: `cargo test --release pacing -- --ignored --nocapture` plays each
  library headless with the pacing bot (`HUSHFOLD_PATH=reading|hands|familiars|filing`
  makes it favour one tech path; `HUSHFOLD_BASICS=1` lets every path buy carrying,
  walking and the reading basics at face value). Skill costs are fitted to the purchase schedules
  in `tuning/` (the order and minute each purchase should come) with
  `tuning/retune.py`; see its header.
- Scripted runs for screenshots, clips and smoke tests:
  `promo/shoot.sh script.txt out` runs one in a headless sway of its own (no window,
  data kept apart), or by hand
  `HUSHFOLD_UNPACED=1 HUSHFOLD_SCRIPT=script.txt HUSHFOLD_SHOT_DIR=out cargo run --release`.
  Scripted runs use a fixed 60 Hz step and default settings, and keep their saves
  apart from the player's: in `HUSHFOLD_SCRIPT_DATA` if set, else a temporary
  directory. They play no sound: theirs is made in step with their frames, for
  their clips (`HUSHFOLD_AUDIO=server|device` plays it, to try the outputs;
  `HUSHFOLD_AUDIO=none`, in any run, makes none at all). They start playing a fresh, unsaved Hall unless `HUSHFOLD_LIBRARY=great`. Commands
  (one per line): `pose x y z yaw pitch`, `wait frames`, `glide x y z yaw pitch
  frames` (the camera eased to a pose, for stills), `go x y z|pile [x z]|slot|familiar
  i [hurry]` (walk there, round the furniture, as a player would: to a spot beside the
  pile nearest, or nearest x z; before the active book's slot; a little way off a
  familiar), `aim x y z|pile [x z]|slot|familiar i|ahead|off [slow]` (keep the eyes on
  it, as a hand on a mouse would; `slow`: looking round, a part of the way at a time),
  `until there|aimed|near m` (wait for the walk, the eyes, or the walk's end within m
  metres), `click` (a tap), `press` / `release` (hold and release the left button),
  `cycle n`, `charge [all]` / `throw` (hold and release the toss; `all`: the armful toss, X), `seek`, `regroup`,
  `post [hold|release]` (G tapped, or held down until released), `cheat lumens
  n|skills|veils|shelve fraction|goto [department]`, `facepile`, `faceslot`, `facefam
  i`, `faceperch i` (familiar i's perch), `lookat x y z dist`, `touch word` (the
  nearest thing to touch whose name holds the word, as a click), `facetouch word`,
  `things` (those within 20 m, listed), `fill category fraction`,
  `take category n`, `unveil`, `library [hall|great]` (a fresh, unsaved one), `grant lumens`,
  `buy <Upgrade>`, `screen title|new|load|intro|play|pause|grimoire|cheats|plan|settings [title]`,
  `tab video|audio|controls` (the settings screen's), `set name value` (a setting,
  named as in `settings.json`, for this run), `outputs` (the sound's outputs as
  last listed, and list them again),
  `act continue|new hall|new great|open n|delete n|title` (as the menus do; `n`: the
  nth save listed), `pad press|release a|b|x|y|lb|rb|lt|rt|ls|rs|view|menu|up|down|left|right`,
  `pad stick left|right x y`, `pad kind xbox|playstation|nintendo` (a gamepad, as a
  player's would play), `steam overlay` (Steam's overlay, in a Steam build run with
  `HUSHFOLD_STEAM=1`), `stats on|off`, `hud off|on` (nothing drawn over the stacks),
  `shot name`, `record name` … `stop` (a clip from that frame: `name.mkv`, through
  ffmpeg, and its sound, `name.wav`), `print` (includes where a charging
  toss would land), `printactive`, `quit`. `fill` and `take` pull books from
  anywhere in the piles, which then settle.

## Steam

Steam's builds are made with `--features steam` (steamworks-rs); other builds don't
link Steam at all.

- The Steamworks ids are set in one place, `steam/ids.env`: the app id the game is
  built with (480, Valve's test app, until Hushfold has its own) and the depots'.
- The game starts Steam before its window (`src/steam.rs`). With Steam not running, or
  with `HUSHFOLD_STEAM=0`, it plays as it always has. Scripted runs start it only with
  `HUSHFOLD_STEAM=1`, as their cheats would unlock achievements on the account.
- Steam's overlay pauses play. The 24 achievements (`src/achievements.rs`: first book,
  series and category home; the Hall's East Wing opened and the Hall finished; each
  room and storey of the Great Library and all of it; a first familiar, Deeper Arms at
  its last level, every skill a library offers) are read from the game as it stands,
  every two seconds, so a save played without Steam unlocks what it earned the next
  time it is played with it. Their API names, display names and descriptions are in
  that file, to be registered in Steamworks. Steam builds have no cheat window.
- Saves for Steam Cloud: `saves/*.json` in the data directory (`%APPDATA%\hushfold`
  on Windows, `$XDG_DATA_HOME/hushfold` on Linux), and `settings.json` beside it.
- `steam/build.sh [-p] [linux] [windows]` makes both release builds in containers
  (podman or docker) and lays them out for SteamPipe in `target/steampipe`: Linux
  built in Valve's SDK for the Steam Linux Runtime 3.0 (sniper), the runtime Steam
  runs it in, on the Steam Deck too; Windows with MinGW-w64; each with the Steamworks
  library beside the game and its `THIRD-PARTY-LICENSES.txt` (the Windows one also
  gives MinGW-w64's runtime, built in there); and the app's and depots' build scripts, from
  `steam/*.vdf.in`. It uploads nothing: it ends with the `steamcmd` command that
  would (`-p` makes that a preview, which uploads nothing either).

## Store art

`promo/` makes the store page's pictures, all from scripted runs (so they are the
same each time) and none of it by hand:

- `promo/shots/hall.txt` and `promo/shots/great.txt`: the screenshots, from a new
  Hall to rooms of the Great Library half in order.
  `promo/shoot.sh promo/shots/hall.txt out` (and `-l great` for the other); `-s
  3840x2160` for art cut from them.
- `promo/clips/*.txt`: gameplay clips for a trailer, each a few seconds, with their
  sound. `promo/clip.sh promo/clips/hall-filing.txt out` records one (ffmpeg) and
  makes `out/hall-filing.mp4`.
- `promo/logo/make.py`: the logo (the name in Cinzel, set as outlines, under a
  folded-paper crane alighting on a book), as SVGs beside it, and PNGs at the
  store's and icons' sizes.
- `promo/capsules.py shots out`: drafts of Steam's capsules (header, small, main,
  vertical, library, the library hero and page background) from 4K screenshots
  and the logo.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

The crates built into the game, and their licences, are listed in the
`THIRD-PARTY-LICENSES.txt` that release builds carry, made by
[cargo-about](https://github.com/EmbarkStudios/cargo-about) from `about.toml` and
`about.hbs` (`cargo about generate about.hbs`).

The fonts built into the game are each under the SIL Open Font License 1.1; each
family's licence and where it came from are in `assets/fonts/<Family>/` (and in
`fonts/` in the release archives). Most are subsets made by
`assets/fonts/subset.py`; IM Fell English, UnifrakturMaguntia and Uncial Antiqua
reserve their names and are built in unmodified.

- Book titles: EB Garamond, Cardo, IM Fell English, Libre Caslon Text, Ibarra Real
  Nova, Castoro Titling, Baskervville, Bodoni Moda, Old Standard TT, Coustard,
  Goudy Bookletter 1911, Sorts Mill Goudy, Texturina, UnifrakturMaguntia, Uncial
  Antiqua.
- Signs and shelf labels: Cinzel.
- The HUD: Libre Caslon Text, and Noto Sans Symbols 2 for its symbols.
