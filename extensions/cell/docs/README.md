# cell

The cell and an agent driving it over MCP: [the blog post](https://blog.softwarewrighter.com/2026/11/27/ai-tools-assembly-cell-mcp/) and [the video](https://www.youtube.com/watch?v=GStCitdYkNo).

A robot assembly bench, simulated: one arm, a turntable with a vise
and pincers, tool stations (an iron that feeds its own solder, a
welder), a tool rack, trays of parts and a microscope that build
electronic circuits in free air, in 3D, from the center outward -- the
arm brings a lead to a lead, a pincer holds it there, the turntable
presents the joint to a station, and the next part comes in. A
program or an LLM agent drives it one command at a time (the design:
docs/cell-design.md in the repository).

Status: the arms move, change tools, pick, place, align and let go of
parts, stop where they touch, and solder: heat flows in leads and
bodies, an iron heats a joint, solder fed into it melts, wets and
freezes into a joint judged good or not, and a good joint holds two
parts as one; leads spot weld; tool stations work on joints the
positioner (the stage, turning, tilting and moving) presents to them;
the cell has its 3D models, and a
program can be previewed in a browser, played with a scrubber. The
parts library, the command language (text and JSON, checked against
one table), the cell's state as JSON, a six-axis arm with the
stage and the vise, collision along every motion, and a model of
every piece (built through Blender, checked against the simulator)
are in place: `reset`, `wait s=`, `joints`, `move`, `lift`, `stage`,
`vise`, `tool`, `grip`, `pick`, `place`, `align`, `release`, `back`,
`touch`, `feed`, `clip`, `weld`, `present`, `wait until=`, `inspect`
and `rewind` run;
every other command is parsed and checked, then refused as not
simulated yet. Welding, wire, forming leads, the microscope, reading
and testing parts come next.

- Package: `extensions/cell/` (`extension.toml`; library
  `xetal_ext_cell`: `libxetal_ext_cell.dylib` on macOS, `.so` on
  Linux)
- Facade: `lib/Cell.xtl`, recommended alias `ce:`; the models:
  `lib/CellModels.xtl`, alias `cm:` (pure X_eTaL, through the blender
  extension's `Bpy.xtl`)
- Native crates: `serde`, `serde_json`, `toml`
- Builds for WebAssembly: the simulator has no threads, files or
  clocks (time is the simulation's own), so the same crate will run in
  a browser; the gate builds it for `wasm32-unknown-unknown`

## Functions

| Native name | Arity | X_eTaL type | What |
| ----------- | ----- | ----------- | ---- |
| `about` | 0 | `Unit -> Char` | the extension's name and version |
| `parts` | 0 | `Unit -> Char` | the parts library, one line a kind |
| `part` | 1 | `Char -> Char` | one part kind, its pins worked out, as JSON |
| `commands` | 0 | `Unit -> Char` | the command language, one line a command |
| `parse` | 1 | `Char -> Char` | a program checked against the command table, each command as JSON |
| `run` | 1 | `Char -> Char` | a program run on a new cell, each command's outcome as JSON |
| `state` | 1 | `Char -> Char` | a program run on a new cell, the cell's state after it as JSON |
| `rig` | 0 | `Unit -> Char` | the arm's rig as JSON |
| `scene` | 2 | `Char -> Char -> Char` | a program run on a new cell, written as a scene for the players |
| `arm_model` | 0 | `Unit -> Char` | what a model of the arm must be, as JSON: its pivots, links, check poses and rig |

## From X_eTaL

```
"ce:" u_se< "Cell"
ce:a_bout @                    # cell 0.1.0
ce:p_arts @                    # dip8 8 pins: DIP-8 (NE555 timer) ...
ce:p_art "dip8"                # its body, pins, grasp frames, heat data
ce:c_ommands @                 # lift ARM [mm=MM] -- move the tool straight up ...
ce:p_arse "place A U1 at=0,0,0 rpy=180,0,0"
ce:r_un "move A to=0,0,20 rpy=180,0,0\nlift A mm=30"
ce:s_tate "stage turn=90"          # the time, arms, tracks, stage, timeline
ce:r_ig @                          # the arm's joints, limits, home
```

`ce:p_arse` there prints
`{"op":"place","arm":"A","part":"U1","at":[0.0,0.0,0.0],"rpy":[180.0,0.0,0.0]}`,
and `ce:r_un` one outcome a command:

```
{"ok":true,"command":"move A to=0,0,20 rpy=180,0,0","t0":0.0,"t1":3.932754,"did":["line A to=0,0,20 rpy=180,0,0 in 3.933 s","joints A 0 43.296 17.674 0 29.029 -90"],"events":[],"warnings":[]}
{"ok":true,"command":"lift A mm=30","t0":3.932754,"t1":4.332754,"did":["line A to=0,0,50 rpy=180,0,0 in 0.4 s","joints A 0 39.044 17.584 0 33.372 -90"],"events":[],"warnings":[]}
```

Run with `xetal-x --ext extensions/cell run PROGRAM` (see the
repository's docs/bridge.md).

## The cell

Millimeters, degrees, seconds, grams, watts and degrees Celsius; Z up,
right handed. One arm, A, stands 450 mm from the work zone at +y and
200 mm below it, facing the center (there were four, a quarter turn
apart: the bench replaced them, decision C18). A new cell (`reset`)
has the arm home with no tool, its rack full, the rotary stage at 0, the vise open, the
time 0; `reset circuit=demo` lays four parts in the tray
(`circuits/demo.toml`: a DIP-8, a resistor, an LED, a ceramic disc).

Around the arms (`layout.rs`, every number illustrative):

- the rotary stage under the work zone, its top 60 mm below the
  origin, with the vise on it: a part whose origin is within 15 mm of
  the vise's middle when it closes (or when an arm lets go of it while
  it is closed) is held, and turns with the stage;
- the microscope on its gantry, turned 135 degrees, its lens 330 mm
  above the work zone, clear of the arm's wrist;
- a tool rack beside the arm with all seven tools;
- the parts tray at +x +y, in the arm's reach;
- the tool stations and the pincers on the turntable (below).

The state is plain data and round-trips through JSON exactly: the
time, the circuit, the arms (base, joint angles, tool, track), the
stage and its track, the vise, the parts and the timeline of every
command that ran, its start and end times. Times are kept to the
microsecond. The same program always gives the same state.

## The arms

Every arm is the same generic six-axis arm, `rigs/arm.toml`: base yaw,
shoulder, elbow, and a spherical wrist (roll, pitch, flange roll),
given as classic Denavit-Hartenberg parameters with each joint's
limits, top speed and acceleration, all illustrative. It reaches about
650 mm; at all joints 0 the upper arm stands up and the forearm points
out. Home is that with the wrist pitched 90 degrees, the flange
pointing straight down 100 mm in from the ring and 390 mm above the
work zone -- not a straight wrist, a singularity.

Arms are moved by position, as industrial arms are: kinematic, not
dynamic.

- `joints ARM J1 ... J6` goes to joint angles. Every joint follows a
  trapezoidal profile (accelerate, cruise, decelerate; a triangle
  when the move is short) scaled so that all of them arrive together
  and none passes its speed or acceleration; `speed=` is the fraction
  of each joint's top speed (0.5 if not given).
- `move ARM to=X,Y,Z [rpy=R,P,Y]` takes the flange (the tool point,
  while the arm holds no tool) along a straight line, turning evenly to
  the new orientation (kept if not given), at `speed=` mm a second (100
  if not given; accelerating at 1000). The line is sampled every 1 mm
  and 1 degree; each sample's joint angles come from the inverse
  kinematics, in closed form, the solution nearest the sample before.
  The move is slowed where a joint would pass its top speed. `lift ARM
  mm=` is a move straight up (10 mm if not given).
- Orientation is roll, pitch, yaw in degrees: Rz(yaw) Ry(pitch)
  Rx(roll); a tool's approach is its z axis, so `rpy=180,0,0` points it
  straight down.
- `stage turn=DEG` turns the rotary stage (90 degrees a second,
  accelerating at 360); `vise open|close` takes 0.5 s.

A move that cannot start is refused and changes nothing, saying why: a
joint angle beyond its limits, a point out of reach, every way to
reach it beyond a limit, or a joint that would turn suddenly on the
line (it passes near a singularity: the wrist straight, or the wrist
over the base's axis), each with how far along. Every motion is
recorded in the arm's track, rows of the time and the six angles,
every 50 ms, for a player to draw.

## The live page

Live: <https://softwarewrighter.github.io/X_eTaL-extensions/cell/live/>

![The live page running pick, recorded by headless Chrome (just record pick, just videos cell pick)](../videos/pick.webp)

The cell driven in a browser, nothing installed: the simulator runs in
the page compiled to WebAssembly (it has no threads, files or clocks,
so this is a build of the same crate, not a port), with X_eTaL beside
it, and the three extension's cell player draws the cell's timeline
(`web/`: its own workspace, built by trunk).

- The page opens with `programs/pick.cell` loaded and paused at its
  start: Next step (or the right arrow key) plays its commands one at a
  time, Previous step goes back, and clicking a step goes there.
- Every control writes a command in the command language and runs it
  as the command box does -- Take tool, Pick (a part and one of its
  grasp frames), Release, Place at x y z, move the tip by a step along
  x, y or z, Home, turn the stage, open or close the vise -- for the
  arm chosen. The box takes any program, a command a line; with dry
  run each runs on a copy.
- Each outcome is listed: ok, refused (and why; nothing changed), or
  stopped (what touched what); events and warnings. The player then
  plays what the command did; its scrubber, speed and steps list go
  anywhere in the timeline, and Rewind to here goes back to the
  scrubber's time, keeping what came after, marked rewound.
- Reset lays a tray out again (demo or empty); Run program runs one of
  `programs/` (`pick`, `arms`).
- X_eTaL in this page: a program runs with the cell extension linked
  in (`ce:`); when what it prints is a scene (`ce:s_cene`) the player
  shows it.
- `?program=NAME` runs a program first (`pick` when not given; `none`
  for the demo tray with nothing done), `?t=SECONDS` holds a moment,
  `?check` measures the drawing against the simulator (as the preview's
  check does), `?hud=0` hides the controls.

`just live-check NAME` (`scripts/cell-check.py`) has headless Chrome
run the program in the page and measure the drawing against the
simulator, then step: through the DevTools protocol, Next step from
the start must play each step in turn, the list showing it, and
Previous step come back. `just record NAME` (`scripts/cell-record.py`)
records the page from one headless Chrome that loads it once, then
seeks each moment through `window.cell` and captures it after it is
drawn; a frame as dark as the bare background fails it.

```sh
just live               # build web/dist (trunk; the models are copied in)
just live-serve         # at http://127.0.0.1:8470/ (BIND=0.0.0.0 for the network)
just live-check pick    # programs/pick.cell run in the page, checked headlessly
just publish            # copy it to pages/cell/live; commit pages/ and push
just record pick        # the page recorded running pick: work/record/pick.mp4
```

### Without a GPU

The page draws with WebGL. Where the browser has none (its GPU is not
supported, or WebGL is turned off), it falls back to three.js's SVG
renderer, which needs no GPU: everything runs -- the simulator, the
programs, the controls, the step list -- drawn more slowly and flat
shaded, without the floor's grid, the microscope's picture or reading
it. A notice at the top says so. `?software` on the page's address
uses the fallback anywhere, to see it.

## Over MCP

`xetal-cell-mcp` (`mcp/`) serves the cell over MCP (stdio), for an
agent such as Claude Code to drive it command by command. Build it and
print the configuration an MCP client takes:

```
cargo build -p xetal-cell-mcp
just ext cell mcp-config        # {"mcpServers": {"cell": {"command": ".../xetal-cell-mcp"}}}
```

For Claude Code, `claude mcp add cell -- PATH/target/debug/xetal-cell-mcp`
(PATH this repository), or the printed JSON in a project's `.mcp.json`;
other clients take the same command in their own settings. `just ext
cell mcp` builds and runs it (what a client starts).

The tools:

- `cell_do`: commands in the command language (one a line, or JSON
  lines), each outcome returned: ok, its times, the motions it was made
  of, why it was refused (nothing changed) or where it stopped (what
  touched what), events, warnings. It stops after the first not ok.
- a typed tool for each command, `cell_move`, `cell_pick`,
  `cell_align`, `cell_touch` and so on, its arguments by name, its
  schema the command table's (the same one the parser checks against).
- `cell_reset` (a circuit's tray), `cell_run` (a whole program),
  `cell_rewind`, `cell_inspect`.
- `cell_state`: the time, each arm (joints, tool, what it holds, its
  tool tip), each part (kind, pose, what carries it, its grasps), the
  stage and vise, the joints, where things are (the vise's middle, the
  stage top, the floor, the tray's pockets, every fixture) and the
  command list.
- `cell_program`: the session as a program, every command that ran
  (saved to `work/mcp/session.cell`; `XETAL_CELL_SESSION` for another
  file), which runs again to the same cell, and the effective program,
  the commands that stand.

Arguments the table refuses are a tool error naming why; a command the
cell refuses, or one that stops on a collision, is an outcome saying
so.

The cell's page is served beside it, at http://127.0.0.1:8470/?mcp
(`XETAL_CELL_PORT` another port, 0 none; `XETAL_CELL_BIND=0.0.0.0` for
the network): it shows the session as it stands and plays each command
an agent sends as it comes, and its own controls drive the same cell.
It needs the live page built (`just ext cell live`).

`just ext cell mcp-check` checks it headlessly: a scripted agent puts
the DIP in the vise, the page (headless Chrome, its own profile) must
show it; then the agent picks the resistor and aligns its lead to pin
3 while the page is open, and the page must play it.

Claude Code, given the server and only a goal (the DIP in the vise,
then a resistor lead within 0.1 mm of pin 3, still held), did it in
six turns and 20 seconds, every command accepted: its session is
`programs/claude.cell`. An earlier run, before `cell_state` said
where the vise's middle is, spent ten minutes probing for its height
and did not finish: an agent needs the cell's places, not only its
commands. That session was recorded while a carried part could pass
through the vise unchecked, and its resistor lead went through a jaw;
the checker now stops it there, and a new session will replace it.

Three tools help an agent build a circuit:

- `cell_netlist circuit=`: what the build must connect, as the planner
  reads it (circuit, core, a net a line: `net GND U1.1 C1.2 ...`).
- `cell_attempt commands=`: commands tried on a copy of the cell, kept
  only if every one is ok; otherwise the cell is as it was and the
  answer says which failed and why. An agent's try, with nothing to
  rewind.
- `cell_plan netlist=` (or `circuit=`): CellPlan.xtl's plan, the search
  for a netlist of nets: the program, not run (a circuit of nets takes
  some minutes).

`cell_state` gives each part's pins: each lead's tip, which way it
points (a chip's legs up point +z) and its last straight run (a bent
end's length).

On 2026-11-27 Claude Code, the cell's tools its only ones, was given
`mcp/goals/lap.goal`: the blinker's chip in the vise legs up, then R1's
lead 1 to pin 8 and R2's lead 2 to pin 6 with lap joints, without the
planner. In 25 turns and 254 s it made both, good, 3.7 mm laps
(`programs/claude-lap.cell`), trying with `cell_attempt` (15 tries: 3
kept, 12 refused or stopped, leaving nothing to undo); it found by
itself that a short bent end, brought in from above (`from=0,0,1`),
clears the vise. What it said got in its way, and what came of it:

- It could not see a part's pins or which way they point: `cell_state`
  now gives them (and a bent end's length, which it saw only after the
  cut).
- A collision says what touched what, not where: still so.
- "The vise holds R1" on letting a soldered resistor go was wrong: it
  now says the resistor stays, soldered to the chip the vise holds.
- `cell_check` judges the whole netlist, so a part of a build cannot
  pass it: `cell_inspect` judges each joint.

`just ext cell agent NAME` runs such a session again from
`mcp/goals/NAME.goal` (it costs a Claude Code session): the session in
`work/mcp/NAME.cell`, the transcript beside it.

![The page following an MCP session: the DIP in the vise, arm A bringing the resistor's lead to pin 3](mcp.jpg)

## Heat and solder

![The solder program, recorded from the live page (just record solder, just videos cell solder)](../videos/solder.webp)

`programs/solder.cell`, at the bench: the arm puts a DIP-8 in the
vise and brings a resistor's lead tip to pin 3's, 0.1 mm apart, square
to the pin row from outside it (touching pin 3 alone); pincer P1 grips
the lead and the arm goes; the turntable presents the joint to station
S1, whose iron (350 C) touches it for 2 s and feeds 2 mm of solder
wire into it, which melts; the iron backs away and the joint freezes,
good; P1 lets go and the resistor stays, soldered on.

```
pinch P1 on=R1.1 at=6             # the pincer holds the resistor
present U1.3+R1.1 at=S1           # the turntable brings the joint to the iron
touch S1 at=U1.3+R1.1 dwell=2     # the iron on the joint, 2 s
feed S1 mm=2 rate=1               # its own feeder: solder wire into the joint
back S1                           # the iron straight back along its line
wait until=U1.3+R1.1 below=100
inspect U1.3+R1.1                 # weak; a butt joint (a lap of 3.2 mm is sound); ...
```

That joint is weak: a lead's end against a leg holds by the solder
alone.

### Lap joints

A lead or wire joined to another lead lies alongside it: its end is
bent so at least 3.2 mm (1/8 inch) of the two run parallel and touch,
and the solder joins two parallel pieces of metal (decision C22). That
holds; a butt joint or a shorter lap is judged `weak` (it conducts,
and `check` lists it). More overlap is more metal to heat: the solder
touches every 1 mm segment of each lead along the lap, so a longer lap
draws more heat and takes longer to wet, nearer the part's limit;
`inspect` calls a lap over 6.4 mm long.

![A lap joint, the work tilted so the microscope sees it from the side](../videos/lap.webp)

`programs/lap.cell`: the chip goes in the vise legs up (dead-bug; the
`lap` circuit kits it on its back, and the tweezers take it from above
all the same). The legs up, the arm works from above: a lead's end
points down a leg toward the chip.

```
insert A on=R1.1 at=12            # the lead into the bending rig, 12 mm from the body
form angle=90                     # bent 90 degrees there
shear A on=R1.1 at=17.2           # cut: an end of about 4 mm
bring A R1.1 to=U1.3.tip along=-0.934,0.356,0 lap=3.2
                                  # the end alongside pin 3, touching it, 3.2 mm down it
...
inspect U1.3+R1.1                 # good; a 3.6 mm lap; 0.4 mm3 of solder, ...
```

- `bring ... lap=MM` lays a lead's bent end (its last straight run)
  alongside the target lead: parallel, touching, pointing back up it
  toward its body, the rest of the lead out along `along`; as long as
  asked, or as both straight runs allow (a DIP-8's leg has 4.5 mm). A
  straight lead is refused: bend its end first.
- `wire ... span=A+B lap=MM` forms a jumper's two ends the same way as
  it is fed, each turned down its pin's leg; `lay` carries it there
  and reports each lap.
- The lap measured is how far the two leads run within touching (plus
  0.15 mm the solder fills) and within 15 degrees of parallel, at the
  joint's making and again as it freezes; the start of the bend counts
  (3.2 mm laid measures 3.6).
- Every program that joins a lead to a lead makes lap joints, the chip
  legs up, except `programs/solder.cell`, kept as the butt joint that
  shows why it is weak. A lap's bent end longer than the lap (4.3 mm
  laid 3.2) puts the bend about 1 mm above the tips of the pins the
  lead passes: it clears them.

Heat is a thermal network (`heat.rs`, `thermal.rs`), built each time
time passes from the cell as it stands: a node for each part's body
and for each lead in segments of about 1 mm (conduction between them,
k A / L, the lead's metal), each joint's solder, the iron's tip held
at its set point by a heater of limited power, and a heatsink clip;
convection to the air from every node, higher for a part being
carried. It is integrated in explicit steps of 1 ms or less, small
enough to be stable; a node too small for that (a speck of solder) is
taken as in balance with its neighbors. Tests check it against the
analytic lumped RC decay, two nodes exchanging heat, and a heater's
steady state. Every number is in `materials/thermal.toml`, sourced or
marked illustrative: the metals' conductivities and heats are handbook
values, the solders' melting ranges are the alloys' (SAC305 217 to
220 C, the default; Sn63Pb37 183 C), and the rest is illustrative.

- A joint is two pins' leads within 0.5 mm of each other (`align`
  brings them there); the first `touch` on it makes it. The iron comes
  down at 45 degrees from its arm's side and stays on the joint until
  the arm moves; touching a lead dry conducts poorly, through molten
  solder far better.
- `feed ARM mm= rate=` (the solder feeder): the wire comes in from the
  arm's side to 1 mm short of the joint an iron is on; it melts only
  while the joint is above the liquidus, its latent heat taken from
  the leads; what does not melt is a warning.
- The solder is flux-cored: each bit that melts into a joint brings
  fresh flux, active for 4 s of molten time (`flux_seconds`). No
  separate fluxing is needed for clean, tinned leads. A side wets only
  while the flux is active and its lead is above the liquidus with
  molten solder on it. Molten with the flux spent, the solder oxidizes:
  held so more than 4 s (`dull_seconds`), as when the iron stays on long
  after the feed or a joint is reheated with no solder fed, it comes out
  `dull`. As the joint cools below the solidus it freezes and is judged:
  `bridged` (another lead within 0.6 mm), `cold` (a side wet under 1 s),
  `disturbed` (an arm moved one side while it was molten), `dull`,
  `starved` or
  `blob` (under 0.4 or over 3 times the 0.4 mm3 a joint wants), else
  `good`. A joint heated past the solidus again melts again.
- A good, frozen joint holds its two parts together: a subassembly,
  carried as one by whatever holds any part of it (an arm, the vise);
  let go of one part, it stays if the other is held; let go of all, it
  falls as one.
- `clip ARM on=PIN at=MM`: a heatsink clip on a lead, `at` mm from the
  body, drawing heat while the arm holds it there.
- A body above its limit (`body_limit_c`) for its time (`body_limit_s`)
  is damaged: a warning, and `inspect` says so.
- `back ARM [mm=]` moves a tool straight back along its own axis (30 mm
  if not given), leaving what it touched; `wait until=TARGET below=C`
  waits for a pin or joint to cool (two minutes at most); `inspect`
  reports a joint's state or a pin's temperature (the simulator's own
  numbers).

The player draws heat as a glow on bodies and leads (from 100 C, dull
red through orange to yellow white at the iron's temperature) and each
joint as a ball of solder that grows as it is fed, glows while molten
and takes its result's color when it freezes; Close up shows the work
zone.

## The bench

The cell is becoming a bench (docs/cell-design.md): a turntable holding
the work, one slender arm, an iron station that feeds its own solder,
and pincers on the turntable. Built so far:

- `pinch PINCER on=PIN [at=MM]`: a pincer on the turntable (P1, P2)
  grips a lead `at` mm from the body (5 if not given). Each rides a
  ring round the turntable (130 mm out) and moves on simple axes --
  round the ring, up and down, its pole turned in the level plane and
  reaching in -- choosing the clear side nearest square to the lead.
  The turntable then holds the part (an arm may let it go: "R1 stays:
  P1 grips it"), turns and rises with it, and the jaws draw heat from
  the lead as a heatsink clip does. `unpinch PINCER` lets go and draws
  back; a part nothing else holds falls.
- Station S1's iron feeds its own solder: `feed S1 mm= rate=` once its
  iron is on a joint. (The separate feeder station is gone.)
- `programs/solder-stations.cell`, soldering at the bench: the rig
  bends the resistor's lead, arm A lays its end alongside pin 3's leg
  (a lap joint), P1 grips it, A lets go and leaves, the turntable
  presents the joint to S1, which heats it and feeds solder; the joint
  freezes good; P1 lets go and the resistor stays.

The four large arms are gone. The arm that remains is slender -- about
half their thickness (its links 24 to 10 mm in radius, its joint
housings 36 to 15), the same reach -- and picks, places and brings
leads together.

The arm also turns the work: `programs/turn.cell` takes the DIP out of
the vise and puts it back on its side (`place A U1 at=0,0,-20
rpy=90,0,90`), its pins pointing across, toward where a pincer or a
station reaches them; the turntable then turns and tilts it. Upside
down is out of the arm's reach in the vise (the tweezers grip a part
from its top; a refusal says so): on its side, with the turntable's
tilt (up to 90 degrees), is how the work is turned over.

### Wire

- `wire STATION awg=N mm=MM [enamel=yes|no]`: the wire feeder station
  S5 (from -x, slightly below the work) feeds `mm` of copper wire of a
  gauge out of its nozzle toward the work -- a new part, `W1`, `W2`,
  ..., its two halves its pins `1` (the end toward the work) and `2`
  (the end at the nozzle), grasp frames `1`, `2` and `middle`. It is
  still on the spool: held still there, it may be taken by the arm
  (`pick A W1 grasp=middle`) but not carried off.
- `cut STATION`: the feeder cuts its wire at the nozzle; what holds the
  free end keeps it, else it falls.
- From then on a wire is a part like any other: its ends are brought
  to leads, pinched, soldered, bent by a pincer and trimmed.
- `materials/wire.toml`: AWG 22, 26, 30, 34, 36, 38 and 40 (diameter, ohms a
  meter, ampacity), copper's density and stiffness; other gauges from
  the AWG formula. A free end held at one end sags as a cantilever
  (w L^4 / 8 E I); past 0.1 mm a warning says how far (40 mm of AWG 34
  sags about 0.15 mm).
- Enameled (magnet) wire wets only where its enamel has burned off:
  above 330 C, which wants a hotter iron than 350 C gives a lead --
  `touch S1 at=... temp=400`. The enamel burns off only where the wire
  gets that hot, a span at a time (each thermal node's share of the
  lead), and everywhere else it insulates (decision C21): the shorts
  check sees an enameled wire as bare only on its stripped spans, so it
  may cross other leads and other enameled wires, and `inspect shorts`
  lists those crossings as insulated. It is the first insulator for
  connections; heat-shrink sleeving is for component leads.

`programs/enamel.cell`: 40 mm of AWG 30 enameled wire, its end bent
in the rig and laid alongside pin 3's leg (a lap joint), run along the
pin row over pin 4, clear of it; soldered at 400 C, stripped only at
the joint. Laid legs down, resting on pin 4's tip, the same wire's
crossing is `insulated: W1.1 crosses U1.4` and bare copper shorts
there (the tests keep that case).

`programs/wire.cell`: S5 feeds 40 mm of AWG 26; the arm takes it by
its middle and S5 cuts it; the rig bends its end, which the arm lays
alongside pin 3's leg (a lap joint), P1 grips it; the iron station
solders the joint; P2 bends the wire's other half down.

### Supports

As a 3D printer's slicer adds supports and they are cut away after
printing (decision C16): a support is a steel wire (`wire S5 awg=22
mm=30 metal=steel support=yes`), welded to the work by its ends --
tabs -- and held by a pincer, so the work can be held through it while
the turntable turns and tilts it (and the vise opens: "C1 stays: P1
grips W1, joined to it"). It is not part of the circuit:

- `trim S4 on=W1.1 at=MM` at or before a support's own joint cuts its
  tab free (for any other part such a cut is refused): the joint is
  gone, a stub stays on the lead, and once nothing holds the support
  it falls into the bin.
- `inspect supports` says which are still in the work ("supports: W1
  still in the work: cut them away", or "none left").

`programs/support.cell`: a steel support welded to a ceramic disc's
lead and held by P1; the vise opens and the turntable turns and tilts
the disc on its support alone; the vise closes, the tab is cut free,
P1 lets the support go, and none is left. A frame of several supports
built on the turntable, holding several parts at once, comes with the
planner.

### Checking the work

A circuit may carry its netlist (`[[net]]` tables in
`circuits/NAME.toml`: each net's name and the pins it joins). `check`
works out what the work connects and compares it with that:

- good joints (soldered or welded) join their two pins; a wire's two
  halves are one conductor; leads touching where they are bare (a
  short) join too;
- every net must be one connected piece, no two nets may be joined,
  every joint must be good, and no part may be damaged or lost.

`check: 4 of 4 nets made, nothing damaged: the work matches its
netlist` -- or a warning listing what is wrong (`net N7: R4.1 not joined
to U1.7`, `nets VCC and GND are joined`, `U1.2+R1.1: a cold joint`).
The planner ends every program with it. `circuits/blinker.toml` holds
the 555 blinker's parts and its seven nets.

`stage to=DEG` turns the stage to a heading (0 its rest), where
`turn=DEG` turns it by an angle: `stage to=0 tilt=0 at=0,0,0` puts the
positioner back to rest.

### Wrap joints

![Wrap joints made by the wire-wrap tool, recorded from the live page](../videos/wrap.webp)

A wire may instead be wound round a lead's end (decision C23): wound
1.5 turns or more it holds before the solder flows. The wrap tool is
arm A's, in rack slot 8: a barrel and a bit whose steel sleeve slips
over a lead's free end, winding the wire's end round it just below,
and a small blade. It works with the joint already presented at the
iron station, so it holds the wire while the iron solders.

```
wire S5 awg=30 span=U1.4.tip+U1.5.tip wrap=1.75 enamel=yes
                                  # each end fed past its leg, long enough for 1.75 turns and a tail
...                               # picked, cut, laid, pinched
tool A wrapper
present U1.4+W1.1 at=S1
wrap A on=W1.1 around=U1.4 turns=1.75
                                  # the bit over the leg's end: the wire wound round it, held
touch S1 at=U1.4+W1.1 dwell=1.5 temp=400
feed S1 mm=2 rate=1
back S1
wait until=U1.4+W1.1 below=100
snip A on=W1.1                    # the blade cuts the tail; the bit lifts off
inspect U1.4+W1.1                 # good; a wrap of 1.75 turns; ...
```

- The turns are a helix round the lead's axis, a wire's thickness down
  each turn, from where the wire passes the lead; what is left past
  them is the tail the blade cuts.
- Fewer than 1.5 turns is `weak`; the tool winds under two (two or
  more is refused). The joint records its turns; the solder touches
  every segment of the wire in the turns.
- The wire is enameled (decision C21): the iron burns the enamel off
  where it heats.
- `programs/wrap.cell` wraps both ends of a jumper; the planner learns
  to choose a wrap where a lap does not fit with the blinker's rules.

## The 555 blinker

![The 555 blinker built, recorded from the live page (just record blinker, just videos cell blinker)](../videos/blinker.webp)

`programs/blinker.cell` builds the whole circuit of `circuits/blinker.toml`
(an NE555P, three resistors, a 10 uF electrolytic, a 10 nF disc, a red
LED and a 9 V battery snap; seven nets) dead-bug, every joint a lap,
and ends with `check: 7 of 7 nets made, nothing damaged: the work
matches its netlist`. The planner writes it from `nets/blinker.net`
by search (below, "Planning by search"); `tools/blinker-trial.py` is
the hand build it learned from.

1. The chip goes in the vise legs up. Enameled jumpers go between legs
   while they are bare: pin 4 to pin 8 (VCC), then pin 2 to pin 6 (THR)
   over it, each end formed down its leg as the wire is fed.
2. A lead of each part is laid alongside its pin's leg from outside:
   the resistors' leads bent 90 degrees in the rig and sheared to 4 mm,
   the capacitors' straight leads lowered from above (a radial's body
   lies off its lead, which says which way it faces). R1, R2 and R3 are
   trimmed at the cutter once soldered; a pincer bends R3's end up, and
   the LED's anode is lapped onto it.
3. Jumpers with lapped ends make the rest: R1 and R2 to pin 7 (DIS); C2
   over the chip to pin 1 (GND), laid before C1 stands over pin 2; C1
   to pin 1 and the LED's cathode to C1, each brought in from the side
   (`lay ... from=`) and routed (`via=`) so the tweezers clear the
   leads and bodies around.
4. The battery snap, its leads kitted cut to 9 mm, is set flat on the
   turntable beside the vise, and a jumper from each lead rises past
   the jaw to pin 8 and pin 1.

What is simulated and what is illustrative:

- Simulated: every motion and its collisions (arms, tools, pincers,
  parts, leads and wires), the parts resting where they fall, lead and
  wire forming and cutting, the thermal network (each lead in 1 mm
  segments, the iron, the solder's wetting, flux and freezing), each
  joint's lap and result, the enamel burned off where the iron heats,
  shorts, and the connections against the netlist.
- Illustrative: the materials' and the machines' numbers (marked so in
  their data files), the joint rules' thresholds, a battery snap's
  leads (kitted cut short and rigid: the cell does not model a
  flexible lead), and electrical behavior (the circuit is checked for
  its connections, not run).
- Several laps on one leg, molten together, are one fillet: the fresh
  solder's flux wets all of it, so a third lap does not leave the
  first two dull.

## The two-transistor multivibrator

![The multivibrator built, recorded from the live page (just ext cell record multivibrator, just videos cell multivibrator)](../videos/multivibrator.webp)

`programs/multivibrator.cell` builds `circuits/multivibrator.toml` (two
2N3904s, four resistors, two capacitors, two LEDs and a 9 V battery
snap; eight nets) Manhattan style on a ground-plane tile, every joint a
lap, and ends with `check: 8 of 8 nets made, nothing damaged`. It is
written by `tools/multivibrator-trial.py`, a hand build as the blinker's
was; the planner's own build from `nets/multivibrator.net` is
`programs/multivibrator-planned.cell` (below, "Planning by search").

The tile (`parts/manhattan-tile.toml`, T1) is copper-clad board with ten
turret posts in two rows: T1.1 and T1.6 stand on the plane and are one
conductor (the part kind's `common` pins), the other eight stand on
pads glued to it, a net each. Each row runs ground, the LED's net, the
collector's net, the other transistor's base and VCC, so a part's two
nets are neighbors in its row.

1. The tile goes in the vise, posts up; a jumper joins the two VCC posts
   across the far end.
2. Each resistor is laid onto its post from outside its row (bent in the
   rig, sheared), its other lead trimmed and jumped to VCC.
3. Each transistor's collector is lowered alongside its post from
   outside its row; a pincer, gripping the lead between the body and the
   joint, is its heatsink clip: Q1's body warms 2.1 C for that joint
   against 47.5 C for its emitter's, which has nothing on its lead (test
   `a_pincer_on_a_to92_lead_is_its_heatsink`). The emitter and base are bent out with
   the other pincer and jumped to ground and across the rows.
4. On each side the LED's anode goes onto its post, its cathode is bent
   out from under the body (with the stage home: a pincer's `toward=`
   is the cell's direction), cut 5 mm past the bend and jumped to the
   collector's post; then the capacitor is lapped onto the base's post
   and jumped to the collector's.
5. The right side is built with the stage turned half round. The arm is
   not its own mirror image (its base is turned and the tweezers' wrist
   is on one side), so the left side's moves with x and y negated work
   there where a mirror in x does not.
6. The battery snap is set on the turntable with the tile's VCC end away
   from the arm (on the arm's side the tool meets the jaw); one jumper
   rises under the jaw's edge to VCC, the other runs over the parts the
   tile's length to ground.

Two enameled jumpers cross a lead; `inspect shorts` reports them
insulated there.

Three builds of the same netlist:

| build | nets | commands | took |
|---|---|---|---|
| by hand (`tools/multivibrator-trial.py`) | 8 of 8 | 644 | iterations of a hand script |
| the planner (`just ext cell plan multivibrator multivibrator-planned`) | 8 of 8 | 619 | about 2 minutes on ten cores |
| an agent over MCP (`just ext cell agent multivibrator`, `mcp/goals/multivibrator.goal`), first | 6 of 8 | 876 | 182 turns, 95 minutes, 14 USD |
| the same agent with `cell_attempt_first`, `cell_part`, a strict `cell_attempt`, rework and fast rewinds | 8 of 8 | 638 | 123 turns, 19 minutes, 7 USD |

The agent, with only the cell's tools and no planner, made every joint
good but left both transistors' bases unjoined: it came to their posts
last, when other parts' joints and leads hemmed them in (the hand build
and the planner lay the resistors first and place each part by its
least shared net). It asked for a per-part state (the whole state
outgrew the tool's output), a way to check a route before laying it,
waypoints for `lay`, laps along a lead, and rework.

Given those (`cell_attempt_first` tries a step's alternatives side by
side in one call; `cell_part` gives one part; an attempt refuses a joint
that is not good, solder that did not melt and a new short; `lay` takes
`mm=` and `via=`; a lap can lie at a point along a lead; `flux` and
`desolder` rework a joint; a rewind starts from a checkpoint), the same
agent made all 8 nets, 41 good laps, in a fifth of the time and half
the cost. It asked next for: a warning when a pincer draws a joint's
heat off, coordinates in the core's own frame, a choice of the side a
lap lies on, a route checked before it is laid, a parked pincer moved
aside, a refusal that suggests what would clear it, and the joints whose
flux a reheat would spend.

## The planner

The planner turns a netlist into a command program (decision C9, the
slicer). It is written in X_eTaL, `lib/CellPlan.xtl` (`cp:`), and works
the placement out as arrays.

```
# nets/plan.net
circuit plan
core U1 dip8
R1 U1 2          # R1's lead 1 to the core's pin 2
R2 U1 3
R3 U1 6
R4 U1 7
```

`just ext cell plan plan` writes `programs/plan.cell`, which the
simulator runs, the preview plays and the live page offers ("planned:
four resistors on a DIP").

- The core goes in the vise legs up (dead-bug). Its pin tips come from
  the extension (`ce:t_ips`), turned into the cell as the vise holds it.
- Each neighbor comes in level along its pin, out to the pin's side and
  fanned along the row (`cp:d_irections`), so neighbors on one side
  spread apart; where each body comes to rest gives the least
  clearance between any two (`cp:c_learance`), written at the top of
  the program.
- The joins are made one side of the core at a time, in pin order
  (`cp:o_rder`): each side's pincer works its own side, and none crosses
  the leads already standing on the other. Each joint cools below
  100 C before the next.
- Each join is a lap joint: pick; the lead bent 90 degrees in the rig
  12 mm from the body and sheared to a 4 mm end; `bring ... lap=3.2`
  (the end alongside the pin's leg, the body out along the direction);
  pinch, release, out from over the work and home through joint space;
  present, touch, feed, back, wait, inspect, unpinch, and the turntable
  back to rest; at the end `inspect shorts` and `check`.
- `wire STATION awg=N span=FRAME+FRAME enamel=yes` cuts a jumper to
  the distance between two frames, less 0.1 mm at each end, so a
  planner needs no geometry of its own for it. `park PINCER` sends a
  pincer back to its rest place on the ring, out of the arm's way.
- A jumper can be bent to go round something: `wire ... span=A+B
  via=X,Y,Z [via2=...]` feeds a wire as long as the route from A
  through the corners to B and forms it as it comes out (as a CNC wire
  bender does); `lay ARM WIRE` carries it onto the route, wherever the
  turntable has moved it since, and makes both joints.
- A jumper is enameled wire cut to the distance between two points
  (less two small gaps) and brought with `end=`: `bring A W1.1
  to=U1.4.tip end=U1.8.tip from=1,0,-0.15` lays it from one to the
  other, coming in from `from` (outside and a little below, so it does
  not slide through the pins it lands between); both its joints are
  made. Two leads soldered to one pin touch, and that is neither a
  short nor a bridge: they are one node.
- `bring ARM PIN to=FRAME along=X,Y,Z [gap=] [roll=]` is the
  simulator's side: the planner says where and from which way, the
  simulator works out the motion (up clear, a joint move, in along the
  direction, the last of the way slowly).
- The neighbors are axial parts joined by lead 1 for now. Sleeving or
  enameled wire where nets cross, supports where a part cannot be held,
  and other kinds of neighbor come with the builds that need them.

### Planning by search: a netlist of nets

`nets/blinker.net` names nets rather than neighbors (`net GND U1.1
C1.2 C2.2 D1.2 BT1.2`); `just ext cell plan blinker` plans it with
`cp:b_uild`, which writes `programs/blinker.cell` (`just ext cell plan
NAME OUT` writes `programs/OUT.cell` instead, beside a hand build). The
planner proposes and the simulator disposes: it keeps a session cell in
the extension (`ce:b_egin circuit`) and tries each step's candidates on
it, keeping the first the simulator takes and a comment for each it
refused (`# refused: no lay A W5: collision: ...`). A candidate is
taken when every command runs, every joint it makes is good and it
leaves no leads touching that were not (`no joint J: it came out dull`,
`no short: A touches B`). Its rules:

1. The core goes in the vise, legs or posts up; the core's pins that
   share a net are joined first by jumpers (a ground plane's posts are
   one conductor and need none).
2. The axial parts' laps, every one, then their other leads trimmed and
   jumped: a jumper laid early runs along the posts where a later lap
   would lie.
3. Then each other part, the farthest reaching first (one whose other
   lead's partner is across the core goes before one that would stand
   in its way; an LED before a part reaching as far), kitted parts last.
4. A part's lead is laid alongside a placed partner: its least shared
   net's pin first (a resistor onto its signal's post, jumped to the
   supply's: the supply and ground posts are crowded; of two as shared,
   the later pin, a TO-92's collector), every core pin target first,
   then a placed lead (a post); axial leads bent in the rig and fanned
   out, radial leads lowered from above; either pincer.
5. Its other leads are joined by enameled jumpers with lapped ends to
   partners already placed: straight, over the middle, routed out to
   the side and brought in from it, or crossing the core near the
   target's end, high or low. Where a jumper reaches nothing, the lead
   is bent first: an LED's toward its target and cut short past the
   bend (its end under the tall body), a TO-92's out of its row and
   toward its target's end, another's out from the middle.
6. A part or jumper the arm cannot reach is tried again with the stage
   turned half round: the arm is not its own mirror image, so it reaches
   one side of the core, turned, as it does the other. Every block
   returns the stage to where it rests, back from a station first, then
   turned.
7. A kitted part (the battery snap, its leads cut) is set on the
   turntable beside the vise, away from the arm, with the stage turned
   so the end it joins faces it, and jumped up past the jaw: low under
   the jaw's edge, or over the parts to a partner at the far end (each
   of a ground plane's posts in turn).

The planned blinker checks 7 of 7 nets and the planned multivibrator
(`programs/multivibrator-planned.cell`, beside the hand build) 8 of 8,
every joint a good lap. Each candidate is a simulation (motion,
collisions, heat), so the candidates of a step are tried side by side
on copies of the session cell (`ce:t_ryFirst`), a batch the size of the
machine's cores at a time, the first in order kept: the program is the
one trying them one by one would write. Built for release, the blinker
plans in under a minute and the multivibrator in about two on ten
cores. `ce:f_rame`, `ce:k_ind`, `ce:n_extWire`, `ce:j_oined`,
`ce:c_ommon` and `ce:s_tage` answer the planner's questions about the
session cell.

## The 2D mode: traces on a board

In the 2D mode, all of a circuit's wiring lies in one plane, like a
board's traces. The parts stand on a bare board (`plane-board`, FR-4,
60 by 40 by 1.6 mm, no pins) held in the vise. Each trace is rigid
bus wire (bare AWG 22) laid flat on the board between two legs, its
ends lapped up them and soldered. A link the plane cannot carry
becomes an enameled jumper over the board.

`circuits/blinker-2d.toml` is the 555 blinker's parts and nets with
the board. `programs/blinker-2d.cell` builds it; `just ext cell plane`
writes that program again with the plane builder (`src/plane.rs`, a
few minutes):

- Each part is formed (an axial's leads bent down in the rig) and its
  legs trimmed at the cutter to about 4 mm. A long lead is cut in
  passes, so no piece falls onto the board. Let go onto the board, a
  part drops onto its legs and rides with the board. The chip goes
  last, so nothing stands near the cutter's point while it cuts.
- The router (`src/route.rs`) routes the nets on the board's top, a
  0.025 inch grid. Each net's tree is a chain rather than a star. Each
  link turns as little as it can, never within 2 mm of its ends, and
  never passes another net's pin or trace, or under a chip.
- Each routed link is laid as a trace, 0.65 mm over the board
  (`wire S5 awg=22 span=FOOT+FOOT lap=3.2 path=X,Y,Z/...`). Its ends
  lap up the legs at that height (`FOOT` is a point along the lead,
  such as `D1.1.3.6`), not at the tips, because the tips rest on the
  board.
- A link the router cannot route, or a trace no candidate lays,
  becomes a jumper of enameled wire high over the board. The battery
  snap sits beside the vise, its leads jumped in over the board's
  edge.

Every block is tried on the simulator, and the first candidate it
takes is kept, as the planner does. `plane::faults` checks the plane:
each trace flat at its height, and no two nets' traces closer than a
wire's width.

With these parts' places, four links cross and go over as jumpers:
the program has 7 traces and 8 jumpers. The check makes 7 of 7 nets
with no shorts, and `power on` flashes the LED at 1.3 Hz. The live
page's menu has it as "555 LED blinker in 2D".

## Cameras and the stereo pair

`cameras.toml` places the cell's cameras: front and side, looking across
the work under the microscope's head, one from the top and one close on
the vise, each a pinhole (its lens, what it looks at, its field, its
picture and its sensor's noise); the microscope is a camera too, where
it points. A camera says where a point falls in its picture and what
hides it (a line of sight through the cell's solids). The stereo pair
is two lenses 40 mm apart looking the same way:

```
measure U1.3.tip U1.5.tip mode=oracle
# U1.3.tip to U1.5.tip by stereo: x 7.62 +- 0.13, y 1.33 +- 0.67, z 2.16 +- 0.42 mm
#   (true: x 7.62, y 1.27, z 2.20)   (programs/lap.cell's chip, legs up)
```

Each point is found in both pictures, its pixels rounded and a sensor's
noise added, and triangulated back into the cell; the gap is given along
x, y and z with what the geometry lets it be wrong by -- half a pixel and
two standard deviations of noise, z/f of that across and z squared over
f times the baseline in depth, so a point twice as far measures depth
four times worse and a baseline twice as long twice as well. A point out
of a lens's picture, or hidden from it, is refused, saying by what.
Over MCP, `cell_cameras` lists the cameras and `cell_look CAMERA` gives
the pins it sees, each one's pixel and what hides it. On the live page,
the menu beside the playback looks through any camera, or shows the
stereo pair's two pictures side by side (`lens=c:front` or
`lens=s:stereo` in the address).

## The bench: powering and measuring the work

The circuit as built can be powered and measured, in progress or done.
What conducts is what the cell made -- its good and weak joints, welds,
wires, a ground plane's posts and any short, as `check` judges them --
so a missed joint, a short or a part gone open behaves so; each part is
its electrical model (the component tester's: a resistor or capacitor
by its marking within its tolerance, an LED by its color, a transistor
by its type and gain; a 555 behavioral; the battery 9 V behind an ohm).

```
probe R2.1 R2.2              # an ohmmeter, unpowered: R2.1 to R2.2: 48.440k ohms (47k, 5%)
power on s=4                 # the battery connected, 4 s run
osc ch=1 at=U1.3             # a scope channel: levels, frequency, duty
volts at=U1.8 ref=U1.1 t=2   # a voltmeter, 2 s into the run
gen at=U1.2 wave=square freq=1000 amp=1 offset=4.5   # for the next run
gen off
```

`power on` says what each LED did. The blinker: `D1 flashes at 1.3 Hz,
lit 54% of the time, 11.2 mA at its brightest`, its parts' own values in
the 555's 1.44/((R1 + 2 R2) C); the multivibrator's two LEDs take turns
at 1.7 Hz -- faster than the textbook's 0.69 R C a half, which takes the
collector's swing to be the whole supply: with an LED in the collector's
path it rises only to the supply less the LED's drop, and each base is
kicked down less far (R C ln((9 - 0.65 + swing) / (9 - 0.65)) a half).
With a transistor gone open, its LED stays dark and the other's is lit
steadily.

The solver (`src/electric.rs`) is the cell's own, so it runs in the
page: modified nodal analysis, backward Euler for capacitors, damped
Newton for the diodes and transistors (Ebers-Moll, with their junction
capacitances: without them the multivibrator's regenerative loop flips
in no time and no step can follow it), a step halved down to
picoseconds at a switching edge. Over MCP each instrument is a tool
(`cell_power`, `cell_volts`, `cell_osc`, `cell_gen`, `cell_probe`).

On the live page, **Power on** runs the work as built for 4 s: the
picture plays from the power coming on, close up, each LED's body lit in
its color as bright as its current (the multivibrator's red and green
take turns), and a scope screen scrolls two channels on the circuit's
telling nodes (the blinker: the 555's output and its timing capacitor;
the multivibrator: the two collectors). `&power` in the page's address
does the same after the program it loads.

## Insulation: heat-shrink sleeving

Leads of different nets that cross in a compact build would short.
A heat-shrink sleeve insulates a span of a lead (decision C20): station
S6 (the wire feeder's nozzle, feeding tubing and blowing hot air) slides
a cut length onto the lead from its free end, then shrinks it.

```
present R1.1.tip at=S6
sleeve S6 on=R1.1 from=4 to=11 size=1.0 color=blue
present R1.1.8 at=S6
shrink S6 on=R1.1
...                # the lead bent in the rig, laid alongside pin 3's leg
inspect shorts     # shorts: none; R1.1's sleeve clears U1.1 by 0.7 mm
```

- `sleeve STATION on=PIN from= to= [size=] [color=]`: the lead's free
  end must be at the station's point (present `PIN.tip`), not yet in a
  joint, with no bend and no other sleeve between it and `from` (the
  tubing slides on from the end): sleeve before soldering and before
  bending. A piece is picked by size and color: the size is the
  tubing's inner diameter as supplied (materials/sleeve.toml: 2:1
  polyolefin, 0.6 to 2.0 mm), the color one of those stocked in every
  size -- by convention red for the supply (Vcc), black for ground, and
  blue, yellow, green, orange, violet, white, gray and brown to tell
  signals apart; clear lets the lead show (black if not given). One that does
  not pass over the lead is refused, one too big to grip it shrunk is a
  warning (it can slide); without `size` the one that fits is taken.
- `shrink STATION on=PIN [dwell=]`: hot air (200 C) on the sleeve,
  presented at the point; it shrinks from 90 C and fully at 120 C held
  2 s, else a warning (partly shrunk, or not at all). The lead under it
  warms.
- A sleeved span is insulated: the shorts check (`clashes`,
  `leads_near`) measures only bare metal. `inspect shorts` lists the
  shorts, the crossings a sleeve insulates (a sleeve resting on another
  lead) and how far each sleeve clears the nearest other lead. The sleeve is drawn as a
  tube on the lead, loose until shrunk, snug after; its wall is not yet
  a solid in the collision model.
- The `insulate` program runs the resistor's lead along the chip's pin
  row to pin 3, past pins 2 and 1. A sleeve resting on a pin is poor
  practice: soldering that pin later could melt it. The chip legs up
  and the lead's bent end longer than its lap, the sleeved length
  passes over the pins 0.7 mm clear, and the bare end lies alongside
  pin 3's leg. (Laid legs down, with neither sleeve nor bend, the lead
  rests on pins 1 and 2: two shorts; the tests keep that case.) A
  sleeve is drawn along the lead as it is at the end, so one sleeved
  and then bent is drawn bent from the start.

## The component tester

The tester measures a part before it is placed (decision C13): arm A
holds it in free air over the turntable, and the probes -- the
turntable's two pincers, touching rather than gripping -- go onto each
pair of its leads in turn. It measures both ways round, as a component
tester does, and says what the part is from the readings alone.

```
pick A R2 grasp=body
move A to=0,0,0 rpy=180,0,90     # over the turntable, in the probes' reach
test R2        # probes on R2.1 and R2.2: 2.26 kilohm both ways
verify R2      # R2: mislabeled -- 2.26 kilohm, as the netlist wants, but marked 4.7k
```

| Reads | It is |
| ----- | ----- |
| the same resistance both ways | a resistor (0.1 ohm to 50 megohm; beyond, open) |
| charging | a capacitor: its value and ESR |
| a drop one way, nothing back | a diode (its anode the + probe); over 1.5 V an LED, its color from the drop |
| two drops from one lead (three leads) | a transistor: NPN if from the base, else PNP; E B C; its hFE |
| nothing any way | open |
| a wire every way | shorted |

- Each part's electrical model comes from its kind, its true value and
  its fault. A circuit gives a part `mark` (what is printed on it),
  and may give `value` (what it truly is, when not its mark), `expect`
  (what the netlist wants there, when not its mark) and `fault`
  (`open`, `short`, or `reversed`: a diode's band printed at its anode).
  Values vary within their tolerance and readings carry the tester's
  noise, both fixed by the part's id so a run repeats.
- `verify PART` compares the last test with the netlist and the
  marking: good; wrong part (not what the netlist wants); mislabeled
  (what the netlist wants, marked otherwise); a reversed marking (the
  band at the measured anode); failed (open or shorted). All but good
  are warnings.
- The `tester` program tests a tray of parts, some faulty, and puts
  each back; `tester-b` a PNP transistor, a shorted capacitor and an
  electrolytic. The tester refuses an IC (two- and three-lead parts
  only), a part nothing holds, and one out of the probes' reach (0 to
  90 mm above the turntable). There is no inductor in the parts
  library yet, so nothing measures inductance.

## Markings and identify

Every part carries its marking (decision C12): what is banded or
printed on it, from its circuit (`mark = "4.7k"`) or its kind's
default. `marks.rs` turns a mark into what is on the body and back: the
resistor color code (4 bands, 5 for three significant digits, read from
either end) and EIA capacitor codes (`104` is 100 nF, `4R7` 4.7 pF).

| Kind | Mark | On the body |
| ---- | ---- | ----------- |
| axial resistor | `4.7k` | bands all round: yellow violet red gold |
| ceramic disc | `104` | the code on its face (+y) |
| radial electrolytic | `10uF 25V` | value and voltage all round |
| DIP IC | `NE555P` | the part number on its top, a pin-1 dot |
| TO-92 | `2N3904` | the part number on its flat face |
| axial diode | `1N4148` | the number, a band at the cathode (pin 2) |
| 5 mm LED | `red` | its body's color |

```
identify R1                  # oracle: the marking and what it means
identify C1 mode=sensed      # as the microscope's picture gives it
identify R1 mode=sensed zoom=2
```

- `identify PART [mode=oracle|sensed] [zoom=]` turns the microscope
  onto the part and zooms so its field is three times the part (or to
  `zoom`). A marked side more than 75 degrees from the scope's line of
  sight cannot be read: a warning says to turn the part (the arm, the
  vise and the positioner turn it; `identify` does not).
- oracle gives the marking and its value as the simulator knows them.
- sensed reads as the scope's picture would. In the simulator the
  picture is modeled, not rendered: the pixels its finest feature gets
  (a band's width, a character's height, over a 320-pixel picture), the
  angle it is seen at, and glare off a glossy top seen within 15
  degrees of straight on set a confidence. At 0.6 or more the reading
  is right; from 0.3 it may be wrong (one band or character taken for
  its neighbor) and is a warning naming the doubtful reading; under
  0.3 the part is unreadable. A misread or unreadable part is always a
  warning, never silently right.
- The player draws each part's marking on its model: the bands as
  rings round the body (the model's own default bands hidden), the
  printed text as a texture on the marked side in the page's own
  monospace font, the pin-1 dot, the LED's body in its color.
- The live page's "Read the scope's picture" button reads the bands
  from the microscope's picture itself: for each banded part in view
  it samples the drawn pixels (3 by 3) at the point of each band's
  surface facing the scope, and the simulator's decoder (marks.rs, in
  the page as WebAssembly) white-balances them against the body
  between the bands, takes each for its nearest band color and decodes
  them from either end, with the least of the matches as the
  confidence: "R1: yellow violet red gold = 4.7 kilohm, 5% (confidence
  0.87)". `?read` on the page's address presses the button once it has
  drawn, `&raw` shows the samples.
- Printed text is read from the same picture, with no outside OCR: the
  label's plane is sampled in its own coordinates through the scope's
  projection (the picture straightened), its pixels told ink from
  ground (the rarer of the two is ink), split into characters by
  columns of ink, and each matched against the glyphs of the page's own
  marking font, drawn and cropped the same way; the confidence comes
  from the worst character's match and its margin over the next best.
  The simulator's decoder (marks.rs, as WebAssembly) says what it
  means: C1 tilted toward the scope reads "104" = 100 nF (0.72); U1 in
  the tray "NE555P" (0.50, so doubtful at that zoom). A printed side
  facing away, off the picture or without contrast (blurred, glare) is
  unreadable, and says so. `identify`'s sensed mode, in the simulator
  itself (no picture there), still models the reading.
- The `identify` program reads the resistor and the LED in the tray,
  finds the capacitor's face sideways, puts it in the vise and tilts
  the positioner: at 30 degrees its code may be misread, at 45 it
  reads 104, 100 nF.

## The bending rig

Leads are formed in the bending rig, a fixed block beside the turntable
with pins in slots (decision C19). The arm holds the part; the rig does
the bending, in its one plane.

```
insert A on=R1.2 at=3        # the lead in, 3 mm from the body at the mandrel
form angle=90                # clamp, bend down round the mandrel, open
lift A mm=30
shear A on=R1.2 at=8         # the bent leg through the shear: 8 mm long
```

- `insert ARM on=PIN [at=MM] [roll=DEG]`: the arm carries the part up
  clear of the rig, turns it there (a joint move, so the turn does not
  pass the wrist's singularity), comes down in front of the rig and
  slides the lead in from the front: the point `at` mm from the body on
  the mandrel, the lead along the rig, its free end past the mandrel.
- `form [angle=DEG] [radius=MM]`: a clamp above the lead and an anvil
  below it close from opposite sides, on the body's side of the
  mandrel; the former swings the free end down round the mandrel (eight
  shapes over 1.2 s), returns, and the clamp and anvil open. The bend's
  inner radius is the lead's diameter, at least 1 mm, unless given. The
  rig refuses when nothing is in it, when the arm has carried the lead
  out of place since `insert`, or for a lead already in a joint.
- The rig bends only in its plane. For the other lead, insert that one:
  the part turns end for end and its bend comes out the same way as the
  first, a U. With `roll=90` the part is turned about the lead first, so
  the bend comes out square to the other.
- `shear ARM on=PIN at=MM`: the arm puts the lead straight down through
  the rig's shear with the point `at` mm along it at the blade; what is
  past the cut falls into the bin.
- The `bend-rig` program forms the resistor's lead 2 down, trims it to
  8 mm and solders the resistor to the chip by its straight lead 1; the
  live page opens it looking at the rig, the microscope aimed at the
  bend.

The rig's backplate and post are solids the arm and parts must clear;
its pins are what the lead touches and are not. A pincer bending a lead
in free air (below) stays for small corrections.

## Forming and trimming leads

- `bend PINCER on=PIN at=MM angle=DEG toward=X,Y,Z [radius=MM]`: a
  pincer grips the lead just past `at` mm from the body and swings it
  `angle` degrees round a mandrel (radius the lead's diameter if not
  given, never less), the rest of the lead turning toward a direction
  in the cell's frame. The bend is an arc; the lead keeps its length.
  The part must be held (the vise, a pincer, an arm) and the lead not
  yet joined. A lead bent three times within a millimeter: a warning
  that it may crack (work hardening).
- `trim STATION on=PIN at=MM`: the cutter station S4 cuts the lead
  `at` mm from the body; the point is presented to it first (`present
  R1.2.8 at=S4`); what is past the cut falls into the bin. A cut at or
  before a joint on the lead is refused: it would cut the joint off.
- A part's re-formed leads are its own from then on (its state; its
  kind's stay as they were): collision, heat, joints, frames like
  `R1.2.tip` and the drawing all see them. The player draws a
  re-formed lead as a tube in place of the model's.

`programs/leads.cell`: the resistor's lead bent in the rig and laid
alongside pin 3's leg, soldered at the bench (a lap joint); P2 bends
the resistor's other lead down round a mandrel 3 mm from the body, and
S4 trims it to 8 mm (20 mm falls).

## The microscope

The microscope hangs over the work zone on its gantry. Its head pans
about the vertical and tilts; its eye is 120 mm below the tilt.

```
scope aim=U1.3+R1.1 zoom=8     # turn the head onto a joint, 15 mm across
scope aim=R1.2 zoom=4          # onto a pin's frame, 30 mm across
scope pan=20 tilt=10 zoom=2    # or by hand
snap                           # record a picture: its time, what, field
```

- `aim` works out the pan and tilt that put the eye's axis through a
  joint (`A.n+B.m`) or a pin. The scope keeps its aim: when the stage
  turns or tilts to present the work to a station, the head turns back
  onto the target over the same span.
- `zoom` sets the field of view: 120 mm across at zoom 1, 15 mm at 8.
  A head turn takes its angle over 60 degrees a second; a zoom or focus
  change takes 0.5 s.
- The player draws the scope's picture in a frame of its own (bottom
  right, or beside the live page's panel), from its eye, as the scope's
  track says. It is a cutaway: anything more than 30 mm above the
  target, such as the iron's shaft or a pincer's rod right over the
  joint, is left out, so the joint is always in sight. A line of sight
  checked for what is in the way comes later.
- What is small is drawn larger than life so it reads in the cell: a
  joint's solder at least 1 mm across, a lead or wire at least 0.9 mm
  thick. A bend swings the lead through eight shapes over 1.2 s; fed
  wire grows out of the nozzle.
- The iron station's solder feeder rides on the iron: a guide on the
  iron's side ending 4 mm short of the tip, a spool behind it, a 1.5 mm
  stub of solder showing, all moving in with the iron. At `feed` the
  solder runs out of the guide into the joint beside the tip, the spool
  turns and the joint's ball grows; after the feed the solder pulls
  back to its stub before the iron goes back. The feeder is drawn but
  not yet in the collision model.
- The programs that solder, bend or trim aim the scope first, and the
  live page opens them close up.

Saving the picture as a PNG and judging a joint from the picture rather
than the simulator's numbers come with part identification.

## Tool stations and the positioner

Tools need not ride on arms. A tool station is a tool on a linear
actuator -- a telescoping pole -- fixed in the cell along a line toward
a working point (`stations.toml`): extended, its tip is at the point;
retracted, 120 mm back. The work comes to the station instead: the
stage is a positioner that turns, tilts (about x, up to 90 degrees) and
moves (60 mm in x and y, -30 to 70 mm in z), carrying the vise and what
it holds. The arms still pick, place and hold parts to each other.

| Station | Tool | Comes from |
| ------- | ---- | ---------- |
| S1 | iron (350 C) with its own solder feeder | -x -y, slightly below the work |
| S3 | welder | -x +y, below |
| S4 | flush cutter | +x -y, slightly below the work |
| S5 | wire feeder (a spool, a nozzle, a cutter) | -x, slightly below the work |

```
stage turn=30 tilt=-20 at=10,0,30   # the positioner: turn by, tilt to, move to
present U1.3.tip at=S1 and=S2        # pin 3's tip to the stations' point
touch S1 at=U1.3+R1.1 dwell=2        # the iron station extends onto the joint
feed S2 mm=2 rate=1                  # the feeder station feeds solder into it
back S1                              # the iron station retracts
weld S3 at=C1.2+C2.1 energy=8        # the welder station, from below
```

- `present TARGET at=STATION [and=STATION] [turn=] [tilt=]` moves the
  positioner so a pin's frame (`U1.3.tip`, `C1.2.6`) or a joint is at
  the station's point. Without `turn` and `tilt` it tries orientations
  nearest the stage's own first (turns of 15 degrees, tilts of 30) and
  keeps the first that is in reach, clear of the arms and fixtures, and
  whose station line -- and the `and` station's, for a second tool at
  the same joint -- is clear of the work. Only what the vise holds is
  presented.
- `touch`, `feed`, `weld` and `back` take a station where they take an
  arm; a station works only on a joint at its point ("present it there
  first"), and only with its own tool.
- A station's pole and tool are checked for collision as they move,
  and the arms, the positioner and the other stations against them; a
  tool's tapered last 8 mm is left out of its solid, so two stations'
  tools meet at one joint.

![The solder-stations program, recorded from the live page (just ext cell record solder-stations, just videos cell solder-stations)](../videos/solder-stations.webp)

`programs/solder-stations.cell` solders the resistor to the DIP at
stations: arm A picks the resistor while the positioner turns the
stage to present pin 3's tip, arm A brings the lead to it, S1's iron
and S2's feeder make a good joint. `programs/weld-stations.cell` welds
a disc's lead to another's at S3, from below (the positioner tilts the
stage 60 degrees for it).

The layout was chosen, with the four arms still in the cell and a
separate feeder station S2, by trying candidates on every program (`arms`,
`pick`, `solder`, `weld`, `claude`, `solder-stations`,
`weld-stations`), S3 from below in each (`tests/stations.rs`,
`layouts`):

| S1 and S2 come from | Programs that run | What failed |
| ------------------- | ----------------- | ----------- |
| above (30 and 20 degrees down) | 5 of 7 | arm B meets S1's housing (weld); no orientation clears the iron and feeder over the work |
| the tray's side (S2) | 2 of 7 | arm A's tweezers meet S2's housing on the way to the tray |
| level | 7 of 7 | |
| slightly below (chosen) | 7 of 7 | |
| below (45 degrees up) | 7 of 7 | |
| under the arms (from -y and +x, below) | 7 of 7 | |

Of the four that run everything, slightly below keeps the housings
under the space the arms work in while the iron and feeder come in
near level, which suits leads that point down; from further below the
stage must tilt further.

## Spot welding

`weld ARM at=LAP energy=J [risky=allow]`: the welder's electrodes on a
lap of two leads (brought within 0.5 mm, as for solder), a capacitor
discharge of `energy` J (E = C V^2 / 2; the bank is 0.1 F charged to at
most 40 V, so at most 80 J), the electrodes back. Every number is in
`materials/weld.toml`, illustrative:

| Lead metal | Window (J) | A weld in it |
| ---------- | ---------- | ------------ |
| nickel | 2 to 10 | good |
| steel | 3 to 12 | good |
| copper-clad steel | 5 to 12 | good |
| copper | 15 to 20 | weak: copper carries the heat away |

A lap of two metals welds in the overlap of their windows (copper to
steel has none, so it never welds). Below the window nothing fuses
(the lap can be welded again); above it the lap blows out and both
parts are damaged. A weld, good or weak, holds its two parts as one,
as a good solder joint does (`C2 stays: it is welded to a part the
vise holds`).

The current's path is traced: a semiconductor on the lap with no
grounding clip on its lead between its body and the lap (`clip ARM
on=D1.1 at=MM`), or one joined to both sides of the lap by other
joints (a second path from electrode to electrode), takes a transient.
The weld is refused, naming it, unless `risky=allow`; allowed, the part
is damaged. `inspect` reports a weld (`C1.2+C2.1: welded by a 8 J
discharge`). `reset circuit=weld` lays out two ceramic discs, an LED
and a resistor to try it with; `programs/weld.cell`, at the bench,
brings a second disc's lead to a disc's in the vise and the LED's to
its other lead, pincers holding each (P2 grips the LED's lead between
its body and the lap: a grounding clip), and the welder station S3,
from below, welds both laps; the three stay in the vise as one (on the
live page: `?program=weld`). A pincer, like an arm's clip, grounds a
lead it grips between a part's body and the lap.

Welding is not part of the heat network: a discharge's heat is local
and brief. The joint's nugget is drawn in its result's color.

## Grasping and collision

Every motion is checked for collision as it goes, at steps short
enough that no point of the arm moves more than 0.2 mm between two
checks. The cell is solids (`collide.rs`, tested with parry3d): an
arm's links and joint housings as capsules (the sizes CellModels.xtl
draws), its tool as two capsules, a part's body as a box or a
cylinder and each lead as a thin capsule, the fixtures as boxes and
cylinders, and the floor. A motion that meets something stops there,
as a real arm's protective stop does: the motion up to the last clear
step is kept, and the outcome says what touched what, and when --
`collision: arm A's tool with the vise's jaw at 38.141 s`. An arm does
not collide with itself (not simulated). Allowed contacts: tweezers
with a part whose grasp frame their tip is on (and the vise, if that
part is in it: picking it out), never with the part they carry; a
part being picked with what it lay on; a lead with the lead it is
aligned or joined to; another arm's tool whose tip is on a carried
part (an iron on its joint, a clip on its lead); and a tool with its
own rack. A part placed in the vise touches nothing on the way down:
parts sit in the vise high enough that their leads clear its jaws and
base (the DIP at z -24, a disc at -20, its middle at -32 within
reach).

`World::clashes` reports what overlaps what as the cell stands (each
arm and its tool, what it carries, what the vise holds against the
vise), and any two leads touching that are not a joint's -- a short.
`align` records the joint its two pins are brought together for. A
test runs it after every command of every program; none may overlap
or short. (Before 2026-11-24 a carried part was let through the
stage, vise and jaws unchecked, and the solder, weld and station
programs passed through them -- the solder program's resistor lead
across two of the DIP's pins. The programs now approach from clear
sides: the resistor's lead comes in square to the DIP's pin row and
touches pin 3 alone.)

- `tool ARM TOOL`: the arm puts back the tool it holds (above its
  slot, down, let go, up) and takes the new one the same way. A tool's
  tip is its model's `tool_tip`, its length out along the flange's z;
  `move` and `lift` move the tip.
- `pick ARM PART grasp=NAME` (tweezers): above the grasp frame, down
  along it, close, lift 30 mm. The tip goes to the frame with the
  tool's z along the frame's -z and its x (the jaws' closing) along
  the frame's x.
- `place ARM PART at= [rpy=]`: the part carried until it is there,
  coming down the last 30 mm slowly.
- `align ARM FRAME to=FRAME [gap=]`: the held part's frame (`R1.1.tip`)
  brought to another part's (`U1.3.tip`, or a point along a lead,
  `C1.2.6`) along the line between them,
  stopping `gap` mm short (0.1 if not given), the last 5 mm slowly.
- `release ARM PART` (or `grip ARM open`): the tweezers open. A part
  the vise can hold stays. One held by nothing falls straight down (no
  tumbling, its orientation kept) onto the first thing below it, the
  command lasting until it lands (the time gravity takes): onto the
  turntable (its top, the vise, a pincer, a part on it) it lies there
  and rides the turntable as it turns, tilts and rises; onto the tray,
  the bending rig or a loose part it rests there, to be picked up
  again; with nothing below, it lands on the floor and is lost. A
  warning says how far it fell and onto what. The same holds for a
  part the vise lets go when it opens, or a pincer when it unpinches.
- `grip ARM close`: the tweezers close, taking the part one of whose
  grasp frames is at their tip, if any.
- A command of several motions (`tool`, `pick`, `place`, `align`) is
  planned whole first: if one of its motions cannot be made (out of
  reach, a joint limit, a singularity) the command is refused and
  nothing changes; a collision stops it where it happens.
- `dry=1` runs a command on a copy: the outcome, nothing changed.
- `rewind t=SECONDS` puts the cell back as it was then: the commands
  since the last reset that ended by then run again (the simulation is
  deterministic), and those after stay on the timeline, marked
  `rewound`, so both branches are kept.

A part's and a tool's state is where it started, where it is, what
holds it (an arm, the vise, nothing), whether it is lost, every hold
and every fall: the scene a player draws comes from them, a hold as
`attach` (the vise's riding on the stage) and a fall's landing as
`place`.

## The preview

![The pick program at 17 s, arm A picking the DIP from the tray, drawn by headless Chrome (just preview-picture)](preview.jpg)

A program is previewed the way a slicer previews a printer's moves:
the simulator runs it whole, `ce:s_cene` writes its timeline as a
scene, and the three extension's cell player plays it in a browser.

```sh
just preview pick         # programs/pick.cell at http://127.0.0.1:8470/
just check pick           # the same, checked headlessly
```

`programs/NAME.cell` is a program in the command language: `arms`
(the arms, the stage and the vise) and `pick` (tools taken, parts
picked, put in the vise, turned, let fall); `programs/NAME.scene`, if
there is one, holds calls added to the scene for the player (ghosts,
say). The page shows the cell from a camera
you turn by dragging and bring closer with the wheel, a play button,
the time, a scrubber, a speed, the list of steps (click one to go
there) and the ghosts of where parts will end; `window.cell` plays,
seeks and reports the state for a program (three's page says how).

`just check NAME` writes the preview and has headless Chrome (no
window, a throwaway profile) draw it with `?check`: at every `expect`
line -- each arm's flange at the middle and end of steps, from the
simulator's forward kinematics -- the page poses the models and
measures where the flange is drawn. It fails beyond 0.01 mm. For
`pick`, all 72 expectations -- the arms' flanges at the middle and end
of steps, and where every part and tool ends: carried, held by the
vise as the stage turns, fallen -- are drawn where the simulator says;
turning a joint about the wrong axis puts a flange 552 mm off and
fails. It
also keeps a picture, `work/check-NAME.png`.

## Render bundles

![The finished blinker ray-traced in Cycles from its render bundle alone](blinker-cycles.jpg)

The videos are the live page's recordings (decision C11); a program can
also be written as a render bundle for a Blender render node:

```
just ext cell bundle blinker [SAMPLES]
```

writes `work/cell/bundles/blinker/` and `blinker.zip`, everything a node
needs with only Blender: `scene.py` (Cycles.xtl's player and the cell
player, `models/cell_player.py`), `calls.js` (the simulator's calls,
the same the page draws), `models/*.glb`, `render.py`, `render.sh`,
`encode.sh`, `job.toml` (the frames, fps, resolution, samples, engine,
the Blender it was made for, a sha256 a file) and `README.txt`. No
repository, Rust or X_eTaL on the node:

```
unzip blinker.zip && cd blinker
./render.sh still 1079 end.png      # one picture, near the end
./render.sh 1 33841                 # every frame (out/frames; one there is skipped)
./encode.sh                         # the frames into out/blinker.mp4
```

The cell player poses each frame as the page does: the arm's joints
from its track (each model's joint turning about its own axis), the
turntable from its own, each part where it starts, carried while held
by the arm's flange or the turntable's top, put where a fall ended; a
re-formed lead a tube from its time on; a joint's solder as it grows.
Checked against the simulator: the arm's flange and the parts within a
thousandth of a millimeter at every point the scene says where they
are. Not drawn yet: the microscope's picture, the bending rig,
sleeves, markings and heat. The farm divides a bundle's frames (a job
of kind `bundle`, docs/farm.md); the picture above took 6 s at 64
samples on one Mac.

## Models

![Every model from four sides](models.jpg)

`lib/CellModels.xtl` describes every piece of the cell and Blender
builds it (`just models`, about a minute with the stills): the arm,
seven tools (tweezers, iron, solder feeder, heatsink clip, weld
electrodes, flush cutter, wire feeder), the tool rack, a parts tray,
the rotary stage with its vise, the microscope on its gantry, and
every part kind, the resistor's bands from its value (`cm:b_ands`).
Generic shapes, imitating no product. Each is `NAME.glb` with
`NAME.rig.json` beside it, in `work/cell/models`, with four turntable
stills of each in `stills/` (`just sheet` makes the picture above).

- The arm follows the asset contract (docs/cell-design.md): a node a
  joint's pivot, `arm_base`, `arm_j1` to `arm_j6`, `arm_flange`, each
  hanging from the one before, its local z the joint's axis, so
  turning a node about its z is moving that joint. The pivots come
  from the simulator (`ce:a_rmModel`); X_eTaL gives the shapes (joint
  housings, link rods, colors).
- A tool's mount is at its origin, where it meets the flange, and its
  tip is `tool_tip`, out along z (the approach); moving parts are
  nodes (`finger_l`, `finger_r`, `jaw`, `blade_l`, `blade_r`, `spool`).
  The fixtures name their places: `slot1` to `slot7`, `pocket1` to
  `pocket8`, `stage_turn`, `vise_jaw`, `vise_center`, `scope_pan`,
  `scope_tilt`, `lens_l`, `lens_r`, `scope_eye`.
- A part's nodes are its pins, named as the pins (`1`, `2`, ...), at
  the lead's base, each lead's tip (`1.tip`), and its grasp frames
  (`grasp.ends`).

The check (`check.txt`) reads each `.glb` back into an empty scene:
every node of its rig must be where the rig says (to 0.001 mm), each
arm pivot's z its joint's axis, and the arm, posed at three sets of
joint angles, must put its flange where the simulator's forward
kinematics does (to 0.01 mm). `just rigs` then copies the rigs of the
arm, the tools and the fixtures into `rigs/`, and the simulator runs
`rigs/arm.rig.json`: the rig file Blender exported is the one the
simulator reads, and a test checks it is exactly what `rigs/arm.toml`
makes.

## Parts

`parts/*.toml`, one file a part kind, compiled into the library:

| Kind | Pins | Example | Notes |
| ---- | ---- | ------- | ----- |
| `dip8`, `dip14`, `dip16` | 8, 14, 16 | NE555, 74HC00, CD4017 | 2.54 mm pitch, rows 7.62 mm apart; pin 1 at -x on the -y row, counting counterclockwise from above |
| `to92` | 3 | 2N3904 | pins 1 2 3 are E B C, flat face toward -y; heat sensitive |
| `axial-resistor` | 2 | 10 kilohm, 1/4 W | a 6 mm body along x, 28 mm leads |
| `axial-diode` | 2 | 1N4148 | glass DO-35; pin 1 the anode, 2 the cathode |
| `radial-electrolytic` | 2 | 10 uF | pin 1 positive (the longer lead); heat sensitive |
| `ceramic-disc` | 2 | 100 nF | leads 5.08 mm apart |
| `led-5mm` | 2 | red | pin 1 the anode (the longer lead); heat sensitive |
| `battery-snap` | 2 | 9 V snap | pin 1 positive (red), 2 negative (black), 100 mm leads |

Each part's origin is its body's center, Z up with the leads down, as
it lies in a tray. A file gives:

- the body: a `box` (`size`), a `cylinder` or a `d_cylinder` (TO-92's
  flat-sided body: `diameter`, `length`, `axis`, `flat`), and its
  material;
- the pins, each a name, a lead as a polyline out from the body, its
  diameter and material (`copper`, `copper-clad-steel`, `steel`,
  `nickel`), and a role where it matters (`E`, `anode`, `+`) -- or,
  for a DIP, a `pin_pattern` the pins are worked out from. A pin is
  named `PART.PIN` (`U1.3`), its lead's free end `U1.3.tip`, a point
  MM mm along the lead from the body `U1.3.MM` (`C1.2.6`);
- whether it is a semiconductor (a diode, an LED, a transistor, a
  chip): a weld's transient through it can damage it;
- grasp frames, where tweezers may hold: the jaws' center, the frame's
  roll, pitch and yaw (the jaws close along its x and approach along
  its -z), and the width between the jaws;
- thermal data: the body's mass and heat capacity and its limit (a
  temperature for a time). Every number is listed in `sourced`, with
  the `source` it comes from, or in `illustrative`: chosen as
  plausible, not taken from a source. The body limits of 260 C for
  10 s cite IEC 60068-2-20 (resistance to soldering heat); the masses
  and heat capacities are illustrative, as are the lower limits of the
  electrolytic's sleeve, the LED and the snap.

The files are checked when read: shapes and their sizes, unique pin
and grasp names, leads of two points or more, known materials, and
every thermal number accounted for exactly once.

## Commands

One command a line as text, several on a line split by `;`, `#`
starting a comment; or one JSON object a line, positional arguments
named:

```
tool C iron temp=350
touch C at=U1.3+R1.1 dwell=1.5 ; feed D mm=1.2
{"op": "lift", "arm": "C", "mm": 5}
```

Any command takes `dry=1` (`"dry": true`): it runs on a copy and
changes nothing. A command that cannot start is refused and changes
nothing; each says what happened (`ok`, its times, its motions, why it
was refused or where it stopped, events and warnings).

The table below is made from the simulator's command table, the same
table the parser checks against and the MCP tools' schemas come from
(`just command-table` prints it; a test fails when this page differs).
Units are in the placeholders: `MM`, `DEG`, `S`, `C`, `J`;
`N` is a plain number.

| Command | Family | Does |
| ------- | ------ | ---- |
| `reset [circuit=NAME]` | cell | the cell as it starts: arms home, tools in the rack, the trays filled for a circuit |
| `tool ARM TOOL [temp=C]` | arm | change the arm's tool at the rack |
| `joints ARM J1 J2 J3 J4 J5 J6 [speed=N]` | arm | move the arm to absolute joint angles, all joints arriving together |
| `move ARM to=X,Y,Z [rpy=R,P,Y] [speed=MM/S]` | arm | move the tool to a pose, by inverse kinematics, in a straight line |
| `lift ARM [mm=MM]` | arm | move the tool straight up |
| `back ARM\|STATION [mm=MM]` | arm | move the tool straight back along its own axis, away from what it touches |
| `grip ARM open\|close [force=N]` | tweezers | open or close the tweezers |
| `pick ARM PART grasp=NAME` | tweezers | approach a part, close on a grasp frame, lift it |
| `place ARM PART at=X,Y,Z [rpy=R,P,Y]` | tweezers | carry the held part to a pose |
| `align ARM FRAME to=FRAME [gap=MM]` | tweezers | bring a frame of the held part to another frame, a gap apart |
| `release ARM PART` | tweezers | open the tweezers and let the part go |
| `clip ARM on=PIN at=MM` | clip | clip a heatsink on a lead, between the body and the joint |
| `touch ARM\|STATION at=JOINT [dwell=S] [temp=C]` | iron | put the iron's tip on a joint and hold it there |
| `flux ARM\|STATION at=JOINT` | iron | rework: the flux pen beside a station's iron dabs fresh flux on a joint presented at its point (a dull joint's oxide off; active for the next melt) |
| `desolder ARM\|STATION at=JOINT` | iron | rework: braid wicks the solder off a joint a station's iron has molten; the joint is gone, its leads free |
| `feed ARM\|STATION mm=MM [rate=MM/S]` | solder | feed solder wire into the joint the iron is on |
| `weld ARM\|STATION at=JOINT energy=J [risky=refuse\|allow]` | welder | spot weld a lap of two leads by a capacitor discharge |
| `wire STATION awg=N [mm=MM] [via=X,Y,Z] [via2=X,Y,Z] [path=X,Y,Z/X,Y,Z/...] [wrap=TURNS] [lap=MM] [span=FRAME+FRAME] [enamel=no\|yes] [metal=copper\|steel] [support=no\|yes]` | wire | the wire feeder station feeds bare or enameled wire from its spool out of its nozzle |
| `cut STATION` | wire | the wire feeder cuts its wire at the nozzle: what holds the free end keeps it |
| `stage [turn=DEG] [to=DEG] [tilt=DEG] [at=X,Y,Z]` | stage | move the positioner: turn the stage by an angle, tilt it, move it |
| `present FRAME\|JOINT at=STATION [and=STATION] [turn=DEG] [tilt=DEG]` | stage | move the positioner so a pin's frame or a joint is at a tool station's point |
| `pinch PINCER on=PIN [at=MM]` | pincer | a pincer on the turntable grips a lead from the side: it holds the part there, and sinks heat |
| `unpinch PINCER` | pincer | a pincer lets go and draws back |
| `park PINCER` | pincer | a pincer back to its rest place on the ring, its pole in, out of the arm's way |
| `bend PINCER on=PIN at=MM angle=DEG toward=X,Y,Z [radius=MM]` | pincer | a pincer bends a lead round a mandrel, the rest of it toward a direction |
| `sleeve STATION on=PIN from=MM to=MM [size=0.6\|0.8\|1.0\|1.5\|2.0] [color=black\|red\|blue\|yellow\|green\|orange\|violet\|white\|gray\|brown\|clear]` | sleeve | the sleeve station slides heat-shrink tubing onto a lead from its free end, presented at its point |
| `shrink STATION on=PIN [dwell=S]` | sleeve | the sleeve station's hot air shrinks the sleeve on a lead, presented at its point |
| `trim STATION on=PIN at=MM` | cutter | a cutter station cuts a lead, what is past the cut falling into the bin |
| `bring ARM PIN to=FRAME [along=X,Y,Z] [gap=MM] [roll=DEG] [from=X,Y,Z] [end=FRAME] [lap=MM]` | tweezers | the held part turned and carried so a lead's tip comes in toward a frame along a direction (its body out that way), stopping short: for the planner |
| `lay ARM PART [from=X,Y,Z] [mm=MM] [via=X,Y,Z]` | tweezers | a jumper formed to its route (wire span= via=) carried onto it, both its joints made |
| `wrap ARM on=PIN around=PIN turns=TURNS` | wrapper | the wrap tool's bit slips over a lead's end and winds a wire's end round it, holding it while it is soldered |
| `snip ARM on=PIN` | wrapper | the wrap tool's blade cuts the wire's tail past its turns, and the bit lifts off |
| `insert ARM on=PIN [at=MM] [roll=DEG]` | bender | the arm slides a held part's lead into the bending rig, at a distance from the body at its mandrel |
| `form [angle=DEG] [radius=MM]` | bender | the bending rig clamps the lead in it and bends it down round its mandrel, in the rig's plane |
| `shear ARM on=PIN at=MM` | bender | the arm puts a held part's lead through the rig's shear, which cuts it; what is past the cut falls into the bin |
| `vise open\|close` | stage | open or close the vise on the stage |
| `wait [s=S] [until=TARGET] [below=C]` | cell | let time pass, or wait until a pin or joint cools |
| `scope [pan=DEG] [tilt=DEG] [zoom=N] [focus=MM] [rotate=DEG] [aim=TARGET]` | scope | move the microscope: pan, tilt, zoom, focus, rotate, or aim it at a target |
| `snap [stereo=N]` | scope | take the microscope's picture |
| `inspect TARGET` | scope | report a joint's gap, fillet and result, or a pin's temperature |
| `test PART` | tester | the component tester: the probes (the turntable's pincers) on each pair of a held part's leads in turn; what it is, from the readings alone |
| `verify PART` | tester | the part's last test against what the netlist wants and what its marking says: good, wrong part, mislabeled, reversed marking or failed |
| `check` | tester | the work against its circuit's netlist: every net joined, no two nets joined, every joint good, nothing damaged |
| `identify PART [mode=oracle\|sensed] [zoom=N]` | scope | the microscope turns onto a part and reads its marking: bands, printed text, color |
| `probe PIN PIN` | bench | an ohmmeter between two pins of the unpowered work (a capacitor reads as it charges, a diode one way) |
| `measure FRAME FRAME [stereo=NAME] [mode=sensed\|oracle]` | bench | two points through a stereo camera pair: each found in both lenses, triangulated, the gap between them along x, y and z with its error bound |
| `power on [s=S]` | bench | the battery connected and the circuit as built run for a time (the signal generators on): what each LED does |
| `volts at=PIN [ref=PIN] [t=S]` | bench | a voltmeter's reading off the last run, at a pin |
| `osc ch=N at=PIN` | bench | a scope's channel on a pin over the last run: its trace drawn, its levels, frequency and duty said |
| `gen [off] [at=PIN] [wave=square\|sine] [freq=HZ] [amp=V] [offset=V]` | bench | a signal generator on a pin for the next run (50 ohms out, its common on the battery's -), or off |
| `rewind t=S` | cell | put the cell back as it was at a time (the timeline keeps both branches) |

Arguments: `ARM` is A; `STATION` S1 or S3; `PINCER` P1 or P2; `TOOL` one of tweezers, iron, solder,
clip, welder, cutter, wire; `PART` an id (`U1`); `PIN` `U1.3`;
`FRAME` a part, a pin or a pin's tip; `JOINT` two pins, `U1.3+R1.1`;
`TARGET` a pin or a joint. Every number has limits (an iron from 150
to 450 C, a move up to 500 mm/s, wire from 22 to 34 AWG), and a value
outside them is refused with the limits named.

## Build and test

```sh
just build          # the native library and xetal-x
just test           # Rust tests (rust/tests) and reg-rs tests (tests/)
just wasm           # build the crate for the browser (wasm32)
just list           # the functions as xetal-x sees them
just command-table  # the command table as markdown, for this page
just models         # every model through Blender, checked, with stills
just rigs           # copy the models' rigs the simulator reads into rigs/
just sheet          # the stills as one picture, docs/models.jpg
just preview NAME   # programs/NAME.cell previewed at http://127.0.0.1:8470/
just check NAME     # the preview checked by headless Chrome
```

## Demos

None yet: `demos/NAME.xtl`, run with `just demo NAME`.
