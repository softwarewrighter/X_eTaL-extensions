//! Wire (decision C15, step 18): gauges from data and the AWG formula; a
//! feeder station feeds a length out of its nozzle, still on the spool
//! until it cuts; an arm takes the free end; the wire is a part whose
//! halves are its pins, bent and soldered like any lead; enamel burns
//! off at the iron; a free end sags as a cantilever.

use xetal_ext_cell::command::{parse_line, parse_program};
use xetal_ext_cell::wire;
use xetal_ext_cell::world::{Outcome, World};

fn run(w: &mut World, program: &str) -> Vec<Outcome> {
    let out = w.apply_all(&parse_program(program).unwrap());
    for o in &out {
        assert!(o.ok, "{o:?}");
    }
    out
}

#[test]
fn gauges_from_the_table_and_the_formula() {
    let d = wire::data().unwrap();
    let g26 = d.gauge(26);
    assert!((g26.diameter - 0.405).abs() < 1e-9 && (g26.amps - 2.2).abs() < 1e-9);
    // worked out: AWG 28 between 26 and 30, its resistance from copper's
    let g28 = d.gauge(28);
    assert!((g28.diameter - 0.321).abs() < 0.001, "{}", g28.diameter);
    assert!((g28.ohm_per_m - 0.2128).abs() < 0.002, "{}", g28.ohm_per_m);
    assert!(g28.amps < g26.amps && g28.amps > d.gauge(30).amps);
    // the formula agrees with the table where both speak
    let f = |n: f64| 0.127 * 92f64.powf((36.0 - n) / 39.0);
    assert!((f(22.0) - 0.644).abs() < 0.001);
}

#[test]
fn a_thin_long_free_end_sags() {
    let d = wire::data().unwrap();
    // AWG 34, 40 mm held at one end: about 0.15 mm; AWG 22: far less
    let thin = d.sag(0.160, 40.0);
    assert!(thin > 0.1 && thin < 0.25, "{thin}");
    assert!(d.sag(0.644, 40.0) < thin / 10.0);
    // the fourth power of the length
    assert!((d.sag(0.4, 20.0) * 16.0 - d.sag(0.4, 40.0)).abs() < 1e-9);
}

/// The DIP in the vise, the arm clear, 40 mm of wire fed.
const FED: &str = "reset circuit=demo
tool A tweezers
pick A U1 grasp=ends
place A U1 at=0,0,-24 rpy=0,0,90
vise close
release A U1
lift A mm=60
wire S5 awg=26 mm=40";

#[test]
fn the_feeder_feeds_and_cuts() {
    let mut w = World::default();
    let out = run(&mut w, FED);
    assert!(
        out.last().unwrap().events[0].starts_with("S5 feeds W1: 40 mm of AWG 26"),
        "{:?}",
        out.last()
    );
    let w1 = w.part("W1").unwrap();
    assert_eq!(w1.holder.as_deref(), Some("S5"), "on the spool");
    assert!(w.clashes().is_empty(), "{:?}", w.clashes());
    // a second feed before the cut: refused
    let o = w.apply(&parse_line("wire S5 awg=26 mm=10").unwrap());
    assert!(
        o.refused
            .as_deref()
            .unwrap()
            .contains("W1 is still on S5's spool"),
        "{o:?}"
    );
    // the arm takes it, but cannot carry it off before the cut
    let o = run(&mut w, "pick A W1 grasp=middle");
    assert!(
        o[0].events
            .iter()
            .any(|e| e.contains("still on S5's spool")),
        "{o:?}"
    );
    let o = w.apply(&parse_line("lift A mm=20").unwrap());
    assert!(
        o.refused.as_deref().unwrap().contains("cut S5 first"),
        "{o:?}"
    );
    // cut: the arm has it, and carries it away
    run(&mut w, "cut S5\nlift A mm=60");
    assert_eq!(w.part("W1").unwrap().holder.as_deref(), Some("A"));
    // nothing more to cut
    let o = w.apply(&parse_line("cut S5").unwrap());
    assert!(
        o.refused.as_deref().unwrap().contains("no wire out"),
        "{o:?}"
    );
}

#[test]
fn a_wire_cut_with_nothing_holding_it_falls() {
    let mut w = World::default();
    run(&mut w, &format!("{FED}\ncut S5"));
    assert!(w.part("W1").unwrap().lost);
}

#[test]
fn the_wire_program_solders_and_bends_a_wire() {
    let mut w = World::default();
    let out = run(&mut w, include_str!("../../programs/wire.cell"));
    let j = w.joints.iter().find(|j| j.name == "U1.3+W1.1").unwrap();
    assert_eq!(j.result.as_deref(), Some("good"));
    assert!(out.iter().any(|o| {
        o.events
            .iter()
            .any(|e| e.starts_with("P2 bends W1.2 90 degrees"))
    }));
    assert_eq!(w.part("W1").unwrap().holder.as_deref(), Some("vise"));
    assert!(w.clashes().is_empty(), "{:?}", w.clashes());
    assert_eq!(World::from_json(&w.to_json()).unwrap(), w);
}

