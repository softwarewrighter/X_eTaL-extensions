# three

Interactive 3D in a browser. An X_eTaL program writes a scene as the
calls of a player (three players: a city, a game's board, an assembly
cell) -- the same text the blender extension's Cycles.xtl
writes for a ray-traced film -- and here a player written with
Three.js draws those calls in real time: ride the camera's flight, fly,
or walk. The first scene is the neon city: 240 lots worked out as
arrays from a seed, so another seed is another city, built in the page
by X_eTaL compiled to WebAssembly.

Live: <https://softwarewrighter.github.io/X_eTaL-extensions/three/live/>

- Package: `extensions/three/` (`extension.toml`; library
  `xetal_ext_three`: `libxetal_ext_three.dylib` on macOS, `.so` on Linux)
- Facade: `lib/Three.xtl`, recommended alias `th:`
- Native crates: none beyond the SDK (in a browser, `js-sys` and
  `wasm-bindgen` to reach the page)
- Vendored: Three.js 0.170.0 (MIT), the passes the player uses and
  its glTF loader, in `web/static/vendor/three/` with its license;
  nothing is loaded from another site

## Functions

| Native name | Arity | X_eTaL type | What |
| ----------- | ----- | ----------- | ---- |
| `about` | 0 | `Unit -> Char` | the extension's name and version |
| `show` | 1 | `Char -> Int` | draw a scene in the page, in place of the one before; how many calls it holds. From the command line there is no page and nothing is drawn |
| `page` | 2 | `Char Char -> Int` | write a directory to serve -- the page, the players, Three.js and the scene's calls; how many files. Under the working directory (or `XETAL_THREE_ROOT`) |

## From X_eTaL

```
"th:" u_se< "Three"
"nc:" u_se< "NeonCity"
scene := (7, "media", 1280, 720, 30, 24, "GPU") nc:c_ity 0   # seed 7: the film's city
th:s_how! scene                                    # in a page: draw it
"work/city" th:p_age! scene                        # from the command line: a directory to serve
```

Run with `xetal-x --ext extensions run PROGRAM` (see the repository's
docs/bridge.md); NeonCity.xtl is in `extensions/blender/demos`.

## One scene, two players

A scene is text: one call a line, each a table of numbers.

```
facade('skin 0', nums('0.04 0.04 0.06', 3)[0], ...)
boxes('towers 0', nums('-19.5 -234.5 30.7 14.5 16.5 61.5 0.0 ...', 7), 'skin 0')
fleet('cars', 'car', nums('-2.6 232.5 0.0 -2.6 76.0 0.0 ...', 6))
fly(nums('0.0 3.0 6.0 9.0 12.0 15.0', 6)[0], ...)
```

The blender extension puts its player, `cy:head`, in front of that
text and Blender runs it as Python: Cycles ray-traces a film. The same
text is JavaScript, and `web/static/player.js` defines the same
functions with Three.js: `stage`, `look`, `sky`, `bloom`, `surface`,
`neon`, `facade`, `wet`, `screen`, `boxes`, `sign`, `model`, `fleet`,
`lamps`, `fog`, `steam`, `fly`. Each reads its numbers and decides
nothing about the scene.

| In the film (Cycles) | Here (Three.js) |
| -------------------- | --------------- |
| puddles reflect by tracing rays | the street mirrors the city by drawing it a second time, upside down |
| screens, signs and lamps light walls and street, with shadows | lamps light the street and plain surfaces; nothing casts a shadow; screens and neon glow (bloom) but do not light |
| haze scatters light; steam is a volume | haze is a fade with distance; steam is a flat sheet facing you |
| windows and puddles from Blender's noise | the same rules with other noise, so they fall in other places |
| a video on a screen (`cy:r_eel`), a slide show as a video (`cy:s_lides`) | the video (one decoder, however many screens show it); the slides as stills faded one into the next, no decoder |
| depth of field, motion blur | neither |

### Its tables, typed, in the live page

Nearly all of the city's text is numbers: 96 of its 103 KB are the
tables of `boxes`, `lamps` and `fleet`. Written as text, X_eTaL formats
each number and the player reads it back. The live page skips both:
its program gives the 26 large tables first, as one value, and then
calls that refer to them by number.

```
nc:t_ables 7                                       # the large tables, to the page as arrays
th:s_how! ("media", 1280, 720, 30, 24, "GPU") nc:c_ityTables 0
```

