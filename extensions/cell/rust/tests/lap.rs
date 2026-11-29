//! Lap joints (decision C22): a lead joined to another lead lies
//! alongside it, 3.2 mm (1/8 inch) or more, touching; a butt joint or a
//! shorter lap holds by the solder alone and is weak; a longer lap is
//! more metal to heat.

use xetal_ext_cell::command::parse_program;
use xetal_ext_cell::world::{Outcome, World};

const LAP: &str = include_str!("../../programs/lap.cell");
const SOLDER: &str = include_str!("../../programs/solder.cell");

fn run(w: &mut World, program: &str) -> Vec<Outcome> {
    w.apply_all(&parse_program(program).unwrap())
}

fn all_ok(out: &[Outcome]) {
    assert!(out.iter().all(|o| o.ok), "{:?}", out.iter().find(|o| !o.ok));
}

fn joint<'a>(w: &'a World, name: &str) -> &'a xetal_ext_cell::solder::Joint {
    w.joints.iter().find(|j| j.name == name).unwrap()
}

#[test]
fn a_lap_joint_is_good() {
    let mut w = World::default();
    let out = run(&mut w, LAP);
    all_ok(&out);
    let j = joint(&w, "U1.3+R1.1");
    assert_eq!(j.result.as_deref(), Some("good"), "{j:?}");
    assert!(j.lap >= 3.2 && j.lap < 4.5, "{}", j.lap);
    // along the lap: more than one node of each lead
    assert!(j.nodes_a.len() >= 3 && j.nodes_b.len() >= 3, "{j:?}");
    let o = out
        .iter()
        .find(|o| o.command.starts_with("inspect"))
        .unwrap();
    assert!(
        o.events[0].contains("good; a 3.") && o.events[0].contains(" mm lap;"),
        "{o:?}"
    );
    let o = out.iter().find(|o| o.command.starts_with("bring")).unwrap();
    assert_eq!(o.events, ["R1.1's end alongside U1.3: a 3.2 mm lap"]);
}

#[test]
fn a_butt_joint_is_weak() {
    let mut w = World::default();
    let out = run(&mut w, SOLDER);
    all_ok(&out);
    let j = joint(&w, "U1.3+R1.1");
    assert_eq!(j.result.as_deref(), Some("weak"), "{j:?}");
    assert!(j.lap < 0.05 && j.holds(), "{j:?}");
    let o = run(&mut w, "inspect U1.3+R1.1");
    assert!(
        o[0].events[0].contains("weak; a butt joint (a lap of 3.2 mm is sound)"),
        "{o:?}"
    );
}

#[test]
fn a_short_lap_is_weak() {
    let mut w = World::default();
    all_ok(&run(&mut w, &LAP.replace("lap=3.2", "lap=1.5")));
    let j = joint(&w, "U1.3+R1.1");
    assert_eq!(j.result.as_deref(), Some("weak"), "{j:?}");
    assert!(j.lap > 1.0 && j.lap < 3.2, "{}", j.lap);
}

#[test]
fn a_straight_lead_is_not_laid_alongside() {
    let mut w = World::default();
    let program = LAP.split("insert A").next().unwrap().to_string()
        + "bring A R1.1 to=U1.3.tip along=-0.934,0.356,0 lap=3.2";
    let out = run(&mut w, &program);
    let o = out.iter().find(|o| o.command.starts_with("bring")).unwrap();
    assert!(
        o.refused
            .as_deref()
            .unwrap_or("")
            .contains("R1.1's lead is straight: bend its end first"),
        "{o:?}"
    );
}

#[test]
fn a_longer_lap_takes_more_heat() {
    // a short heat: the longer lap's solder touches more of each lead
    let wet = |lap: &str| {
        let mut w = World::default();
        let program = LAP
            .replace("lap=3.2", &format!("lap={lap}"))
            .replace("dwell=3 temp=400", "dwell=0.3 temp=330")
            .replace("feed S1 mm=2 rate=1", "feed S1 mm=2 rate=4");
        all_ok(&run(&mut w, &program));
        joint(&w, "U1.3+R1.1").wet_a
    };
    let (short, long) = (wet("1.5"), wet("3.2"));
    assert!(
        long < short,
        "wet {long} s with the longer lap, {short} s with the shorter"
    );
}