#[test]
fn enamel_burns_off_at_the_iron_before_the_wire_wets() {
    let mut w = World::default();
    let prog = include_str!("../../programs/wire.cell")
        .replace("wire S5 awg=26 mm=40", "wire S5 awg=26 mm=40 enamel=yes")
        // magnet wire wants a hotter iron: its enamel burns off at 330 C
        .replace(
            "touch S1 at=U1.3+W1.1 dwell=2",
            "touch S1 at=U1.3+W1.1 dwell=3 temp=400",
        );
    let out = run(&mut w, &prog);
    assert!(
        out.iter().any(|o| o
            .events
            .iter()
            .chain(&o.warnings)
            .any(|e| e.contains("W1.1's enamel burned off"))),
        "no stripping"
    );
    let j = w.joints.iter().find(|j| j.name == "U1.3+W1.1").unwrap();
    assert_eq!(j.result.as_deref(), Some("good"), "{j:?}");
    assert!(w.part("W1").unwrap().wire.as_ref().unwrap().stripped[0]);
}

/// Enameled wire (decision C21, step 25): run along the chip's pin row
/// to pin 3, resting on pin 4's tip; stripped only where the iron heated
/// it (a fixture: the demo's lap joint keeps the wire off pin 4).
const ENAMEL: &str = include_str!("fixtures/enamel-crossing.cell");

fn said(o: &Outcome) -> String {
    o.events
        .iter()
        .chain(&o.warnings)
        .cloned()
        .collect::<Vec<_>>()
        .join(" | ")
}

#[test]
fn enamel_insulates_but_where_the_iron_burned_it_off() {
    let mut w = World::default();
    let out = run(&mut w, ENAMEL);
    assert_eq!(
        said(out.last().unwrap()),
        "shorts: none; insulated: W1.1 crosses U1.4"
    );
    // a butt joint (the fixture's): it holds, weak
    let j = w.joints.iter().find(|j| j.name == "U1.3+W1.1").unwrap();
    assert_eq!(j.result.as_deref(), Some("weak"), "{j:?}");
    assert!(w.clashes().is_empty(), "{:?}", w.clashes());
    // stripped at the joint only: a few millimeters at the tip of end 1
    let wi = w.part("W1").unwrap().wire.clone().unwrap();
    assert!(
        !wi.bare.is_empty() && wi.bare.iter().all(|b| b.0 == "1"),
        "{:?}",
        wi.bare
    );
    let len = 20.0;
    for (_, a, b) in &wi.bare {
        assert!(*b > len - 3.0 && b - a < 8.0, "{:?}", wi.bare);
    }
    assert_eq!(World::from_json(&w.to_json()).unwrap(), w);
    // bare copper the same way: a short on pin 4
    let mut w = World::default();
    let out = run(&mut w, &ENAMEL.replace(" enamel=yes", ""));
    assert!(
        said(out.last().unwrap()).contains("U1.4 touches W1.1"),
        "{}",
        said(out.last().unwrap())
    );
}

#[test]
fn an_iron_too_cool_leaves_the_enamel_on() {
    let mut w = World::default();
    let out = run(
        &mut w,
        &ENAMEL.replace(
            "touch S1 at=U1.3+W1.1 dwell=3 temp=400",
            "touch S1 at=U1.3+W1.1 dwell=3 temp=330",
        ),
    );
    // the leads stay under 330 C: no enamel burned off, no wetting of the wire
    assert!(out.iter().all(|o| !said(o).contains("enamel burned off")));
    let j = w.joints.iter().find(|j| j.name == "U1.3+W1.1").unwrap();
    assert_ne!(j.result.as_deref(), Some("good"), "{j:?}");
    assert!(w.part("W1").unwrap().wire.as_ref().unwrap().bare.is_empty());
}

#[test]
fn an_enameled_wire_is_insulated_but_where_it_is_bare() {
    let mut w = World::default();
    run(
        &mut w,
        "reset circuit=demo\nwire S5 awg=36 mm=30 enamel=yes",
    );
    let p = w.part("W1").unwrap().clone();
    // all of each half while nothing is stripped
    assert_eq!(p.insulated("1", 15.0), [(0.0, 15.0)]);
    let mut q = p.clone();
    q.wire.as_mut().unwrap().bare = vec![("1".into(), 12.0, 15.0), ("2".into(), 0.0, 2.0)];
    assert_eq!(q.insulated("1", 15.0), [(0.0, 12.0)]);
    assert_eq!(q.insulated("2", 15.0), [(2.0, 15.0)]);
    // AWG 36 to 40 are in the table now
    let d = wire::data().unwrap();
    assert!((d.gauge(40).diameter - 0.0799).abs() < 1e-9);
}