```
boxes('towers 0', table(3, 7), 'skin 0')
lamps('lamps', table(24, 8))
fleet('cars', 'car', table(25, 6))
```

The page runs the program on the evaluator itself and reads each
top-level value as it is given (`run_keeping` in `web/shell`): the
tables, a vector of boxes, become ABI arrays through
`crates/xetal-ext-values` (`boxed`) and reach the player as Float64Arrays
(`xetalThree.tables`), before the calls that read them with
`table(i, k)`. The rest of the city stays text, 6.5 KB of it. Floats
stay `f64`, so the player is given the same numbers the text gives: the
page test checks, for two seeds, that every table holds exactly the
numbers of the text city's `nums(...)` in its place, and every other
line is the text city's.

- Built in headless Chrome on an M1 Max (`just build-time`, seeds 7, 8
  and 42, five loads each, alternating the two pages, 2026-12-12): about
  120 ms a city as text, 106 ms with the tables typed. The rest is
  mostly X_eTaL loading and checking NeonCity.xtl and Cycles.xtl, and
  the player making the scene.
- Shots of the two pages at the same moments are the same, byte for
  byte (the page itself varies a little from load to load: its screens
  play videos).
- This is the page's own way, not a call from X_eTaL: until X_eTaL has
  a native hook (the repository's docs/xetal-asks.md, E1), `th:s_how!`
  takes text, and a program run from the command line (Blender's film,
  `th:p_age!`) writes the tables as text, `nc:c_ity`, as before.

## A game's board

A second player, `web/static/board.js`, draws a board: a scene whose
first call is `view`. It was asked for by a game written in X_eTaL
(sw-fun/evolving-game), whose view library writes these four calls,
a line each, with x east, z south and y up, in tiles (and `tiles`
with a model, below):

```
view(848, 527, '#1d1f2b')
camera(nums('9.525 0.0 9.525', 3)[0], nums('0.612 0.5 0.612', 3)[0], 28.284)
tiles('road', '#b9a37a', nums('10.5 4.5 0.5 10.5 5.5 0.5 ...', 3))
piece('walker', nums('6.5 10.0 0.5 0.0 -1.0', 5)[0], 'walk', 10.6, nums('6.5 9.875 0.5', 3)[0], 0.05)
```

| Call | What it draws |
| ---- | ------------- |
| `view(w, h, background)` | the picture's size in its own units, and the color behind the board; the whole view is fitted into the page's element |
| `camera(target, direction, scale)` | no perspective: looking at `target` from along `direction`, `scale` view units to a tile. With the direction 30 degrees up along the board's diagonal, a board point (x, z, y) is drawn where an isometric picture's map puts it, so a click goes back to a tile through that map's inverse |
| `tiles(kind, color, nums(.., 3))` | every tile of a kind in one instanced call: `x z y` is a tile's middle and its top, and the tile is a column from the ground to that top, its south and east faces darker |
| `tiles(kind, color, nums(.., 4), model)` | the same kind drawn with a model, `models/NAME.glb`, instanced at each tile. A row is `x z y base`: the model's origin goes to `base`, on a column from the ground to it; until the model has come, and when there is none, the column is drawn to `y` as before. A row of three stands the model on the column's top; a row of six, `x z y base hx hz`, turns it to face `hx hz` |
| `piece(model, from, clip, t, to, dt)` | a piece: `from` is `x z y hx hz` (where it is, the way it faces), `clip` and `t` the model's animation and the time into it, `to` is `x z y` where it will be in `dt` seconds |

- A piece's model is `models/NAME.glb` beside the page (`models` in
  the page's setup names another folder). Until it has come, and when
  there is none, the piece is a plain shape: a body, a head, and a
  nose the way it faces.
- Between a program's ticks the player moves each piece from `from` to
  `to` over `dt` seconds and runs its clip on from `t`, at the
  display's rate: the program runs at its own tick, not once a frame.
- A scene shown again changes the board in place: a `tiles` line that
  is the same text is kept as it is, and pieces are matched by model
  and order (the second `walker` is the second `walker` of the scene
  before), so a tick costs only what moved.
- A call the player does not know is skipped and every other line
  drawn, so a scene written for a newer player is still shown by an
  older one; `count().unknown` is how many the last scene had, and the
  page's status line says so.
- A click is given to the page's `onPoint(x, y, event)` in the view's
  units. The player decides nothing about the game: which tile that is
  is the program's to work out.
- `?t=SECONDS` holds every piece that long after its tick (a still).

### Light

Three calls light a board (`web/static/board/light.js`); each is kept
by its line, and a line gone puts that thing back to the board's
default.

```
sun(nums('-0.6 0.5 0.3', 3)[0], '#fff1dd', 2.5)
sky('#9fb4c8', '#5e6b78', 0.8)
fog('#aab4bd', 0.012)
```

- `sun(direction, color, strength)`: the direction toward the sun (x
  east, y up, z south), its color and how strong it is. The sun casts
  shadows: tile columns, tile models, pieces and terrain cast and take
  them.
- `sky(top, horizon, strength)`: the sky's light, top from above and
  horizon from below; a camera with perspective sees it behind the
  scene, and the board's own camera keeps `view`'s background.
- `fog(color, density)`: fog with distance; what is d tiles away keeps
  exp(-(density d)^2) of itself. Under the board's own camera, which
  has no eye, distance is from the front of the picture (the ground at
  the bottom middle of the view).
- With none of these lines a board has a sun from the west
  (`-0.7 0.9 0.35`, `#fff4e6`, 2.6), a sky (`#cfdcf0`, `#7d7668`, 1.1)
  and no fog. Of the same call twice, the later line counts.
- Shadows (one 2048 map), tone mapping (AgX) and ambient occlusion are
  always on, so a color a scene gives is recognizably itself but not
  exactly its number (AgX takes some saturation; `view`'s background
  is exact). The option `occlusion: false` of `board()` draws without
  occlusion, straight to the screen: the cheap way.
- Limits: under an eye, shadows reach 30 tiles; occlusion is worked
  out from depth on the screen, needs WebGL2 with half-float targets,
  and also darkens see-through things drawn over a corner.
- Measured in headless Chrome on an M1 Max only: 2.8 ms a frame at
  1280 by 800 against 1.2 ms before (1.7 ms without occlusion); not
  yet on integrated graphics.

### Water

`water(nums('x z y ...', 3), ints('a b c ...', 3), nums('fx fz', 2)[0], '#3f6f8f')`
(`web/static/board/water.js`): a water surface: its corners, its
triangles as three corners each, counted from 1, its flow (tiles a
second along x and along z) and its color.

- Kept by its line: a scene shown again with the same line leaves the
  water alone; a changed line replaces that surface. A scene may hold
  several.
- A triangle may be written either way round. An index that is 0, too
  large or not whole is an error that names the triangle.
- The surface ripples along its flow from the board's clock alone, so a
  held clock gives the same picture every time and showing a scene
  again restarts nothing. Still water (`0 0`) shimmers slowly.
- It mirrors the sky's colors (the view's background at the horizon,
  the sky light's color overhead), more at a glancing angle. Nothing
  else is mirrored: the scene is not drawn a second time for it.
- Foam is drawn where the water meets anything solid: a bank, a beam, a
  piece standing in it, and downstream of what stands in the flow. The
  player draws the scene once more each frame from straight above into
  a small map (about 24 dots a tile), so the foam is the same with and
  without perspective. Shallow water is clearer and lighter than deep.
- Limits: water under other water as seen from above (a fall over a
  pool) takes the higher surface's foam; a shape that is not closed,
  seen from its back, reads as solid; see-through things, points and
  lines make no foam. Water takes the board's lights, shadows, fog and
  tone mapping as any other surface; it casts no shadow, is flat (its
  ripples are light, not shape) and is not seen from below.

### Particles

```
particles('smoke', nums('8.5 6.5 1.1', 3)[0], 12, nums('0.25 0.1', 2)[0], 7)
```

Smoke, dust, a splash, fire, embers (`web/static/board/particles.js`):
the kind (`smoke`, `dust`, `splash`, `fire` or `embers`), the place
they come from (`x z y`), how many a second, the wind (tiles a second
along x and z) and a seed.

- Smoke rises, spreads, fades and leans with the wind; dust is low,
  short and pale; a splash throws drops up that fall back to the height
  they came from; fire is bright and short and flickers upward; embers
  are a few bright points that drift up and die.
- Nothing is simulated: where a particle is depends only on the board's
  clock, the emitter's seed and the particle's number, so a still at
  `?t=5` is always the same picture, and a scene shown again with the
  same line restarts nothing. Particles are born from the moment a
  scene first holds an emitter (the clock's 0 for the first scene, and
  for every scene of a still), so smoke builds over its first seconds.
- A game moves or changes an emitter by changing its line, keeping the
  kind and the seed (dust at a walker's feet: a new place each tick).
  Particles already in the air keep the old place, rate and wind and
  finish; the new numbers apply to those born from then on. An emitter
  whose line is gone stops, and what it had in the air finishes. A
  one-time splash is a line held for a few ticks. Give emitters of the
  same kind different seeds.
- All particles are one draw call. An emitter has at most 600 particles
  alive (a higher rate is lowered to fit: smoke 119 a second, dust 532,
  splash 642, fire 684, embers 184); a scene has at most 20000 in all,
  beyond which the emitters made last draw nothing, with a warning on
  the console.
- Particles are not sorted by depth, cast no shadows, and do not soften
  where they meet a wall; a splash does not know where the water is.
  Fire and embers are part added, part covering (purely added they
  washed out to white in daylight).

### Terrain

Ground that is ground: a mesh the program works out, and its material
(`web/static/board/terrain.js`).

| Call | What it draws |
| ---- | ------------- |
| `terrain(name, nums('x z y ...', 3), ints('a b c ...', 3), nums('r g b ...', 3))` | the terrain of that name: its corners, its triangles (three corners each, counted from 1 as X_eTaL counts: the first corner is 1) and a color a corner (0 to 1, the parts of a `#rrggbb` color over 255). Lit and shadowed, its normals smoothed over the triangles round a corner |
| `ground(name, 'grass', 'snow', nums('w ...', 1))` | that terrain's material: two named textures and a blend a corner, 0 the first and 1 the second. The corner colors tint it (white shows the texture as it is) |

- `beyond(y, 'grass', '#ffffff', nums('x0 z0 x1 z1', 4)[0])`: ground
  that goes on to the horizon at height y, so a terrain does not end
  in the air: a named texture as `ground`'s and a color that tints
  it, kept round the eye wherever it goes, taking shadows and fog. The
  fourth argument, which may be left out, is a rectangle not drawn
  (west, north, east, south): where the program's own terrain is, so
  a valley or a river bed there lower than y is not covered. A
  terrain whose edge comes down to y meets it without a seam.
- `ints(text, k)` reads whole numbers as `nums` reads numbers.
- Either winding will do (both sides are drawn); keep one over a whole
  terrain. A triangle naming a corner that is not there is an error
  that says which.
- A named texture is `textures/NAME.jpg` (or `.png`) beside the page
  when there is such a file (`textures` in the page's setup names
  another folder). Otherwise it is one the player makes: grass, snow,
  dirt, stone, sand, mud. A name with neither is plain white.
- A texture covers 4 by 4 tiles and repeats, laid on from above and,
  where the ground is steep, from the side, so it does not stretch
  down a slope. Between two of the player's own textures the edge is
  ragged (the second lies first in the hollows of the first); files
  fade evenly.
- The two calls may come in either order and either may change alone.
  A `terrain` line that is the same text costs nothing when a scene is
  shown again; a changed one replaces the mesh, and when it has as
  many corners and triangles as before the numbers are written over
  the old ones (about 4 ms for 10 000 triangles on an M1 Max, nearly
  all of it reading the line's numbers).
- Without a `ground` line a terrain is its corner colors alone. A
  terrain is a sheet with no skirt: at the board's edge you see under
  it unless the program adds edge triangles.
- Measured in headless Chrome on an M1 Max only (about 2 ms a frame at
  10 000 triangles); not yet on integrated graphics.

### A camera that walks: `eye`

`eye(nums('x z y', 3)[0], nums('hx hz pitch', 3)[0], 60)` in place of
`camera` gives a view with perspective from where you stand
(`web/static/board/eye.js`).

| Argument | What it says |
| -------- | ------------ |
| `x z y` | where the eye is, in tiles: x east, z south, y up. y is the eye's own height; the program adds what it stands on |
| `hx hz pitch` | the way it looks: a heading along x and z (any length; `0 -1` is north) and a pitch in degrees up from level. A heading of `0 0` keeps the way it faced |
| lens | the field of view from the picture's bottom to its top, in degrees (60 is a walker's view) |
| dt (optional) | the seconds the eye takes to come here from where it was: a tick's length, as `piece` has. Without it, the time between this scene and the one before (at most 0.25 s) |

- A scene with an `eye` line is drawn through it; a `camera` line gives
  the picture back to the board's own camera (the later line wins).
  Near and far are 0.05 and 400 tiles.
- Between ticks the eye glides from where it is drawn to where the new
  line puts it, the heading turning the short way round, so a walk sent
  20 times a second is smooth at the display's rate. The first scene
  with an eye puts it there at once.
- `?t=SECONDS` holds the eye that long into its glide over `dt`; with
  no `dt` it is where the line says.
- The program moves the eye; the player only looks. A page that gives
  `onInput` (in `board`'s options, or `live.js`'s setup) is told what
  is held and how far the pointer went, 20 times a second
  (`inputRate`) while anything is held or moved:
  `{ keys, pressed, released, look: [dx, dy], locked, eye, seconds }`.
  `keys` are `KeyboardEvent.code` values held now (`KeyW`,
  `ShiftLeft`; `Mouse0` for a button while the pointer is locked),
  `pressed` and `released` what changed since the report before (a
  short tap is in `pressed`), `look` the pointer's movement in pixels
  while it is locked. A click on the picture locks the pointer; Esc
  frees it. The page turns these into its program's event lines.
- Through an eye `onPoint` is not called: a click with the pointer
  locked is `Mouse0` in `pressed`, on the middle of the picture, along
  the way the program said the eye looks.
- Checked headlessly with made-up key and pointer events; a real
  locked pointer has not been tried.

### A game's page

`web/static/game.js` plays a game: an X_eTaL program kept running in
the page (the shell's `play` and `page` modules, `web/shell/README.md`),
given a line an event and drawn by the board player after each. The
page gives every choice of the game's as setup; `game.js` knows no
game.

```
import { game, named } from './game.js';
const play = game(window.wasmBindings, {
  view, flat,                          // the board's element, the picture's
  tick: 0.05, tickLine: (s) => `tick ${s}`,
  keyLine: named({ ' ': 'space' }, (name) => `key ${name}`),
  clickLine: (x, y) => `click ${x.toFixed(1)} ${y.toFixed(1)}`,
  board: { models: './models/' },
  onPrinted: (text) => {}, onOver: (error) => {},
});
play.start();
```

- The clock gives a tick's line every `tick` seconds; a late timer is
  caught up `catchUp` ticks at most (4), a hidden tab gets none.
- A click is in the view's units, from the board (`onPoint`) or from
  the flat picture (the SVG's own map).
- Each picture the program shows (`[]S_HOW`) is put into `flat`; its
  `<metadata id="scene">` is drawn by the board into `view`, and `flat`
  then has the class `solid` (hide there what the board draws:
  `#flat.solid .flat { display: none }`). With no WebGL, or no scene
  in a picture, the flat picture is shown whole.
- The page's Rust is a `Page` (program, files, linked extensions) and
  `xetal_ext_shell::game_page!(PAGE)`, which exports `start`, `event`,
  `picture`, `printed`, `error`, `over`, `stop`, `files` and
  `rendered` to the page.
- Tried end to end in headless Chrome from a page outside this
  repository; no page here uses it yet.

`th:s_how!` and `th:p_age!` take a board as they take a city: the
page's controls (`live.js`) choose the player by the scene's first
call. `just ext three board` writes `tests/board.xtl`'s small board to
`work/board`; `just ext three serve board` serves it.

## An assembly cell

A third player, `web/static/cell.js`, plays an assembly cell's
timeline: a scene whose first call is `cell(name, w, h)`, as the cell
extension writes it (`ce:s_cene`, extensions/cell/docs/README.md).
Its calls -- `fixture`, `rig`, `track`, `part`, `attach`, `ghost`,
`step`, `expect` -- are in the cell's frame (millimeters, Z up); the
player hangs everything from one group turned to Three.js's Y up, and
the cell's `.glb` models (meters, Y up as glTF has them) from groups
that turn them back. An arm's joint is its node `arm_jN`, turned about
its local y (glTF's name for the joint axis Blender called z). A part
attached to an arm moves with its flange between two times and stays
where it was left (attached to `stage`, it turns with the vise); a
ghost is drawn faint where a part will end. `heat(id, rows)` gives a
part's temperatures over time (its body, each pin's hottest lead
segment), drawn as a glow from 100 C, and `joint(name, part, xyz,
rows, result, t)` a joint's solder, a ball on its part that grows,
glows while molten and takes its result's color once frozen (a weld: a small nugget, gold when welded, dull when weak, dark when blown out). `station(id, tool, housing,
rows)` draws a tool station: its housing (a box), its tool's model at
the mount's pose over time, and a pole between them. The stage's track
is the positioner's: turn, tilt and offset (an older track, the turn
alone). Close up
switches the camera to the work zone and back (`?view=close` starts
there).

The page has a play button, Previous step and Next step (and the left
and right arrow keys), the time, a scrubber, a speed and the list of
steps (click one to go there). Stepping goes through the list an item
at a time, as a debugger steps: Next step plays the next command from
its start to its end; Previous step goes back to the start of this
command, or of the one before when already at a start -- steps that
start together (a reset, then a tool taken) are each their own. And
`window.cell`, an API as console-3D's `window.selectric`: `await
cell.play(from, to)`, `cell.seek(t)`, `cell.next()`,
`cell.previous()`, `cell.state` (the time, each arm's joints and
flange, each part, the stage, the step) and `cell.stop()`. `?t=SECONDS` holds
a moment; `?check` seeks every `expect` and writes how far the drawing
is from the simulator's numbers into `#check`, which
`scripts/cell-check.py` reads from headless Chrome.

## The pictures on the screens

About a third of the city's screens play pictures worked out from the
time (bars, rings, rain, tiles). The rest show real ones, small copies
kept in `web/static/media` (37 files, about 2 MB; nothing comes from
another site):

- two slide shows, each still held four seconds and faded into the
  next: illustrations from the author's blog, and X_eTaL demos;
- six short looping videos: a matrix product flown through (the great
  screen), a voxel world, a Rubik's cube turning, the CoSy logo, Life
  on a torus, a stone turning -- this repository's recordings and two
  of the blog's animated pictures.

`media.toml` lists the sources and `just ext three media`
(`scripts/city-media.py`) makes the copies; `SOURCES.md` beside them
says where each came from. NeonCity.xtl says which kind of screen
plays what (`nc:s_creens`). A slide show costs a browser nothing to
decode, and a video is decoded once however many screens show it.

## The page

- **Ride** follows the film's flight, again and again. **Fly** and
  **Walk** start where you are: click the picture, then W A S D and
  the mouse; E and Q rise and sink (flying); Shift is faster; Esc
  frees the mouse. Towers, bridges and pylons stop you, flying or
  walking.
- **Seed**: Build makes the city of that number, Another a random one.
  X_eTaL runs in the page and takes about a tenth of a second; the
  status line says how long, and how many tables reached the player
  typed.
- **About** opens what a footer would say -- copyright, license, the
  repository, the X_eTaL commit, and the build's host, commit and time -- with
  the program that ran for the seed and, in sections that open, the
  sources of NeonCity.xtl and Three.xtl, all drawn as X_eTaL draws
  them, in color.
- `?t=SECONDS` holds the flight at a moment, `?hud=0` hides the
  controls, `?seed=N` builds that city first, `?mode=fly` or `walk`
  starts there, `?about` opens About, `?bench` puts the frame rate and
  the slowest frame in the page's title (to measure from outside).
- A video plays only while one of its screens is in view and near,
  and holds its frame otherwise; slide pictures go to the graphics
  card as they arrive; a machine that falls under 40 frames a second
  is given fewer pixels to draw.

## Demos

1. `demos/city.xtl` (`just ext three city`): the film's city written
   as a directory to serve, `work/city`; `just ext three serve city`
   serves it at <http://127.0.0.1:8470/>. No WebAssembly: the calls
   were worked out on the command line.
2. The live page (`web/`, `just ext three live-serve`): X_eTaL and
   this extension compiled to WebAssembly, the city built from the
   seed you give. `just ext three publish` copies it to
   `pages/three/live` for the site.

`just ext three ride` records the ride from the page itself (headless
Chrome, no window) as `work/city/ride.mp4`.

## Build and test

```sh
just build      # the native library and xetal-x
just test       # Rust tests (rust/tests) and reg-rs tests (tests/)
just list       # the functions as xetal-x sees them
just live       # the live page, with trunk, into web/dist
```

The Rust tests check the descriptor, that each player defines every
call its vocabulary writes, and that the vendored Three.js is whole.
The goldens: `three-list`; `three-tiny` (three calls counted, a page
of 26 files written); `three-board` (a board of fifteen calls counted and
written as a page); `three-outside` (a path outside the working
directory is refused); `three-demo-city` (the city: 84 calls). The
page's crate (`web/`) runs its program natively for two seeds and
checks the decorated source. What the player draws is checked by eye,
from headless Chrome's pictures.