#[test]
fn a_jumper_is_formed_with_lap_ends() {
    // pin 4 across the chip's end to pin 5, each end down its leg
    let mut w = World::default();
    let prefix = LAP.split("pick A R1").next().unwrap();
    let out = run(
        &mut w,
        &(prefix.to_string()
            + "lift A mm=60
wire S5 awg=30 span=U1.4.tip+U1.5.tip lap=3.2 enamel=yes
pick A W1 grasp=middle
cut S5
lift A mm=60
lay A W1
pinch P1 on=W1.1 at=1.5
release A W1
lift A mm=60
present U1.4+W1.1 at=S1
touch S1 at=U1.4+W1.1 dwell=3 temp=400
feed S1 mm=2 rate=1
back S1
wait until=U1.4+W1.1 below=100
present U1.5+W1.2 at=S1
touch S1 at=U1.5+W1.2 dwell=3 temp=400
feed S1 mm=2 rate=1
back S1
wait until=U1.5+W1.2 below=100
unpinch P1
inspect shorts"),
    );
    all_ok(&out);
    let o = out.iter().find(|o| o.command.starts_with("lay")).unwrap();
    assert_eq!(
        o.events,
        [
            "W1.1 alongside U1.4: a 3.2 mm lap",
            "W1.2 alongside U1.5: a 3.2 mm lap"
        ]
    );
    for name in ["U1.4+W1.1", "U1.5+W1.2"] {
        let j = joint(&w, name);
        assert_eq!(j.result.as_deref(), Some("good"), "{j:?}");
        assert!(j.lap >= 3.2, "{j:?}");
    }
    assert_eq!(out.last().unwrap().events, ["shorts: none"]);
}

#[test]
fn inspect_says_a_lap_is_long() {
    // more overlap than a joint needs is more metal to heat (a DIP's leg
    // is too short for one: the lap is set to show what inspect says)
    let mut w = World::default();
    all_ok(&run(&mut w, LAP));
    let k = w.joints.iter().position(|j| j.name == "U1.3+R1.1").unwrap();
    w.joints[k].lap = 7.0;
    let o = run(&mut w, "inspect U1.3+R1.1");
    assert!(
        o[0].events[0].contains("a 7 mm lap, long: more metal to heat than it needs (over 6.4)"),
        "{o:?}"
    );
}

#[test]
fn the_blinker_matches_its_netlist() {
    // the whole 555 blinker, every joint a lap
    let mut w = World::default();
    let out = run(&mut w, include_str!("../../programs/blinker.cell"));
    all_ok(&out);
    let r = w.check_work();
    assert!(r.ok && r.made == (7, 7), "{r:?}");
    assert!(
        w.joints
            .iter()
            .all(|j| j.result.as_deref() == Some("good") && j.lap >= 3.2),
        "{:?}",
        w.joints
            .iter()
            .filter(|j| j.result.as_deref() != Some("good") || j.lap < 3.2)
            .collect::<Vec<_>>()
    );
    // a radial's straight lead laid alongside a leg, no bend: C1 on pin 2
    let o = out
        .iter()
        .find(|o| o.command.starts_with("bring A C1.1"))
        .unwrap();
    assert_eq!(o.events, ["C1.1's end alongside U1.2: a 3.2 mm lap"]);
    // a leg carrying three laps, heated for the third: one fillet, the
    // fresh solder's flux over all of it, none of them dull
    let on8 = w
        .joints
        .iter()
        .filter(|j| j.a == "U1.8" || j.b == "U1.8")
        .count();
    assert_eq!(on8, 3);
}

#[test]
fn the_multivibrator_matches_its_netlist() {
    // the two-transistor multivibrator on the ground-plane tile (C24),
    // every joint a lap; its two ground posts one conductor
    let mut w = World::default();
    let out = run(&mut w, include_str!("../../programs/multivibrator.cell"));
    all_ok(&out);
    let r = w.check_work();
    assert!(r.ok && r.made == (8, 8), "{r:?}");
    assert!(
        w.joints
            .iter()
            .all(|j| j.result.as_deref() == Some("good") && j.lap >= 3.2),
        "{:?}",
        w.joints
            .iter()
            .filter(|j| j.result.as_deref() != Some("good") || j.lap < 3.2)
            .collect::<Vec<_>>()
    );
    // the enameled jumpers that cross a lead are insulated there
    let shorts = out.iter().find(|o| o.command == "inspect shorts").unwrap();
    assert!(
        shorts.events[0].starts_with("shorts: none; insulated:"),
        "{:?}",
        shorts.events
    );
    // the right side built with the stage turned half round, then home
    assert!(out.iter().any(|o| o.command == "stage to=180"));
    assert_eq!(out.last().unwrap().command, "check");
}

#[test]
fn a_pincer_on_a_to92_lead_is_its_heatsink() {
    // in the multivibrator, Q1's collector is soldered with a pincer
    // gripping its lead between the body and the joint (a heatsink clip),
    // its emitter with nothing on that lead: the body warms less for the
    // clipped joint
    let mut w = World::default();
    let out = run(&mut w, include_str!("../../programs/multivibrator.cell"));
    all_ok(&out);
    let span = |touch: &str, wait: &str| {
        let t0 = out
            .iter()
            .find(|o| o.command.starts_with(touch))
            .unwrap()
            .t0;
        let t1 = out.iter().find(|o| o.command.starts_with(wait)).unwrap().t1;
        (t0, t1)
    };
    let rows = &w.heat.iter().find(|h| h.id == "Q1").unwrap().rows;
    // the body's rise over a joint: its hottest less its first
    let rise = |(t0, t1): (f64, f64)| {
        let body: Vec<f64> = rows
            .iter()
            .filter(|r| r[0] >= t0 && r[0] <= t1)
            .map(|r| r[1])
            .collect();
        body.iter().copied().fold(f64::NEG_INFINITY, f64::max) - body[0]
    };
    let clipped = rise(span("touch S1 at=T1.3+Q1.3", "wait until=T1.3+Q1.3"));
    let bare = rise(span("touch S1 at=Q1.1+W6.1", "wait until=Q1.1+W6.1"));
    println!("Q1's body rose {clipped:.1} C clipped, {bare:.1} C bare");
    // (2.1 C against 47.5 C when written)
    assert!(clipped * 4.0 < bare, "clipped {clipped}, bare {bare}");
    // and stays far under its rating (260 C for 10 s) either way
    assert!(!w.part("Q1").unwrap().damaged);
}

#[test]
fn the_planned_multivibrator_matches_its_netlist() {
    // the planner's own build of the multivibrator (CellPlan.xtl from
    // nets/multivibrator.net), beside the hand build: every net, every
    // joint a good lap, no short
    let mut w = World::default();
    let out = run(
        &mut w,
        include_str!("../../programs/multivibrator-planned.cell"),
    );
    all_ok(&out);
    let r = w.check_work();
    assert!(r.ok && r.made == (8, 8), "{r:?}");
    assert!(
        w.joints
            .iter()
            .all(|j| j.result.as_deref() == Some("good") && j.lap >= 3.2),
        "{:?}",
        w.joints
            .iter()
            .filter(|j| j.result.as_deref() != Some("good") || j.lap < 3.2)
            .collect::<Vec<_>>()
    );
}

#[test]
fn a_lap_at_a_point_along_a_lead() {
    // the multivibrator's R1 lapped onto its post, its other lead bent up
    // 10 mm from the body; a jumper lapped 3 mm along that lead, before the
    // bend: laid along the straight run the point is on, toward the bend
    // (3 mm is too little room toward the body) -- once laid along the run
    // past the bend, so it met the lead end-on: a butt joint
    let hand = include_str!("../../programs/multivibrator.cell");
    let head: Vec<&str> = hand
        .lines()
        .take_while(|l| *l != "present R1.1.10 at=S4")
        .collect();
    let program = head.join("\n")
        + "
bend P1 on=R1.1 at=10 angle=90 toward=0,0,1
unpinch P2
park P2
park P1
stage tilt=0 at=0,0,0
stage to=0
wire S5 awg=30 span=R1.1.3+T1.5.tip lap=3.2 via=-24,4,-12 enamel=yes
pick A W2 grasp=middle
cut S5
lift A mm=60
lay A W2
pinch P2 on=W2.1 at=1.5
release A W2
lift A mm=60
move A to=0,60,60
joints A 0 0 0 0 90 0
present R1.1+W2.1 at=S1
touch S1 at=R1.1+W2.1 dwell=1.5 temp=400
feed S1 mm=2 rate=1
back S1
wait until=R1.1+W2.1 below=100
inspect R1.1+W2.1";
    let mut w = World::default();
    let out = run(&mut w, &program);
    all_ok(&out);
    let j = joint(&w, "R1.1+W2.1");
    assert!(
        j.result.as_deref() == Some("good") && j.lap >= 3.2,
        "{:?} {:?}",
        j.result,
        j.lap
    );
}

/// The multivibrator's R1 on its post, its free lead bent up 8 mm out, a
/// jumper soldered 4 mm along it: near R1's body it stays molten longer
/// than its flux lasts, a dull joint (C22's rework tests start from it).
fn dull_jumper() -> (World, Vec<Outcome>) {
    let hand = include_str!("../../programs/multivibrator.cell");
    let head: Vec<&str> = hand
        .lines()
        .take_while(|l| *l != "present R1.1.10 at=S4")
        .collect();
    let program = head.join("\n")
        + "
bend P1 on=R1.1 at=8 angle=90 toward=0,0,1
unpinch P2
park P2
park P1
stage tilt=0 at=0,0,0
stage to=0
wire S5 awg=30 span=R1.1.4+T1.5.tip lap=3.2 via=-24,4,-12 enamel=yes
pick A W2 grasp=middle
cut S5
lift A mm=60
lay A W2
pinch P2 on=W2.1 at=1.5
release A W2
lift A mm=60
move A to=0,60,60
joints A 0 0 0 0 90 0
present R1.1+W2.1 at=S1
touch S1 at=R1.1+W2.1 dwell=1.5 temp=400
feed S1 mm=2 rate=1
back S1
wait until=R1.1+W2.1 below=100";
    let mut w = World::default();
    let out = run(&mut w, &program);
    all_ok(&out);
    assert_eq!(joint(&w, "R1.1+W2.1").result.as_deref(), Some("dull"));
    (w, out)
}

#[test]
fn a_dull_joint_reworked_with_fresh_flux() {
    // fresh flux takes the oxide off; reflowed briefly, no more solder,
    // it wets and freezes good
    let (mut w, _) = dull_jumper();
    let out = run(
        &mut w,
        "flux S1 at=R1.1+W2.1\ntouch S1 at=R1.1+W2.1 dwell=0.5\nback S1\nwait until=R1.1+W2.1 below=100\ninspect R1.1+W2.1",
    );
    all_ok(&out);
    assert!(out[0].events[0].contains("fresh flux"), "{:?}", out[0]);
    let j = joint(&w, "R1.1+W2.1");
    assert_eq!(j.result.as_deref(), Some("good"), "{:?}", out.last());
    // the same reflow without fresh flux: still dull (the oxide stays)
    let (mut w, _) = dull_jumper();
    all_ok(&run(
        &mut w,
        "touch S1 at=R1.1+W2.1 dwell=0.5\nback S1\nwait until=R1.1+W2.1 below=100",
    ));
    assert_eq!(joint(&w, "R1.1+W2.1").result.as_deref(), Some("dull"));
}

#[test]
fn a_joint_desoldered_frees_its_leads() {
    let (mut w, _) = dull_jumper();
    // not molten: refused
    let o = w.apply(&xetal_ext_cell::command::parse_line("desolder S1 at=R1.1+W2.1").unwrap());
    assert!(
        !o.ok && o.refused.as_deref().unwrap_or("").contains("not on"),
        "{o:?}"
    );
    // the iron on it, its solder molten: the braid takes it, the joint gone
    let out = run(
        &mut w,
        "touch S1 at=R1.1+W2.1 dwell=1.5\ndesolder S1 at=R1.1+W2.1\nback S1",
    );
    all_ok(&out);
    assert!(
        out[1].events[0].contains("its leads are free"),
        "{:?}",
        out[1]
    );
    assert!(w.joints.iter().all(|j| j.name != "R1.1+W2.1"));
    // an arm cannot: a station's iron does it
    let o = w.apply(&xetal_ext_cell::command::parse_line("flux A at=T1.2+R1.2").unwrap());
    assert!(
        !o.ok
            && o.refused
                .as_deref()
                .unwrap_or("")
                .contains("a station's iron"),
        "{o:?}"
    );
}