#[test]
fn the_enamel_program_laps_its_wire_onto_pin_3() {
    // the demo: the wire's end alongside pin 3, the wire over pin 4
    let mut w = World::default();
    let out = run(&mut w, include_str!("../../programs/enamel.cell"));
    assert!(out.iter().all(|o| o.ok), "{:?}", out.iter().find(|o| !o.ok));
    let j = w.joints.iter().find(|j| j.name == "U1.3+W1.1").unwrap();
    assert_eq!(j.result.as_deref(), Some("good"), "{j:?}");
    assert!(j.lap >= 3.2, "{j:?}");
    assert_eq!(said(out.last().unwrap()), "shorts: none");
}

#[test]
fn a_jumper_is_laid_from_farther_out_and_through_a_waypoint() {
    // the blinker's first jumper (pins 4 to 8), laid as the planner lays
    // it, then from 40 mm out through a waypoint (where the tool's tip is
    // before it is laid), then through one it cannot reach
    let head = "reset circuit=blinker\ntool A tweezers\npick A U1 grasp=ends\nplace A U1 at=0,0,-24 rpy=180,0,90\nvise close\nrelease A U1\nlift A mm=60\nwire S5 awg=30 lap=3.2 span=U1.4.tip+U1.8.tip enamel=yes\npick A W1 grasp=middle\ncut S5\nlift A mm=60";
    let lay = |extra: &str| -> (World, xetal_ext_cell::world::Outcome) {
        let mut w = World::default();
        for o in w.apply_all(&parse_program(head).unwrap()) {
            assert!(o.ok, "{o:?}");
        }
        let line = format!("lay A W1{extra}");
        let o = w.apply(&xetal_ext_cell::command::parse_line(&line).unwrap());
        (w, o)
    };
    let (_, o1) = lay("");
    assert!(
        o1.ok && o1.events.iter().any(|e| e.contains("W1.1 alongside U1.4")),
        "{o1:?}"
    );
    // where the tool's tip was before laying it: a waypoint it can reach
    let mut before = World::default();
    for o in before.apply_all(&parse_program(head).unwrap()) {
        assert!(o.ok, "{o:?}");
    }
    let p = before.tip("A").unwrap().p;
    let (_, o2) = lay(&format!(" mm=40 via={},{},{}", p[0], p[1], p[2]));
    assert!(o2.ok, "{o2:?}");
    // the same laps, a different way there
    let laps = |o: &xetal_ext_cell::world::Outcome| -> Vec<String> {
        o.events
            .iter()
            .filter(|e| e.contains("alongside"))
            .cloned()
            .collect()
    };
    assert_eq!(laps(&o1), laps(&o2));
    assert!((o1.t1 - o2.t1).abs() > 1e-6, "{} {}", o1.t1, o2.t1);
    // under the floor: refused, said why
    let (_, o3) = lay(" via=0,0,-500");
    assert!(!o3.ok && o3.refused.is_some(), "{o3:?}");
}

#[test]
fn a_block_whose_solder_does_not_melt_is_not_taken() {
    // the blinker's first jumper laid; soldering its first end with too
    // little heat leaves the solder unmelted: a search refuses that block
    // (it ran without a refusal, but no joint formed), and takes the one
    // with heat enough
    let head = "reset circuit=blinker\ntool A tweezers\npick A U1 grasp=ends\nplace A U1 at=0,0,-24 rpy=180,0,90\nvise close\nrelease A U1\nlift A mm=60\nwire S5 awg=30 lap=3.2 span=U1.4.tip+U1.8.tip enamel=yes\npick A W1 grasp=middle\ncut S5\nlift A mm=60\nlay A W1\npinch P1 on=W1.1 at=1.5\nrelease A W1\nlift A mm=60\nmove A to=0,60,60\njoints A 0 0 0 0 90 0\npresent U1.4+W1.1 at=S1";
    let mut w = World::default();
    for o in w.apply_all(&parse_program(head).unwrap()) {
        assert!(o.ok, "{o:?}");
    }
    let cold =
        parse_program("touch S1 at=U1.4+W1.1 dwell=0.1 temp=200\nfeed S1 mm=2 rate=1\nback S1")
            .unwrap();
    let why = xetal_ext_cell::search::try_on(&w, &cold)
        .err()
        .unwrap_or_default();
    assert!(why.contains("did not melt"), "{why}");
    let hot = parse_program("touch S1 at=U1.4+W1.1 dwell=1.5 temp=400\nfeed S1 mm=2 rate=1\nback S1\nwait until=U1.4+W1.1 below=100").unwrap();
    assert!(xetal_ext_cell::search::try_on(&w, &hot).is_ok());
}
