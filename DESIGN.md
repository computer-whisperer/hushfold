# Hushfold — design notes

A first-person "tidy the magical library" game. Rust, wgpu 29 + winit 0.30 + egui 0.34.
Performance is a design pillar: books lying still are kept in chunks of space on
the GPU and re-uploaded only when something in a chunk changes; per frame the CPU
only compares each book's state with what its chunk was built from.

## Fantasy
A moonlit, dust-mote library. Two wings of freestanding double-sided bookcases
around a central reading room with a chandelier. Piles of books everywhere.
Each category's lantern lights up (in its colour) when the category is complete,
so the hall gets visibly brighter and more colourful as you sort.

## Book model
- 16 categories (colour family, vocabulary), 8 per wing.
- Series: 1–12 volumes, shared colour/pattern/trim/height and binding. Volume numbers
  on the spine (roman on leather and vellum, arabic on cloth and boards), none on a
  single volume.
- Bindings (`catalog::Look`, drawn from a random stream seeded by the title, never
  generation's, so how books look never moves one): full leather over raised bands,
  half leather with marbled sides, publisher's cloth, limp vellum or paper boards;
  edges plain, sprinkled, gilt, marbled or stained; an age that rubs corners, joints,
  bands and headcaps. Each category favours a binding; in the Great Library a
  category's books share theirs and a label colour (but for the odd one), as they
  share a spine pattern, so the binding is a second cue to the category. The
  pattern (the gilt shape that reads from across a room) and the series colour stay
  the first cues: marbling is drawn in the binding's own colours.
- Titles are on the books: down the spine, or across it on a label (the leather
  label between bands, pattern 2's dark panel, a printed paper label on boards), in
  gold (gilt even where the trim is blind), inked on vellum and paper labels; and
  stamped or printed on the front covers of cloth and boards. Down the spine half
  have capitals 10 mm tall or more and read from about 2.5 m; a label's from about a
  metre (its title in capitals, or in the title's own case where capitals would
  come out under 2.9 mm).
- Each series' titles are set in a typeface of its binding's day (`Look::face`,
  drawn last from the look's stream): Renaissance to eighteenth-century faces
  (Garamond, the Aldine roman, Fell, Caslon, Ibarra) on calf, and inscriptional
  capitals (Castoro Titling) across the bands of spines at least 38 mm thick, where
  their width still leaves them a fair size; Baskerville and Bodoni joining them on
  half bindings; the Victorian and Edwardian trade's faces on cloth (Old Standard's
  modern, Coustard's Clarendon, Kennerley, Goudy Oldstyle); printers' faces on paper
  labels; and hands on vellum, mostly a roman, now and then textura, fraktur or
  uncial. Fraktur is never set in capitals, and numbers on it are arabic. Sizes go
  by the capitals' height, faces' capitals standing differently tall in their ems.
- Every book has exactly one slot. Category -> 3 cases on one face-row of a wing.
  Series alphabetical (ignoring leading articles), top shelf to bottom,
  left to right; a series never splits across shelves; shelves are justified.
- Empty slots render as faint ghosts in the series colour. Ghosts of series you
  are holding glow in a *signal colour*: the series hue scaled to full value and
  lifted toward white until it reaches a fixed luminance, so dark browns and
  blacks read as clearly as golds against the wood. A glint sweeps through them.
  The active book's slot (Sort Sense) pulses as a filled block; the active book
  in hand carries a bright rim.

## The world
`src/world.rs` is what the library is to everything that moves through it or
looks across it: levels, floor slabs (anywhere a level has none is a hole),
flights of stairs, solids and gates. Each solid says what it stops (bodies, books,
sight): railings and chairs stop walking and throwing but are seen past, rugs
stop only books (which lie on them), and a bookcase has a sight-only box above it
so no one aims over its top. Bodies walk
floors and stair slopes and are stopped by solids, floor edges, stair stone and
closed gates. The player can jump half a metre, but solids are never floors: in
the air, what is in the way reaches down to the ground underneath, so a jump
clears nothing (no landing on or inside a table, case or rail), and it stops
rising under whatever overhangs. Loose books underfoot slow walking by how deep
they lie about the legs (books only, not what they lie on; averaged across the
body): to 1 / (1 + 2.5 × depth), so ankle-deep ×0.8, knee-deep ×0.5, waist-deep
×0.3, with Swift Slippers scaling it like the rest of the walk. Hurrying gains less
in them, and a jump out of them is lower (its speed times the root of that share),
so a hop clears strays but not a mound. Books deeper than 1.3 m (chest-high, the
great heap in the atrium at the start) are a wall to one walking into them; one
standing in such a heap (a charm's books fell round them) wades out of it freely
until the books are under a metre. Footfalls in books are muffled and shuffle pages.
The walking field (`nav.rs`) doesn't go round heaps: keeping them in it would mean
re-reading the heaps at every refill and teaching its straight-line shortcuts
about them, so the compass may point through a heap. Sight is stopped by solids that stop it, floors, stair stone and closed gates; books build
their heightfields from the same world. Generation (`src/library/`) declares each
piece once: `decor` (drawn only), `solid` (drawn, and in the way), or parts drawn
with one `collide` box standing for them. Shared pieces (bookcases double-sided
and against a wall, sconces, chandeliers, tables, stairs, railings, panelling,
doorways, piers) live in `kit.rs`. `hall.rs` builds the Hall; `great.rs` builds
the Great Library's building (atrium, galleries, stairs, skylight, the rooms'
walls, doorways and gates) and hands each room's inside to its department's file
in `library/rooms/`, which lays out its own bookcases (`add_category` takes the
faces, each with its own normal, in reading order) and furnishings, from shared
helpers in `rooms/mod.rs`. Each room's books come from a generator of its own, so
one room's layout leaves the others' books alone; the upper floors' heaps are then
relaid by `upstairs.rs` (What the rooms ask). A test fails if two visible
faces share a plane (z-fighting); another holds every room to 40 faces and its
starting heaps under 2 m.

## The look
Built in one visual pass (2026-10-09) by seven agents, one per area, against a
brief: each department its own flavour and layout, a middling amount of magic (a
touch or two a room, not everything glowing), still objects only. A second pass
(2026-10-10), seven agents again, rebuilt what was faked round with boxes as real
round shapes (`gfx/mesh.rs`), set moving what would move (`library/motion.rs`;
slow and calm, a few things a room, nothing moving where anyone walks), and made
flames, mist, fretwork, marble, brick, music, arms and a night sky real.
- **Furniture.** Bookcases are joined walnut pieces: proud fluted stiles with
  capitals, a frieze and a two-step cornice running unbroken along a row, raised
  panels on the ends, a plinth over a toe-kick, a round brass ladder rail standing
  off the stiles on brackets across each face, and a brass label holder on each
  shelf's edge, glowing faintly, with the shelf's range of filing keys inked on it.
  A few faces (about one in twelve, at most two to a room, never near a door, a
  drop or the stairs) have a library ladder hooked on the rail, leaning on the case
  with its foot half a metre out; pushed, it rolls along the rail to the other end
  of its run (Things to touch). Wall cases standing free of a wall have a panelled back
  like their ends (the rooms' own boards hide all of them so far). Signs carry their
  names in gold leaf (category boards over the middle case, department boards over
  the doors). A category whose cases stand in parts more than 6 m apart, middle to
  middle (across a nave, a doorway or a window, not a gate or a corner, where one
  sign stays in view), has a board over the middle of each part, the part's range of
  filing keys under the name; its light stays one, from over its middle case, since
  more would crowd others out of the nearest the renderer draws. The Observatory's
  ranges have a plaque on each half's nave end at eye height (`kit::range_end`), as
  libraries' range guides do: each face's category and its keys there, with a brass
  arrow round to it. Reading tables have green leather tops on turned legs, chairs with
  turned front legs, and a turned brass candlestick, its candle in a glass chimney.
  Sconces are one piece of brass (a pointed backplate, a scrolled arm, a drip pan
  and a cup) with a candle and its flame. Chandeliers hang two beaded hoops of
  candles on scrolled arms from a knopped stem, and their crystal drops stir a
  little. Balusters and newels are turned, the newels topped with ball finials.
  Collision is as it was.
- **The Hall.** A timber roof on girders, with turned gilt bosses where the ribs
  cross. The reading room's ceiling is coffered and painted as the night sky, some
  constellations really shining. Round-headed north windows have violet heads and
  velvet drapes falling to the sill, which stir now and then below their tiebacks.
  On the arch over the veil the wing beyond is lettered in gold: East Wing from the
  reading room, West Wing from the East (lettering, not a sign the Signposts point
  at). By the hearth hang tapestries of the library's emblem (a crescent over an
  open book), stirring on their rods. A great map on turned rollers ends the West
  Wing, and a clock keeping time from ten to midnight ends the East. A fire burns
  on the hearth, its smoke going up the flue; candles burn under glass chimneys on
  the mantel beside a clock under a domed glass that keeps the great clock's time.
  Banker's lamps have half-round shades of green cased glass, white inside; an
  armillary sphere on a turned stand turns its heavens; a lectern on a turned
  column holds a great book whose script glows, a leaf of it turning over and back
  now and then, motes of light bobbing over it.
- **The Great Library's building.** The atrium walls are blind arches between
  pilasters, rings of wedge-cut voussoirs round darker recesses, with a banner in
  each department's colour on the wall outside its room. The banners stir now and
  then: each swings slowly about its gilt rod, its foot lifting a little off the
  wall and settling back (two swings out of time, so they rest between). Each door
  has a stone frame with the sign between two round-cut gems in gilt collets, which
  brighten as the department nears done: dim and steady early, warming and
  brightening toward the end, pulsing softly once it is complete
  (`Library::door_gems`, drawn per frame). Beamed walks run under panelled gallery
  fronts, with hurricane lamps on the railings (a turned column, a gilt font, a
  flame in a glass chimney); panelled stairs; a ribbed leaded skylight with the
  night sky through it, the moon up the moonbeams' line, and a turned gilt boss
  where the ribs meet; round rose windows in the lantern's walls; and lanterns
  floating in the well, clear glass globes in gilt cages with a flame in each,
  bobbing in their own time.
- **The departments.** Ground floor:
  - The Observatory's orrery stands on a marble drum, its six planets going round
    the glowing sun each in its year to a two-minute earth, the moon round the
    earth. The gilt zodiac on the painted ceiling turns once in half an hour. The
    brass telescope stands on an iron pillar under a round-headed window, its fork
    sweeping a little and its tube tipping, slowly.
  - The Alchemical Wing's benches carry clear glassware with coloured liquids. One
    flask bubbles over a spirit lamp, steam rising, and a copper still's beak droops
    into a glass receiver. A balance rocks a hair, its pans hanging level. The
    athanor burns under a round copper hood; its pipes bend down into coils standing
    in hooped tubs. A red stone floats turning over the transmutation circle.
  - The Herbarium's pots and tubs are turned and its plants are sprays of cut-out
    leaves; its small trees are round-crowned, an orange and a lemon in fruit. Its
    moonflowers are glowing trumpets stirring on their stems, its drying herbs stir
    on their strings under the beams, and a seedling sits under a bell glass.
  - The Bestiary's dragon is swept bone, swaying a hair on chains from the beams.
    Its egg rocks now and then in a nest of bent twigs. The cages' bars are round,
    and specimen jars hold coiled snakes.

  First floor: the Map Room (a great globe turning on its tilted axis in its
  meridian ring, its lands and ice standing proud of glowing seas, over a brass
  compass rose; a model ship riding a slow swell over the map table, sails bellied,
  pennant stirring; rolled charts in the rack), the Chronicle Hall (a nave of
  marble busts on turned pedestals and banners stirring now and then, a quill
  writing on in the Great Chronicle, a timeline writing itself round the walls,
  armour bearing arms), the Verse Gallery (a lounge of armchairs and portraits in
  moulded gilt frames, some oval; the words of a verse drifting up from an open
  book; paper cranes swaying and turning on their threads), the Arcanum (a ward of
  cases round a glowing rune circle between round pillars, crystals floating and
  turning over it, the lesser circling the great; chained grimoires by
  candlelight).

  Top floor: the Clockworks' wheels mesh in trains that keep their teeth together
  (each wheel's size set by its teeth, its teeth set into its neighbour's gaps), its
  great clock figured in Roman hours, a brass owl on a plinth turning its head to
  look about the room; the Music Room's organ of turned pipes under fretted shades,
  a harp with a swept neck and notes drifting over it, a harpsichord on turned legs
  with a metronome ticking slowly, chimes stirring; the Weatherhouse's weathervane
  turning to a wind that veers now and then, wind chimes swaying, rain running down
  the window, an anemometer spinning, a snowflake turning under a bell jar and a
  cloud drifting in a jar; the Hearth Library's fire and smoke, candles floating and
  bobbing over the hearth, needles knitting in the air, a spinning wheel turning and
  herbs stirring under the beams.

  Each department's room has a mood of its own: its light and fog, eased in from
  its doorway as its sound is (`game/mood.rs`).

### Wanted next (the agents' notes)
- **Motion:** a motion that acts and then rests, with a dwell (the Hall, the
  atrium, the Bestiary and the Weatherhouse each fake one with swings that beat);
  lettering that can ride a mover (the Verse Gallery's words rising from the book
  and fading); looping motion that resets rather than returns (bubbles, rising
  motes); cloth that bends rather than swinging stiffly; the ladders' rollers
  turning as they roll; the owl's eyes following the player; harp strings
  shimmering when someone comes near.
- **Materials and textures:** water and a translucent liquid (things floating in a
  jar); decals or a small atlas for map art and portraits; a coat of arms chosen by
  department rather than by seed; map ink that holds up beyond a few metres; rug,
  plaque frame and cloth border on round meshes (they still read the box). Lettering
  (`text.rs`) exists for words: clock numerals, the timeline's ages, names on maps
  and the open books' pages could use it.
- **Rendering:** culling for static geometry. It is drawn in the order it is laid
  down (pieces in front laid first), but every mesh after every box, so a mesh on a
  wall shades the wall behind it as well (broad flat pieces on walls stay boxes for
  that); and its round pieces cost vertex work every frame (the furniture's alone
  ~0.1 ms everywhere). A depth pre-pass, or drawing meshes in laid order, would
  answer both. Translucent volumes sorted by depth (they are drawn in mesh order);
  shadows for moonlight and the big fires; projected window light; ambient
  occlusion in piles and shelf corners; dust motes on the GPU.
- **Books:** books near the eye in the world modelled in the round too, not only those
  in hand (a near set from the chunks round the eye, their boxes collapsed in the
  vertex shader); tooled centre and corner pieces on leather covers; spine labels
  standing proud; books lying open (endpapers, a page's text) on lecterns and tables.
- **Lettering:** `Library::inscribe` taking an `up` direction, for lettering along an
  arch (the Hall's wing names call `text::set_line` themselves).

## What the rooms ask
The ground floor teaches the game; upstairs, and in the Bestiary, a room asks
something of its own besides finding and filing. Where books lie is generation's
(`library/upstairs.rs`, generation 5, relaying each upstairs room's heaps from
what generation 4 gave it, with numbers of its own); the rest are rules of play
(`game/rooms.rs`). Each room says what it asks the first time you step into it in a
session.
- **The Map Room and the Chronicle Hall** open together, each heaped with nine
  tenths of the other's own books: a swap round the corner of the gallery, and the
  couriers' work (they carry a book to its own room). Their tallest series (34 cm
  or more, about a tenth of their books) are **folios**: one takes three places in
  the arms, flies half as far tossed (the arc shows it), and is too heavy for
  familiars.
- **The Verse Gallery** holds over half of the Music Room's books (songs), stacked
  nearest its door, a floor below the Music Room: clutter to work round until the
  Music Room opens, then a haul upstairs. The Music Room itself asks nothing.
- **The Arcanum's ward** quiets magic in the room and gives it back a step at each
  quarter of the room shelved: familiars first (none is posted there, takes a book
  lying there or files one into its cases; couriers leave its books at its door),
  then spells and Homing Toss (no casting there, no charm or summon reaching in, no
  rush to its slots), then the Shelving Aura. Reading skills are not magic it
  quiets. Three strands of violet light across its doorway go out one by one.
- **The Clockworks' stopped clocks**: eight clocks float over its floor, stopped,
  each holding about 250 of its books still in the air round it, mid-fall, in a
  haze. A clock's face is lettered with one of the room's series, as a maker's name
  is; filing that series whole starts the clock again and lets its books fall.
  Aiming at a face names its key, how much of it is shelved, and whether a volume
  hangs by another clock: the first three clocks' keys lie in heaps, each of the
  next three has a volume held by one of those, and each of the last two by one of
  the second three. Which clocks have started follows from what is shelved, so
  saves don't store it; a started clock keeps time from when it started (from
  loading, after a load).
- **The Weatherhouse's draught** blows through the room the way its vane's arrow
  points from, gusting: a thrown book is pushed ~2.6 m/s² downwind (the toss's arc
  shows the push as it is at the throw), and familiars fly up to a third slower into
  it.
- **The Hearth Library's books** were left wherever they were read: most lie about
  the other rooms upstairs, a few on each reading table and the rest in small piles
  between the heaps. Its own room starts nearly empty.
- **The Bestiary's restless books** (a quarter of its series, by a hash of the
  series) wake when it opens: a loose one within 2.2 m of someone walking hops 1.5–
  2.5 m away from them, rests a moment, and after three hops settles for the
  session. Standing still takes them, as does reach (Sifting Touch, Lodestone
  Grasp), and familiars, whom they don't mind.

## When a part is finished
A side of a bookcase, a category, a room, a storey and the whole library are each
finished when every book that belongs in it is home (`library::Finish`). Each has
its moment when that happens and a lasting change after it. Generation lays both
down where it lays down everything else (`library/celebrate.rs`):
- **Movers that wait** (`Library::awaiting`, or `waiting` for a piece that only
  waits and `waiter` for one with no parts of its own). A piece can be hidden until
  then and come in, rising and growing. It can be there and then move off, turn or
  go, and stay that way. Or it can be dim until then and kindle, along with the
  lights it carries. Its own motion can also wait, still until then and easing up to
  speed (`still`, or `Awaits::starts` when nothing else changes).
- **Sparks** (`Library::sparks`). These are glints, petals or scraps of paper,
  either for a moment or for good.
- **Sounds** (`Library::cue`).

The game knows when each part was finished (`game/celebrate.rs`). It follows from
what is shelved, so saves don't store it: what was finished before a load counts as
finished long ago, with its lasting change in place and its moment past. A room, a
storey and the library each say so in words when finished. The cheat window and
scripts (`cheat finish room|storey|face|category <n>`, `cheat finish all`) finish
any part at once.

What each area does was built in one pass (2026-10-10) by nine agents, one per area,
against a brief. Each room has a moment and a lasting change of its own, made from
its character; storeys are celebrated more than rooms; floors may change. Nothing
that waits is in anyone's way, and no book moved: a test pins the Great Library's
generation whole.
- **Every bookcase side.** When its last book goes home, a ring runs out across it
  from that book. As the ring passes, each book eases out of its slot, tipping
  forward a few degrees, and settles back over 0.8 s, its cover warming at the
  crest. A soft warm light rides the ring, and each shelf's label flares as it
  arrives. Afterwards a finished side's labels glow a little warmer, its only
  lasting mark. While a side ripples its books are held out of their chunks and
  drawn per frame (`game/cases.rs`). Sides finished more than 30 m off keep still,
  and only the two rippling sides nearest the eye carry a light.
- **The atrium.** A finished room hangs a double swag of laurel under its door's
  sign, with bows and blossoms in its colour, and colours its rose window in the
  lantern: one window per room, left to right up the storeys, so the rooms done
  can be read from the well. A finished storey runs festoons with hung lamps once
  round the well at its top. When the whole library is done, a few seconds after
  the last book, the library's emblem spreads over the reading floor and kindles,
  glints fountain up the well, 24 more lanterns rise one by one to fill it, and a
  glory of stained-glass and gold rays opens round the skylight's boss, one ray per
  department at its bearing.
- **The Hall.** Each finished category raises a gilt crescent on a finial out of the
  cornice at either end of its run. A finished wing lays a red runner down its
  middle aisle, rug after rug, and wakes the wall at its end: in the West Wing the
  great map's compass rose kindles and a model ship rises out of its sea and sails
  across it from then on; in the East Wing a moon dial rises behind the clock and
  turns, one moon rising as the other sets. The whole Hall finished, stars come down
  from the painted sky into two rings round the chandelier and turn there, and the
  emblem over the hearth kindles.
- **The Observatory.** Each finished category traces its constellation over its
  cases in gold, line by line. The room finished wakes its sky: the zodiac's houses
  light one by one, the orrery's sun brightens and its planets' paths are drawn out
  round it, light runs along the meridian in the floor, a new star comes out where
  the telescope looks, and a shooting star crosses now and then from then on.
- **The Alchemical Wing.** Each finished category kindles the jars of reagents on its
  end cases' tops. The room finished does the Great Work: embers fly from the
  athanor, the violet circle draws in and rises as light to the red stone, which
  flares and is crowned with a wheeling ring of gold; gold flows out in the circle's
  lines in the floor and stays, and the brews on the benches kindle.
- **The Herbarium.** Each finished row side hangs ivy in festoons along its cornice.
  The room finished blooms: new moonflowers rise in the bed, moonflower vines climb
  the glasshouse piers with their trumpets kindling, the drying herbs shed petals
  that settle on the paving, and fireflies stay over the garden.
- **The Bestiary.** Each finished category stirs the egg and lights it a little
  brighter. The room finished, the egg rocks, cracks and hatches: a small dragon
  rises in the cup of its shell, stretches its wings and stays, breathing and
  looking about. The old dragon's eyes flare as it hatches, and it nods slightly on
  its chains from then on.
- **The Map Room.** Each finished category raises a little turning globe on its
  cornice. The room finished is charted: the globe wears a glowing graticule, a
  brass portolan of rhumb lines and roses spreads out round the compass rose in the
  floor, and the model ship leaves the map table to sail round the globe.
- **The Chronicle Hall.** Each finished category writes its stretch of the timeline
  in fresh gold ink and kindles the gems in its medallions. The room finished, two
  pens write the rest, crowning the bare-headed busts with laurel as they pass, and
  the tapestry's golden tree lights from root to crown.
- **The Verse Gallery.** Each finished category folds a paper crane out of its middle
  case to hover at its alcove's mouth. When the room's own verse is home (the songs
  may still wait by the door), pages lift from the open book, the hanging cranes
  slip their threads, and all fifteen fly to two slowly turning rings over the
  lounge; a lamp over each portrait lights in turn.
- **The Arcanum.** Each corner crystal of the ward is dull until the category meeting
  at its corner is done. The room finished draws the ward in: its light streams from
  the doorway to the great crystal, a ring of runes spreads across the floor, three
  rings of violet light grow from the crystal and turn about it, and the grimoires
  drop their chains and fall open.
- **The Clockworks.** Each finished case side raises a wheel on its cornice that
  turns. The room finished winds itself back up: the floating clocks take back their
  works in turn, a bell and a pair of turning wheels each, the great clock's hours
  glint round as it strikes, and a clock face spreads over the floor before it,
  its brass hands keeping the great clock's time.
- **The Music Room.** Each finished category strings its lyres with light. The room
  finished plays: glints run down the harp and the chimes, a warm light wells up
  behind the organ pipes, notes rise from the organ to circle under the chandelier,
  and staves of a waltz are written along the floor beside the carpet.
- **The Weatherhouse.** Each finished category unfurls a pennant in its colour on a
  staff past its sign, streaming downwind and turning with the vane
  (`weatherhouse::wind`, the mover chain they share), so the draught can be read
  from the signs. The room finished turns fair: the rest of the compass's
  thirty-two points light one by one round the wind rose, and the cloud jar's lid
  tips open to let four fair-weather clouds rise out and drift under the skylight,
  where they stay.
- **The Hearth Library.** A candle stands on every case side's cornice, clear of the
  signs, and lights when that side is filled, so the room lights up case by case.
  The room finished, the fire leaps up and settles burning fuller, the kettle
  steams, and a ginger cat gathers out of golden motes to sleep in the reading
  chair by the knitting.

### Wanted next (celebrations)
- **Changes:** one that acts and comes back, or flares and settles to a lower
  glow (four rooms built it from two movers); growth along one axis, for a line
  drawing out or a runner unrolling (five rooms approximated it); `still` keeping a
  mover's phase, so two motions in step can both wait; lights riding an arriving
  mover kindling with it rather than coming on whole.
- **Triggers:** a piece keyed to one series (each floating clock taking back its
  works when its own clock starts); which book finished a part (the case ripple
  keeps its own record); where a category's signs hang, as data.
- **Sparks** that follow a mover (trails), and that turn along their velocity with a
  bright head (shooting stars).
- **Lettering** that can wait or ride a mover: names of the ages on the timeline,
  numerals on the floor clock, verse changing on the gallery's book.
- **Rendering:** `kind::SHAFT` on a mover drawn in the translucent pass; occlusion or
  room culling for movers (a finished room's pieces are drawn from the next room);
  the case ripple in the vertex shader from per-side finish times, with no chunk
  rebuilds.
- **Sound:** a bell, a soft crack, a rustle of leaves.

## Things to touch
Until round 14 the player could touch little but books: the library moved on its own
timers and never answered. Now things in it answer a touch (`library/touch.rs`, the
game's side in `game/touch.rs`), as the celebrations answer a finish, and with the
same rule: looks and sounds only. Nothing touchable is solid or in anyone's way, no
book moves, and saves never see a touch (each session starts untouched), so the
generation tests pin it as they pin the rest.
- **A touchable** is a box the aim finds (riding a mover if it moves, so a ladder's
  goes with it and a piece that waits for a finish can't be touched before it comes),
  with a name for scripts. Aimed at, the crosshair only rings: a tip naming it and what
  a click does ("A library ladder · Left click push it") was tried first, and written
  over the view it spoiled the effect (the user, playing). A click touches it; so can a thrown book passing through it (`struck`, at most
  every quarter second, and once a book however long it passes through: a book along
  the Bestiary's dragon struck it five times a second) or walking near it (`brushed`, once a visit).
- **The aim**: the nearest of a loose book, a posted familiar or a touchable takes it,
  where the eye can see it. The guard round a piece (the box that keeps people and books
  off a globe or a harpsichord, which stops sight) is seen through to a touchable
  wholly inside it; a wall something stands out of is not. Touchables in guards used
  to be found only within 30 cm of the guard's face, a small patch of a globe.
  A series' run on a shelf behind a touchable keeps the aim only while you carry a
  book of that series, so filing is never blocked; otherwise a click on the ladder in
  front of it pushes the ladder out of the way. (Runs always winning was tried first:
  the ladder rail is at 2.9 m, in front of the top shelf, so a ladder could be touched
  only at its feet.)
- **Answers** are a mover's (`Reacts`), worked out from the touch's history (the count
  and the last four times) on top of its own motion: spun and slowing by friction
  (touches add up), struck and swinging till it dies away, there and back, turned over
  between two states (moved, turned, scaled away, its glow and lights out), or a flare
  that settles. A mover can also heed the eye near it (`Heeds`): turn to watch it, or
  glow as it comes near. Sparks and sounds wait for a touch as for a finish
  (`When::Touched`, or only the touches that turn it over or back); tonal sounds can
  climb a phrase a step a touch, in the music's key. Thirteen sounds were made for
  touches (a ladder rolling, a whirr, a harp string, a bell, a knock, a creak, a page,
  a click, a puff, a fire stirred, an owl, a purr, and a harpsichord's forty-nine
  strings a semitone apart).
  Drifting sparks (motes, fireflies, petals) part round the player's body.
- **What a touch can do in the game** (`Does`): seat the eye (a chair: it eases down
  over the seat, the HUD shows only how to stand, and a step or a press stands you up
  at once, even on the way down; the body never moves), put it to an eyepiece (the
  view darkens as the eye goes down to it and opens on a round field of the night sky,
  fainter stars in it than the eye finds, the sky shader's own drawn on a pane before the eye, so it lies at infinity; looking
  about there turns the instrument with the eye, within its mount, a little slower for
  the magnification, and stepping back the eye looks where it did before), call every
  posted familiar home (a recall bell), or open
  the plan of the library (a plan board: each storey's rooms where they stand, filled
  from the floor up in the department's colour as its books come home, veiled ones
  dark, finished ones edged in gold, and where you are).
- **The kit's own pieces**: library ladders no longer slide by themselves; pushed, one
  rolls along its rail to the other end of its run and back again on the next push.
  Reading chairs can be sat in. Every candle within reach, whoever laid it down (a pass
  at the end of generation over the small flames standing on their own, under 3.2 m over
  their floor), is put out (a puff and a wisp of smoke, its light with it if one is its
  own: the flickering light nearest it within 0.6 m) and lit again (a click and a few
  glints); 14 in the Hall, 72 in the Great Library.
- **Limits met in building with it**: things high
  on walls want more than the 3.5 m reach; brushing counts only for a box whose middle
  is under 3 m over the feet, so hung things are brushed through a second, unseen box
  (no size, no reach) beneath them; a turn of more than half round in `Flips` goes the
  short way, so it is chained from two movers; one mover answers one touchable.

What each area made was built in one pass (2026-10-13) by eight agents, one per area,
against a brief: one to three toys a room from its own character, warm and calm.
- **The Hall.** The great book on the lectern has a leaf of its own, written on both
  sides, which a touch turns over onto the left page and back; the motes over it swirl
  and a breath of light lifts as it lands. The fire, poked, flares with its light and
  sends sparks up the flue. The armillary sphere spins a turn and a half and slows. Each
  banker's lamp switches off and on by a pull chain that swings. Curtains billow out
  below their tiebacks, and the tapestries lift off the wall, when touched, struck by a
  book or brushed past. The great map ending the West Wing hangs from its hook and swings
  against the wall when nudged or struck (its compass rose and ship ride it). Under the
  East Wing's clock hangs a repeater's cord: pulled, the clock strikes twice while a glint
  runs round its hours. On the pillars either side of the West Wing's opening hang the
  recall bell, on a wrought bracket, and a framed plan of the Hall drawn as it lies to one
  looking at it.
- **The atrium.** Banners stir when someone walks by or a thrown book hits them: the foot
  lifts off the wall, sways and settles. The lanterns floating in the well rock, flare and
  ring when a book thrown down the well strikes them, the higher the lantern the higher
  the note (the finale's lanterns too, once risen). The gallery's hurricane lamps can be put
  out and lit again. On the north-east pier of the well, by the reading floor, hangs the
  familiars' bell: rung, it swings and strikes twice. Where you arrive on each storey hangs
  its plan (beside each flight's foot on the ground floor; in place of an arch's banner
  across from each flight's head above): a night-blue board with the storey laid out as you
  stand, each room a panel in its colour named in gold, a ruby where you stand, and a gold
  star over every finished room.
- **The Observatory.** The great telescope, looked through, puts the eye to its eyepiece,
  looking up the tube past the window into the night sky; looking about turns the fork and
  tips the tube with it, and once the room is in order a new star shines in the middle of the
  field where the tube rests. (It was built first with the eye inside the tube looking 43°
  off its line up at the moon through a small pane of sky: the view swung off the pane into
  the tube as the mouse moved.) Its crank turns the orrery a
  year round in six seconds, each world as far as its year takes it, slowing with a whirr,
  the sun warming, and a small bell as they settle.
- **The Alchemical Wing.** The athanor, stoked, flares with its light and throws embers. The
  red stone, touched or struck by a thrown book, spins up, flares and chimes a step up a
  phrase. Each bench's bubbling flask, tapped, rings, brightens, and boils up bubbles of light
  and a puff of steam.
- **The Herbarium.** The moonflowers glow up as you come near, the bed's light with them.
  Clicked, a moonflower nods on its stem and chimes its own note of the scale, rising left to
  right as you face the bed from the door, its bloom flaring and shedding pollen; the blooms
  that rise with the room's finish play too. A thrown book striking a string of drying herbs,
  or a click from under it, swings the bunches with a rustle, each at its own length's pace,
  and a few petals drift down. Tapped, the bell glass rings and shivers, and the seedling under
  it stirs as dew glints rise.
- **The Bestiary.** Tapping the egg rocks it in its nest with a soft knock; a moment later
  something inside knocks back, and it rocks the other way and warms with the nest's light. A
  thrown book striking the old dragon swings it on its chains with a creak, a struck wing
  lifting first. Once hatched, the hatchling looks toward you as you come near, and stroked, it
  lifts its snout and puffs smoke and a few embers.
- **The Map Room.** The great globe spins round its tilted axis, its seas brightening, and
  slows by friction to its own pace. The model ship rolls on its swell and rights itself,
  creaking, when touched or struck by a thrown book, and still does as it sails round the
  globe once the room is charted.
- **The Chronicle Hall.** The quill, touched, pauses to dip its nib in a pot of glowing gold
  ink beside the book, glints rising, and writes on. A marble bust greeted inclines its head,
  laurel and all. A suit of armour knocked on, or hit by a thrown book, rocks back on its stand
  with a clank, its helm rattling. The banners swing out when a book strikes them, and each
  pair stirs a little as someone passes under it.
- **The Verse Gallery.** The open book starts a new verse when touched: its page flutters,
  lines of light rise and its glow swells. A hanging crane swings out on its thread and turns
  when touched or struck by a thrown book, and stirs when walked under, until the cranes fly.
  The lounge's armchairs and settee can be sat in (and now face the table, as their comments
  always said).
- **The Arcanum.** The great crystal and the four circling it spin up when touched or struck,
  each ringing its own note and brightening. The rune circle wakes and flares, and a chained
  grimoire strains at its chain until the room's finish frees it. Touches aren't magic, so
  the ward doesn't quiet them.
- **The Clockworks.** The brass owl watches whoever comes near, turning its head round over
  its shoulder as owls do, and cocks it now and then; tapped, it hoots, its head bowing, its
  wings lifting and its eyes brightening. Touching the great clock makes it strike two bells,
  a glint running round its hours and its pendulum swinging wider. Each pillar's open works,
  given a turn, spin on and slow, their wheels kept in mesh.
- **The Music Room.** Each pluck of the harp plays the next note of a run up its strings, which
  flare, and the notes over it light in turn; its strings brighten as you come near. The
  harpsichord's keyboard is laid key by key, and every key plays its own note, dipping: four
  octaves and a note a semitone apart, its C the music's key note so the naturals play its
  major scale (eleven pentatonic naturals played at first, and the rest of the keyboard was
  dead to the touch). Each chime, clicked or hit by a thrown book, rings its own step and swings.
- **The Weatherhouse.** Tapped, the cloud in its jar darkens a moment and showers inside the
  glass. The wind chimes ring when touched or struck by a thrown book (the draught carries books
  aside, so hitting one is a small game). Spun, the anemometer whirls and runs down; tapped, the
  snowflake's bell rings high and snows while the flake turns. The vane is never touched: the
  draught is read from it, and a test holds it so.
- **The Hearth Library.** A poked fire flares with its light, a tongue of flame leaps from the
  embers and sparks go up the flue. The spinning wheel runs on when spun, and the knitting
  pauses to hold its work up. The armchairs (the fireside pair looking into the fire) and the
  sofa are sat in. Once the room is in order the cat purrs when petted, lifting its head and
  swishing its tail, and the chair it sleeps in is no longer to be sat in.

### Wanted next (touches)
- **Kit:** a kick that builds with each touch (an egg warmer each time, a seedling growing a
  leaf); sparks and sounds that follow a mover (rain under a bobbing cloud, a ship's creak as
  it sails); a kick that holds a mover's own motion still a while (the knitting, the quill, the
  telescope while looked through); a touchable only brushed, never aimed at; a phrase of given
  steps (`Pitch::Phrase`) so a harp plays a tune; an owl that looks about while unwatched; a
  one-sided swing for cloth on a wall; names that aren't `&'static` (a department's banner).
- **Sounds:** a low bell (great clocks, an organ), cloth (banners, curtains), stone.

## Loose books
Every book not shelved or carried is loose (`src/loose.rs`), simulated with
semi-physics rather than rigid bodies (see SCALING.md for why):
- Each level has a 4 cm heightfield holding the floor (or a hole where it has
  none), stair treads, furniture tops (furniture is a solid column from its floor) and
  every resting book's top, stored in 32×32-cell tiles allocated where books lie;
  a 0.5 m bucket grid indexes resting books for picking and gathering.
- A resting book is a footprint with a planar underside. Dropping one fits it
  to the cells under it and, while the support is steeper than the angle of
  repose (0.6), steps it downhill, so piles spread into natural mounds.
- Removing books lifts out everything above them (on any heightfield cell both
  cover), rebuilds the heightfield there and re-drops the lot, each after the
  books below it. A book whose whole underside still fits keeps its exact pose.
- Thrown books fly with gravity and spin, bounce off walls, ceilings, furniture
  and closed gates (up to the ceiling: the stone over a doorway stops only sight,
  and books thrown over a veil used to land in the room it closed); furniture
  taller than 0.9 m sheds books off its top (tables hold them), and none lies on
  one. A book coming down on such a top goes on off it the way it was going if
  that way comes down to floor within 4 m (a throw over a case that falls short
  goes on over), else by the shortest of eight ways, floor before a drop,
  over neighbouring tops and up the lips between them; dropped, it slides off at
  1.5 m/s and falls beside the piece. (Books used to lie at the ends of a
  Clockworks pillar, hemmed in by cases a centimetre taller, out of any aim from
  the floor.) They land on the heightfield and skid a little, never through a
  wall, case or gate. A flight rises into the level above through a hole in its
  floor and falls through holes to the level below; a book that slides off an
  edge falls too. A book that ends a flight step inside a solid comes out by the
  nearer face, so no step moves a book more than 5 cm (more steps at speed): at
  long frames (a hitch, the pacing bot's 0.05 s) a hard throw used to pass the
  middle of an outer wall and land on its top, outside the building.
- A dropped book's middle is kept far enough from walls, furniture taller than
  0.9 m and closed gates for it to lie flat (half its diagonal). Where two such
  pieces stand nearer each other than that (a 1.2 m piece 14 cm off the Great
  Library's south room's west wall), pushing out of one pushed into the other,
  and it gave up inside the wall, on its top, inside the ceiling (one in seven of
  a test's throws there). It now lies at the nearest place clear of both
  that isn't through a wall (a solid up to the ceiling, or a closed gate). The
  pushing could also come back to where it began and be taken for settled,
  leaving the book on a top; a place is now taken only clear of every such
  piece, from the middle of a broad top the nearest past the way off it.
- No book lies through the ceiling (the floor above's underside, or through a hole
  in it the next one up). Couriers set every load down within 0.4 m of their
  room's drop spot, and the heaps there grew into spires through the ceiling,
  6 m high; a book dropped on a heap up to the ceiling lies instead at the nearest
  place it fits under it.
- Loading lays down again any book a save left on top of a tall piece or through
  a ceiling (`Loose::rescue`), lowest first, at the nearest place it can lie, on
  the side of a wall it was nearest. One playtest save held 62.
- Gathering takes only books with no wall, case or closed gate between them and
  the aim point.
- Generation picks drop points per pile; dropping them through the same code
  makes the starting piles.
- Books a stopped clock holds (the Clockworks) hang in the air outside the
  heightfields and the buckets, beyond any reach, until thawed: then they fall as
  thrown books do. The Weatherhouse's draught pushes books flying through it
  (`Loose::set_wind`), and the toss's arc with them.

## Verbs
- Tap a loose book: take that book, from wherever it lies in its pile; whatever
  lay on it falls. Before Sifting Touch this is sorting by hand.
- Hold on a pile: a ring grows round the aim point (following it across piles)
  for 0.4 s after a 0.18 s tap; release to take the topmost books inside it, up
  to arm capacity. Its largest size is Sweeping Hands' (0.6 m, then 1.2 / 1.8 /
  2.4 m; half as wide again while seeking), and it grows to it in the same time
  whatever the size. It grew with the room left in the arms until 2026-10-12, so
  nothing named it, it shrank as the arms filled, and only seeking had a skill to
  widen it (Sifting Touch's levels): the plain scoop, which runs short on thin
  spill (from a typical patch of floor a full ring filled Deeper Arms V's 192
  places one time in five), had no way to grow. Split then so each skill does
  one thing for every scoop: Deeper Arms carries, Sweeping Hands widens,
  Sifting Touch seeks.
- Hold right mouse: charge a toss (the arc and landing ring show where it goes);
  release to throw every held book of the group sought, or if none is held the
  active book's group, as a stream. Left hold gathers, right hold throws.
- Hold X: the same for the whole armful; a tap drops it just ahead (the least
  strength). The right-mouse toss threw the whole armful for a while, after the
  playtest asked for a way to throw it; the playtester had been using the group
  toss, often one book in a mixed early armful, to throw books toward their own
  sections, so the armful got its own key instead.
- F (Sifting Touch): *seek* the aimed book's group, or the group of the run on the
  aimed shelf (F at a book or run of the group sought, or at nothing, stops; at
  nothing while not seeking, seeks the active book's group). The shelf came after
  play: with a group's last books lost somewhere, none was about to aim at, so it
  could be neither sought nor found with Echo. While seeking, the scoop takes only the group sought, from any
  depth, and its ring grows half as wide again as a plain one, as it takes only
  some of what is in it; the HUD names what is sought. Chose
  one explicit filter after the first playtest: the lens lit the held book's
  group while sift took the aimed one's, so aiming a hair off sifted the
  neighbour's.
- R: the level toss and seeking work at, the *group*: category, or with skills
  department (Broad Strokes) or series (Fine Fingers).
- Seeker's Lens: while seeking, loose books of the group sought glow and the
  rest fade; done in the shader from ids each book carries, so it rebuilds
  nothing.
- Click shelf: aiming anywhere on a series run places a held book of that series
  into its exact slot (forgiving aim; the skill is finding the run).
- Scroll/Q/E: cycle the active book. The arms card (bottom left) has its title,
  volume and place (category, department, filing key, or case and shelf with
  Sort Sense). Where it goes is also a quiet line a fifth of the screen below the
  crosshair (category, filing key, the room when you are outside it, case and
  shelf with Sort Sense), out of the way of the aim but a short glance from it,
  to read against the aim tip; a shelf's tip gives its key range as its label
  does.
- Tab: Grimoire (upgrades). Shift: hurry.
- F9 (not in Steam builds, which earn achievements; scripted runs' `cheat` works in
  any): cheats for trying late-game situations (`game/cheats.rs`): lumens, every
  skill, lifting veils (until the next load, since veil states follow from what
  is shelved), shelving the library to a fraction (open departments first, then
  those whose veils that lifts; books are credited as if filed, without the
  sparkle), and going to any room's doorway (outside its veil while veiled).
- **Gamepad** (`pad.rs`, gilrs; `controls.rs` names the controls). The left stick
  walks (analog), pressed in it hurries until the stick comes back to rest; the
  right stick looks, squared past a small dead zone so small tilts aim finely,
  and at a little over half speed while the crosshair is on a loose book or a
  run (a light stickiness, since a book's spine is a small target for a stick).
  RT is the left button and LT the right, B the armful toss, X and Y seek and its
  level, the bumpers cycle, A jumps. Five spells don't fit the D-pad's four
  ways, so ◀ ▶ choose one (ringed on the hotbar) and ▲ casts it; ▼ posts a
  familiar. View and Menu are Tab and Esc. In the menus the pad moves egui's
  focus: up and down as Shift+Tab and Tab, through things in the order they are
  read (egui's own arrow search looks in a 45° cone, and in the settings' grid of
  names and settings jumped rows), left and right as the arrows (which move a
  slider); A is Enter, B goes back, or closes a drop-down's list (and the focus
  goes back to the drop-down). Nothing has the focus on a fresh screen until the pad
  is pressed, and that press only brings it up, so no press does something unseen
  (the review found two A's on the Load page deleting a save when a fresh screen
  focused its first button, then Delete, at once); the Load page's rows put Open
  before Delete, and its confirmation Keep before Delete, with the focus on Keep.
  What takes the focus is ringed and scrolled into view (an AccessKit scroll
  request). A pad that stops being the one played with (another pressed, or it
  unplugged) lets go of what it held; while the window hasn't the keyboard the pads
  are read and passed over, so presses made in another program never land later. The
  prompts are tokens in the text (`[seek]`), filled in as it is drawn with the
  names of whatever was touched last: keys, or the pad's (Xbox's, PlayStation's
  marks, Nintendo's), so a hint given on one reads right on the other. Sliders
  show their values as words, not in a box to type into that a pad can't fill.
  Steam Input stands its own pad in for each it handles and lists the real ones
  in `SDL_GAMECONTROLLER_IGNORE_DEVICES`, which is honoured, or each press would
  come twice.

## Progression (Lumens ✦)
1 per book, +volumes on series completion, +100 per category.
Skills are grouped in the Grimoire by what they work on; each library offers
those that fit it, at its own costs (`upg_costs`), and a skill does the same in
both. A learned skill can be turned down to any lower level or off, and back,
for nothing (`set_in_use`, the Grimoire's "In use" row): effects follow the level
in use (`level`), prices the level learned (`learned`), and learning a level puts
every level back in use. Turned down, familiars beyond the count fold away (riding
ones first, posted ones setting down what they carry), a spell's effect ends (its
recharge runs on), and a seek group no longer offered falls back to category.
Refunds were left out for now. Reading: Signposts (signs of carried categories show through the stacks),
Kindred Glow I–III (runs of carried series glow: within ~3 m, ~12 m, everywhere
with a glint; done in the shader from a reach and strength in the globals), Sort
Sense I–II (compass and exact-slot pulse: in the book's room, then anywhere),
Wayfinding (the compass points to the book's room), the Seeker's Lens. With none
of these, a player reads: the signs in view, the letter ranges on shelf edges,
the title the crosshair tip gives a run. Saves from before reading was earned
keep the guide signs and the full glow they had free. Moving: Sifting Touch (seeking), Sweeping Hands I–III (the scoop's ring, 0.6 → 2.4 m, seeking 0.9 → 3.6 m; the Hall has I; it was Sifting Touch II–IV at the same prices, and saves from before load it so), Broad
Strokes and Fine Fingers (seek and toss by department, by series), Long Toss
I–II (harder, tighter throws), Homing Toss I–II (a tossed book landing in front
of its own shelf within 2 / 3.5 m of its slot, along the floor, with nothing in
the way of the slot's front, slips into it;
`Game::aim_toss` sets pitch and charge to land on a point, for the bot and
tests), Lodestone Grasp (long reach). Filing: Deeper Arms I–V
(6, 12, 24, 48, 96, 192 books; V in the Great Library only), Swift Slippers I–II,
Tidy Arms (stack sorted by slot, active = nearest target),
Series Bundle (place whole series at once), Shelving Aura I–III (books float to
nearby slots on their own, from in front of their cases). Familiars: shelvers and couriers, bought one at a time,
and Familiar Wings I–II (faster, carry more, reach further). Spells, cast with the
number keys from a hotbar that shows each one's recharge: Glimpse I–II (for 10–15
s every carried series glows everywhere and a marker shows each run through the
walls; recharge 45–30 s), the Gathering Charm I–III (Great Library only: cast at
a heap up to 14 m off, its books within 2.5 / 3.5 / 5 m, up to 150 / 300 / 600 and
only the group sought while seeking, stream to the hub, the great heap on the
atrium floor; recharge 120 / 90 / 60 s; in the Hall every book starts in its own
wing, so there is nothing for it to fix), Echo I–II (a ring sweeps out 30 m/s;
heaps within 25 / 50 m holding the kind sought, or the active book's kind, are
marked through the walls with how many lie there, marks within 3 m merged; 20 /
30 s, recharge 60 / 45 s), Summon Series I–III (loose volumes in the room you are in (in the atrium, on its
floor), on your floor, anywhere, nearest first, dissolve where they lie and fly to the
arms: of the series sought, sorted by series, else of the active book's series, so
seeking reaches a series with no volume to hand, as when its last lie out of reach;
recharge 90 / 75 / 60 s), Shelving Rush I–II (for 10 / 15 s
carried books within 6 / 8 m of their slots fly home at 30 a second, from in
front of their cases; recharge 60 / 45 s). Spells live in `game/spells.rs`.
A book flies home only from before its face with nothing that stops books
between it and the front of its slot (`Library::reaches_front`; the Aura, Rush
and Homing Toss), and its flight is a cubic curve with both inner points 0.4 m
in front of the slot, so it lines up there and goes in straight. Where something
stands across that (in an Alchemical Wing alcove's corners a row's last 0.3 m of
shelf is behind the end of the back case, 16 cm off its face; two runs in the
Hearth Library likewise), it lines up close in along the face where the room can
see it, and glides in along the face (`Library::line_up`, about 500 slots); a
shelver hovers 0.15 m out from there. The aura and
the rush used to reach through the double-sided cases, flying books through
the back; about 40% of what they saved the pacing bot was from the far side.
Charmed books rise from the heap, fly a way planned over a walking field from the
hub the way a crane's is, a little beside its line (a ribbon, 0.25 m), and drop
from above the heap's top thrown out over a disc, so the hub's heap grows as a
mound; a charm of 440 books makes one ~0.8 m high and ~1.7 m across (dropped from
a fixed height they built a 6.7 m tower). Each department has a room (the Hall's are its wings) with
a doorway, which Sort Sense I and Wayfinding use.

Familiars (`game/familiar.rs`) are folded-paper birds (a shelver a crane, a courier
a swift) that ride on the player's shoulder until posted: G tapped at a spot on the
floor posts the one riding longest, G at a posted one (its bird or perch) takes it
back. G held past a quarter second opens a chooser by the crosshair (`Posting`): a
crane on the left and a swift on the right, the one riding longest chosen first; the
view holds still and the look's lean (mouse or right stick) picks a side, and letting
go posts one of that kind. While choosing, and while aiming at a posted familiar, a
`Reach` shows what that familiar does where it is posted: a ring round the post as
far as it gathers, a mote over each book it would take (the nearest 300), the case
sides a shelver can reach traced in its colour, a courier's goals marked with how
many go to each, and the counts in words. A reach is found by the very tests the
work makes (`shelver_files`, `courier_goal`), so it never says other than what the
familiar does (tested), and found 800 books a frame (`Finding`) so the great heap's
thousands cost no frame much; it is found again every second, or when the spot moves
0.3 m, the last shown meanwhile. The armful's panel shows a bird for each familiar,
filled riding and outlined posted; the Grimoire gives each one's numbers at the
Familiar Wings in use (`familiar_detail`). A shelver files loose books
lying within a few metres of its post whose slots are a short walk from it; a
courier carries books lying near its post to the post of a shelver that can file
them, or else to their room's drop spot, and leaves books of veiled departments.
Each post keeps a walking-distance field from it (`nav::Field`); a trip follows
the field's way back toward the post until it meets the way out to the target,
at flying height, straightened wherever the line is clear to sight, so familiars
use doorways and stairs, or cross the well over a railing, and never pass
through a wall or floor (checked frame by frame in the familiar tests). A posted
familiar that finds nothing to do for two minutes folds up and comes back to the
shoulder (a burst where it was, a hint saying so), so a post that runs dry costs
no walk back to it.

Each familiar is drawn as a folded-paper bird (`gfx/crane.rs`) with a glow inside it
in its role's colour (gold for shelvers, blue for couriers, as the HUD and their
lights have it). A shelver is a classic crane: neck and tail raised, a bent head,
broad wings creased down the middle, 0.86 m across spread flat. A courier is folded
for speed, like a swift: smaller and flat, a pointed head held forward, long wings
swept back to a sickle, a forked tail, 0.63 m across. Each of a role is folded from
a paper of its own, in the order they come: shelvers from the library's pages (a
page of writing, an old map, a song, a star chart, a letter on rose paper),
couriers from deep blue papers printed with dots, waves, stripes or checks; the
tint tells them apart across a room, the print up close. How a bird is drawn
(`Look` in `familiar.rs`) is eased toward what it is doing and changes nothing it
does: its position and everything its work reads are as before, and the look takes
none of the game's random numbers. Flying, its wings beat with its speed and effort
(a shelver ~1.9 beats a second cruising, a courier ~2.9; faster taking off,
climbing, turning hard or flaring to land), in bouts of a few beats with a glide
between (wings held in a shallow V) when it flies steadily; it banks into turns as
it would to make them at its speed, noses up climbing and flaring, and its body
lifts on each downstroke. The outer half of each wing lags the inner, so the wing
bends through the beat. Hovering over books it beats fast, nose up; on its perch it
settles into the tray with its wings half raised, turns half toward the player
nearby (to one side, so its shape shows) or else looks about, and now and then
stretches its wings; riding, it is a little over half size with its wings raised,
and it keeps its place beside the shoulder in the body's frame, turning and walking
with it (eased in the world's frame, a quick turn left the riders behind, swinging
across the view). Each posted familiar is a lamp of its role's colour; those riding
share one soft light, however many ride (each its own lamp, half a metre from the
eye, they washed out a plan or a sign the player walked up to). A perch is a brass
stand on a stepped foot with a tray on top, and a gem of the role's colour turning
over it.

"Nearest" means nearest on foot: `nav.rs` keeps a Dijkstra distance field from
the player over a 0.5 m grid per level (furniture inflated by the player's
radius; neighbouring cells more than a step apart in height are not linked;
the top of a flight of stairs links to the floor above),
recomputed when the player changes cell (~0.2 ms). A slot's cost is the walk to
the aisle in front of it, so the far side of a double-sided case costs the walk
round the end of the row. Tidy Arms switches the active book only when another
is 0.6 m nearer, and leaves a book you picked by cycling active until it is
filed or you gather again. Sort Sense's marker sits on the slot when the walk is a straight
line, and otherwise on the farthest visible point along the route.
Books belong to departments (the Hall's are its two wings). A gate (drawn as the
veil) closes the way into a department until the departments it counts are
shelved to a fraction: the East Wing opens at 40% of the West; in the Great
Library the second room at a quarter of the Observatory, each after it at half of
the rooms opened before it (the first veil lifted at half too, at ~1.6 h by the
pacing bot, too late to show the library early), but for the Chronicle Hall, which
opens with the Map Room. A closed gate is
a solid to walking, throwing (up to the ceiling), gathering, aiming and routes; gate states follow
from what is shelved, so saves don't store them.

Pacing is tuned with the pacing bot (`game/pacing.rs`; `cargo test --release
pacing -- --ignored --nocapture`), which plays with the real mechanisms: it walks
on the nav field to the pile with the most books per second of walking; a plain
click takes the top of the pile whatever it is (books it can't file yet go back
down where it stands); with Sifting Touch it seeks the coarsest group it has with
the most books in reach (an F when the group changes) and scoops only it, and
scoops again only at piles it can see; with the Gathering Charm ready, it sends
what is left where it gathered to the hub when most of it belongs in other rooms;
it reads (time per series and category by reading skill, nothing while Sort Sense
or Glimpse shows the way, Glimpse cast whenever ready); it files nearest slot
first, as Tidy Arms picks (a click per book, or per series with Bundle, the aura
at its rate); it walks to post the familiars riding with it (couriers round the
hub or at heaps of books far from home, shelvers at cases with books piling up
near them; idle ones come back by themselves) and runs their real code over each
trip; and it buys the cheapest skill it can afford, or favours one tech path
(`HUSHFOLD_PATH`). Costs are fitted to the purchase schedules in `tuning/`
(`tuning/retune.py`). Between slots it charges the straight line (no less than the
difference of their walks from where filing began): right once the aura files
through a case, optimistic before it. The late-game engine is Deeper Arms IV (V in
the Great Library) × Shelving Aura, so the aura's books-per-second rate is the main dial. History:
- 0.1.0 (aura 6/15/40 books/s, 11 m at III): ~1.0 h, the whole East Wing in ~16 min.
- 0.1.1: ~1.4 h, the East Wing the last ~30 min, last upgrade affordable at ~86% shelved.
- Loose piles: ~1.5 h, the East Wing still the last ~30 min, last upgrade at ~92%.
  Piles now spread, and the bot walks to the strays at their edges.
- Same game, honest walking (the bot used to walk through bookcases): ~2.0 h.
- The Great Library with the Hall's skills: ~16.6 h; every upgrade bought by
  2.8 h, every department open by ~7 h, then a flat ~6–7k books an hour. The
  skills run out in the first sixth; phase 3 rebuilds them for this.
- Phase 3 (skills by level, familiars at posts, the bot above): the Hall ~1.6 h,
  the Great Library ~10.6 h, purchases spread to ~9.4 h, every department open
  by ~5.5 h. Familiars shelve ~6% of the Great Library and carry ~8% to their
  rooms, about what walking to post them costs, while taking about half the
  lumens; the bot spends ~4% of its time on stairs.
- After the first playtest (tap and scoop, seeking, earned reading, spells,
  Homing Toss; costs fitted to purchase schedules in `tuning/`): the Hall ~1.7 h,
  the Great Library ~9.7 h, a new kind of skill every ~5 min and every ~11–25
  min respectively until near the end. Favouring one tech path, the Great
  Library takes 8.5 h (filing) to 13.1 h (hands): no path but filing has an
  engine of its own yet.
- Some series starting together (the Great Library), the bot hunting sets,
  familiars doubled, the whole-armful toss (X): series complete through the game
  rather than at the end; the Hall ~1.6 h, the Great Library ~8.6 h; by path
  the Great Library 7.9 h (filing) to 11.5 h (hands), familiars 11.1 h.
- The aura, the rush and Homing Toss only from in front of a case (the aura and
  rush reached through the back): the Hall 1.56 → 1.60 h, the Great Library
  8.5 → 9.6 h (filing 7.8 → 8.7 h). Costs not refit for it.
- The visual pass (each Great Library department its own layout): the Hall 1.60 h,
  the Great Library 9.76 h. Costs not refit for it.
- Earlier first veils (the East Wing at 40% of the West, from 60%; the Great
  Library's second room at a quarter of the Observatory, from half): the Hall 1.60 →
  1.57 h, the East Wing open at ~55 min (from ~65); the Great Library 9.85 → 9.87 h,
  its second room at ~65 min (from ~95). Costs not refit for it.
- Wading (the bot charged for the books along its walks): the Hall 1.57 → 1.55 h,
  unchanged within the run-to-run spread (its heaps lie off the aisles in front of
  the cases, and walking to them is ~2% of the bot's time); the Great Library
  9.87 → 10.28 h, 1,866 books shelved in the first hour (from 2,010). Costs not
  refit for it. A person walks a larger share of the time than the bot, so wading
  will cost them more.
- What the rooms ask (generation 5: the swap and its folios, the songs, the ward,
  the stopped clocks, the draught, the hearth's books left about, restless books;
  the bot reading the clocks' keys and taking them first): the Hall 1.58 h, as it
  was; the Great Library 10.20 → 13.11 h. Below the first floor nothing changes
  (the Map Room opens at ~3.75 h as before). The swap, two rooms' books crossing
  between them with folios filling the arms, files ~5k books an hour where the
  rooms' own heaps went ~14k, so the engine skills come later (Deeper Arms IV 4.6
  → 5.6 h, Shelving Aura III 5.4 → 6.8 h) and each room after it opens 1–1.75 h
  later (the Hearth Library 6.0 → 7.8 h). Costs not refit for it.
- 13b8150 → dc017fa (the 0.2.2 fixes, the celebrations): the Great Library 13.11 →
  13.23 h, the purchases parting from the run before by two books at ~67 min (not
  traced). Within one build the bot repeats itself exactly.
- Deeper Arms V (192 books, 9,000 ✦, the Great Library only, between Shelver III
  and Sift III): bought at 8.2 h with ~59k shelved, Sift III ~28 min later than
  without it; the Great Library 13.23 → 12.64 h. Other costs not refit.

## Rendering
Instances of the box, or of a mesh fitted to it (`gfx/mesh.rs`; an instance's
`mesh`, 0 the box): built in are the box and the paper birds' parts (familiars, the
Verse Gallery's cranes; small two-sided triangle meshes, `gfx/crane.rs`, one per
part, posed per instance); the library makes the rest as it is generated
(`Library::shape`): turned (lathe profiles: cylinders, spheres, balusters, jars; a
closed profile turns into a ring), extruded (outlines, bands, toothed wheels), swept
along a path (a lightning fork, a horn), merged, interned by content. Fitted to the
box, a mesh's instance is sized as a box is and its material reads it in the box's
coordinates; normals are smooth but at sharp creases, and the rounded edges and edge
lines materials draw on boxes are left off meshes (worked out branch-free: a branch
there pushed the scene shader past its register budget). Each set of instances
(fixed, per frame, translucent) is sorted by mesh and drawn a run per mesh from one
pair of buffers: static meshes after every static box, so a mesh on a wall shades
the wall behind it too (broad flat pieces on walls stay boxes). Each instance's
`kind` picks a procedural material in WGSL: wood, book, floor, stone (ashlar,
marble or brick, one branch-free set of courses wrapping round round meshes), rug,
emissive, plaque, window glass, paper, metal, cloth, leaf, crystal (faceted on
meshes), parchment (writing, maps, star charts, sheet music, coats of arms), folded
paper (a bird's sheet: its tint and print, lit flat per facet so the creases show),
clear glass, flames, mist and fretwork, each documented in
`gfx::kind` with what its colour and `param` mean. Materials work from the box's local coordinates, a
per-instance seed and the pixel's footprint, so fine detail fades out rather
than shimmers. The scene shader is register-bound: materials work out what they
need inside their own branch rather than keeping values alive across the switch
(a first version at 84 registers cost +25-30%); it is at its 64 on the Radeon VII,
so new heavy materials get pipelines of their own, as books, glass, flames and mist,
fretwork and the sky have (RADV_DEBUG=shaderstats,nocache prints the counts). Forward lighting with up to 64
point lights (the player's candle, familiars, then the library's lights nearest
the eye), wrapped diffuse, light through leaves and crystal, Blinn-Phong
highlights; a two-colour hemisphere ambient, shiny materials reflecting a simple
stand-in of the room; fog cooling with distance. Translucent things (slot ghosts,
the veil) are drawn in a pass that can read the opaque depth; moonbeams there
without a depth test, each the light along the eye's ray through a soft shaft in
closed form, stopping at the scene's depth and pooling on surfaces facing the
window; clear glass (`kind::CLEAR`, `fs_glass`) in a pipeline of its own there, the
room and the lights reflected in it, more at a slant, both sides of every surface
drawn (so glass is never made two-sided). Flames and mist are volumes in that pass
with a pipeline of their own (`fs_fx`), testing the scene's depth themselves as the
moonbeams do: a candle's teardrop drawn where the eye's ray passes nearest its axis
(a box the size of the flame: `library::flame`); a hearth's tongues read at four
depths; smoke and cloud the box's ellipsoid, its density summed in closed form and
stirred by noise; rain streaks in sheets fixed in its box. Fretwork is cut out in a
pipeline of its own (discard, alpha to coverage) so the rest keeps its early depth
test. A skylight (`kind::GLASS` param 1, `fs_sky`) shows the night sky along the
eye's ray, the moon up the moonbeams' line. Its stars lie on the sphere, a cell each in
rings round a level axis, so they look the same overhead from the floor and low from the
top gallery (they were first on a plane overhead, which seen low crowded them thirtyfold
and smeared them sideways); only the cloud keeps to a plane, as a cloud deck does. An
eyepiece's pane (param bit 2) is clear and adds fainter stars. Each department's room has a mood
(`game/mood.rs`): ambient light, fog and a tint on the library's lights, eased in
from its doorway as its sound is. 4x MSAA HDR -> bloom -> ACES tonemap (a touch of blue in the darkest
tones) -> egui. Held books are drawn in a second pass with cleared depth. Static
geometry is drawn a run per mesh, the boxes in the order they were laid down,
without culling.

Things that move (`library/motion.rs`) are looks only: nothing moving is in anyone's
way, and the world, books and saves never see them. A mover is a pivot and a motion
about it (spin, swing, bob, tick, slide), its parts laid down where they are at rest
(`Library::moving`); it may ride another (a moon on a planet's arm), and a light may
ride it (`light_riding`). Each frame every mover is posed from a clock kept in f64
(so a spin is as smooth ten hours in), and the parts of those within 70 m and in view
join the frame's instances. A posed part carries how far it has moved (`Inst::moved`),
and the materials seed and place their patterns where it was laid down: seeded from
where it is drawn, a swinging part's grain, leaves and facets were re-rolled every
frame and flickered. Meshing gears turn at rates that keep their teeth
together; clocks open at the time they were set to and keep it.

Lettering (`text.rs`) is set in sixteen faces built into the game (`text::Face`,
`assets/fonts`), so it reads the same on every system: the library's own (signs,
shelf labels, the Verse Gallery's words) in Cinzel's Roman capitals, and the books'
titles in theirs (see Book model). The HUD is set in Libre Caslon Text, the spines'
Caslon, with ✦ and ▼ from Noto Sans Symbols 2, also built in. The fonts are subsets
(`assets/fonts/subset.py`) but for three that reserve their names; their GPOS
kerning is written as a `kern` table, the only kerning ab_glyph and egui read.
Signs, labels and words are laid out at generation into glyph quads, one static draw
after the opaque scene, depth-biased onto the surfaces under them (testing depth,
not writing it). Every face's glyphs are cut from one signed-distance atlas built at
startup (64 px to the em, 1632 glyphs in 2048 x 2272; exact distances to outlines
flattened to a twentieth of a pixel, or 8 and 12 pieces a curve at most as before,
each segment measured from the texels near it only; threaded, ~40 ms; mipmapped), so
they stay sharp up close. Each is lit like its surface (gold leaf, ink) or glows;
small letters are set a little bolder, and those under about four pixels to the em
fade out rather than shimmer. Names are therefore read in the world, at the distance
their size allows (a category board from ~20 m at 1000 pixels tall, a shelf's keys
from ~3 m); only the Signposts' guides are drawn over the scene, and never over a
board in view: its name stands above the board while its own letters are under
12 px to the em, and then only its marker does.

Books have a pipeline and fragment shader of their own (`fs_book`): their material
needs more than the rest of the scene's, whose shader sits at 64 registers on the
Radeon VII (four waves; past 64 it drops to three, the +25-30% above); splitting
them off also took the book branch out of the scene shader. A book's box is its
envelope: the rounded spine with its raised bands and grooved joints, the boards'
rounded edges and rubbed corners, and the page block sunk between the boards are
drawn on its faces, the page block shaded where the eye's ray meets it (the squares
at head, tail and fore-edge, the fore-edge hollowed to match the spine, the headband
in the recess). Books in hand, few and nearest the eye, are modelled in the round
instead (`gfx::books::model`, built each frame: two boards, the sunk page block, a
rounded spine with its bands standing out, grooved joints, all inside the box) and
read by the same material as the points of the box they stand for. The material
reads the library's book table (`gfx::books::table`; made once per library, ~40 ms
for the Great Library, and handed to the renderer with the lettering): each
series' look, face and where its lettering goes, glyphs cut from the lettering's
distance-field atlas inside the shader: found by bisection over each line, with the
neighbours whose cells may reach the point (kerned capitals overlap, Fell's Q trails
its tail under the next letter). So a title follows its book wherever it is drawn
(shelved, piled, flying, held) with no work per book on the CPU, and fades below four
pixels to the em as the signs' do. Binding materials
(leather grain, cloth weave, marbling, mottle: a 64 mm tile, mipmapped) are drawn at
startup (~20 ms). Edges of regions within a face (labels, marbled sides, boards'
edges) are antialiased over the pixel's footprint, and fine relief (bands, bevels)
fades with distance. Book-dense views cost within ±3% of the plain boxes on the GPU
(the split paid for the material).

`scene.rs` keeps books lying still (in piles, shelved, or held by a stopped clock) and the ghosts of empty
slots in 8 × 6 × 8 m chunks with their own GPU buffers. Each frame every book's
state and Loose's draw version (bumped when a book comes to rest, leaves its rest,
or starts or ends a fall) are compared with what its chunk was built from; only
changed chunks are rebuilt and uploaded. Books on the move (flying, falling,
filing, carried, flying to the hand) are drawn per frame. Chunks outside the view
frustum are skipped; the rest are drawn after the walls and floors, nearest
first. F3 shows GPU time from timestamp queries where the adapter has them.

## Sound
A warm, quiet library at night, with a middling amount of magic: real things
(paper, wood, fire, rain, a clock) carry most of it, and the magic is a few soft
bells and glints where something magical happens. Everything is synthesised;
`audio::engine` mixes on the output stream's thread, a 256-frame block at a time:
- **Effects** are banks of clips (synthesised on a thread at startup, ~0.35 s;
  plays before then are skipped), each play a random variant at a slightly
  random rate. `play` sounds at the ears (the interface, the player's own
  doings); `play_at` from a place: panned by bearing (never wholly into one ear),
  quieter, duller and more reverberant with distance. Bursts of one effect thin
  out (`crowd`), so the Aura's and Rush's flurries of filing stay soft.
- **Places** (`Place`): each has a bed (room tone, weather, its flavour as
  scattered grains and rung tones) and its reverb. Room tone is a low hush only,
  below a few hundred hertz: a faint high band in it once sat under every sound
  as audible static. `game/sound.rs` sends the
  weights each frame: a room fills in from its doorway and spills out into the
  atrium; the engine eases between them over a second. Fires are found by their
  light (a bright flicker near the floor) and heard from where they burn;
  familiars on the wing beat their paper wings where they fly: a soft push of air
  through paper on each downstroke, in time with the beat the bird is drawn with
  (`Scene::wings` carries it), fluttering a little, with the paper's faint snap at
  the bottom of the stroke, and silent while it glides. A shelver's are deeper and
  slower (~1.9 beats a second, air round 400–600 Hz), a courier's lighter and
  quicker (~2.9, round 650–1000 Hz); both are dulled above ~2 kHz. One circling 3 m
  off peaks −28 to −31 dBFS (a footfall −27). The first wings (noise round 1.4 kHz
  at a random 6–8.5 beats a second, apart from the drawn beat) peaked −26 with 30%
  of their energy above 3 kHz; now 3–6%. Posting a familiar and taking it back
  (`Unfold`, `Fold`) sound its role's wings, in one of three voices each.
- **Music** is composed a piece at a time (key, mode, metre, ensemble of music
  box, celesta, felt piano, harp, pad and bass, progressions, a motif and its
  answer in A A B A), then a quiet spell of 35–95 s. Tonal effects and the
  ambience's bells are written in D pentatonic and moved to the relative major
  of the piece's mode, so they always sit in its key.
- Levels at default settings: music ~−33 dBFS RMS, place beds ~−48 to −50, a
  near thunk peaks ~−18, a category's fanfare ~−13. A look-ahead limiter at
  −6 dBFS and a soft knee guard the sum; the busiest scenes measured (Aura III,
  Rush) peak at −9 to −11, so it rarely acts.
- **Output** (`audio/output.rs`): a thread of its own keeps one stream open on the
  output chosen in the settings, or the system's, and opens it again when the
  choice changes, when the output goes or comes back, or (through cpal) when the
  system's output changes; it looks every 2 s. While nothing plays the mix, the
  engine keeps up with the game's scene and gains but passes over the effects
  asked for, so none play late in a heap when sound returns. On Linux the game is
  a client of the sound server (PulseAudio's protocol, which PipeWire speaks; the
  pure-Rust `pulseaudio` crate), so it is a stream there named "Hushfold Library",
  left to follow the system's output and movable from any mixer. Elsewhere, or
  with no server, cpal opens the device as it is set (never setting its rate,
  which on macOS would change it for everything playing), and the engine's 44.1
  kHz is resampled (Catmull-Rom) and spread over its channels. Before, rodio asked
  ALSA for its "default" only: without `pipewire-alsa` that is a card's own
  hardware, and with the card busy rodio fell back to ALSA's JACK plugin; mixers
  saw neither. cpal 0.18's own PulseAudio host was passed over: it names every
  stream `cpal-pulseaudio-<pid>` and pins even the default output's stream to the
  sink that was the default when it opened.
- **Scripted runs** play nothing: the mix is rendered in step with their fixed
  60 Hz frames (`Audio::taped`, a fixed seed, the clips synthesised before the
  first frame), 735 samples a frame, and written beside a clip's frames while one
  is recorded; else let go. So a clip's sound is in step with it however slowly
  its frames are drawn and encoded, and no run made for pictures or tests is
  heard on the player's speakers.

### Wanted next (sound)
- Footsteps by surface (boards, stone, rugs, stairs) and by pace.
- Occlusion: a ray from the ears to a sound to muffle it behind walls and floors
  (familiars filing two floors up are only dulled by distance now); the reverb
  sized from the room's actual volume rather than set per place.
- Emitters placed by the library itself (`lib.sounds` beside `lib.lights`): the
  great clock, the rain window, the egg, the harp, so each is heard from its
  place rather than room-wide.
- A soft sound for the Gathering Charm's stream of books in flight, and for a
  toss charging.

## Persistence
Deterministic world from a seed, the same on every platform: world code does its
float maths with the `libm` crate (and glam with its `libm` feature), not the
platform's maths library, which rounds sines and powers differently in the last
bit on Windows and from one glibc to the next; the Great Library's heaps settled
those bits into books centimetres apart. `clippy.toml` forbids the std calls
outside audio. Save = seed + shelved/held/in-flight ids +
lumens + upgrade levels by name (and those turned down) + the poses of loose books that moved from where
they were generated (books in the air are saved where they are and fall on
load), JSON, autosaved. Each game is a file of its own in
$XDG_DATA_HOME/hushfold/saves/ (%APPDATA% on Windows), `<n>.json` numbered in the
order games were begun (never reusing a number), naming its library and, for the
save list, how many books it has (`saves.rs`). The title screen opens over the save
written last (Continue plays on there) and lists the rest to open or delete;
opening one builds its library, which blocks for up to ~1.5 s behind an "Opening…"
card. Settings live in settings.json beside the folder. Before the list each
library had one save there (save.json, the Great Library's great.json); the first
run with the list copies them in, library written in and times kept, and leaves
them be (`saves::import_old`). A save is stamped with the generation of the
library it was made in (`game::generation`): saves name books by index, so one
from another generation starts fresh, kept aside as `<n>.old.json`, as does one in
another save format (`SAVE_VERSION`) or from another seed; nothing older is
migrated. Such a save opens only from Load, whose row says it will start fresh:
Continue, and the library behind the title screen, are the latest save that opens
as it was. A copy set aside is never listed, deleted with its save, or numbered
over. The save list is imported into a folder beside its place and moved there
whole, so an import cut short is made again next run. Each generation is bumped
whenever where its books go changes. The Hall's (pinned by
`hall_generates_as_before`) was 0, as 0.1.x saves have it, until the titles were
rewritten: 1 (kept when the maths moved to libm, which moved 176 loose books by
at most 3 µm). The Great Library's was 2 after the visual pass, 3 after the
titles, 4 after the move to libm (46 loose books moved more than a centimetre). Titles are drawn from the same random values as before, so every series
keeps its volumes, colour and sizes; only the alphabetical order, and so the
shelving, changed (the Great Library's shelves now fit one more series). It
was 5 when the upper floors were relaid (`library/upstairs.rs`): nothing below the
first floor moved, so a save of generation 4 loads as long as the Map Room is still
veiled in it (it could not have touched anything that moved); one with the Map
Room open starts fresh as before. `great_library_below_the_first_floor_generates_as_before`
pins what that relies on: every book's series, volume, size and slot, and where
every book starts but those starting upstairs.

## Store art
Everything for the store page is made by scripted runs (`promo/`), so it is made
again as the game changes rather than redrawn: screenshots (`promo/shots`), clips
for a trailer with their own sound (`promo/clips`, `record` ... `stop`: frames piped
to ffmpeg, the mix written in step), and capsules cut from 4K screenshots with the
logo laid over them (`promo/capsules.py`). Scenes needing a state of play get it
from the cheats (`cheat finish category`, `cheat shelve`, `buy`) in a fresh library
each (`library hall`), and wait for the toasts that learning raises to fade.
Clips are played rather than filmed: a stand-in player (`drive.rs`) walks and looks
through the inputs a person's hands give, toward what the script points it at
(`go`, `aim`, `until`), and the game moves it as it moves anyone, footfalls, bob and
furniture included. Its walks take the nav grid's routes round the furniture,
turning to the way before setting off and slowing to stop. Its eyes move as a hand
on a mouse aims (the optimized-submovement picture): a minimum-jerk sweep whose
length grows with the log of the distance (Fitts), falling a little short or now and
then past, the pitch trailing the yaw; a beat; a smaller correcting sweep. Small
errors are followed smoothly, keeping pace with a mark that moves (one passed at
arm's length swings by at 150 deg/s), and a hand at rest is still. Looking round a
room (`slow`) goes a part of the way at a time. The eased `glide` of a camera, which
read as a slew between actions, is kept for stills. The logo (`promo/logo/make.py`)
is the name in Cinzel, the face of the library's own signs, set as outlines in the
HUD's gold, under a folded-paper crane (the familiars) alighting on an open book
before a crescent moon: the night library and its paper helpers.
