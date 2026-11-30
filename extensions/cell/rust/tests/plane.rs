//! The 2D mode (decision C27): a bare board in the vise, parts standing
//! on it (let go onto it, they rest on it and ride with it), traces of
//! rigid bus wire laid flat on it between their leads, each end lapped
//! up along its lead.

use xetal_ext_cell::command::{parse_line, parse_program};
use xetal_ext_cell::world::{Outcome, World};

fn run(w: &mut World, program: &str) -> Vec<Outcome> {
    let out = w.apply_all(&parse_program(program).unwrap());
    for o in &out {
        assert!(o.ok, "{o:?}");
    }
    out
}

fn solder(j: &str) -> String {
    format!(
        "present {j} at=S1\ntouch S1 at={j} dwell=1.5 temp=400\nfeed S1 mm=2 rate=1\nback S1\nwait until={j} below=100\ninspect {j}\n"
    )
}

/// The board in the vise and the chip set on it, legs down.
pub const BOARD_AND_CHIP: &str = "reset circuit=blinker-2d
tool A tweezers
pick A B1 grasp=body
place A B1 at=0,0,-24 rpy=0,0,0
vise close
release A B1
lift A mm=60
pick A U1 grasp=ends
lift A mm=60
move A to=0,0,10
place A U1 at=0,0,-17.8 rpy=0,0,90
release A U1
lift A mm=60";

#[test]
fn a_path_is_points_and_reads_back() {
    let c = parse_line(
        "wire S5 awg=22 span=U1.2.tip+U1.6.tip lap=3.2 path=0,-1.27,-22.85/0,1.27,-22.85",
    )
    .unwrap();
    // canonical text (its arguments in order), the points a / apart; it
    // reads back as the same command
    let t = c.to_text();
    assert!(t.contains(" path=0,-1.27,-22.85/0,1.27,-22.85 "), "{t}");
    assert_eq!(parse_line(&t).unwrap(), c);
    assert!(parse_line("wire S5 awg=22 span=U1.2.tip+U1.6.tip path=0,1").is_err());
}

#[test]
fn a_part_let_go_onto_the_board_rides_with_it() {
    let mut w = World::default();
    let out = run(&mut w, BOARD_AND_CHIP);
    assert!(
        out.iter()
            .any(|o| o.events.iter().any(|e| e == "the vise holds U1"))
    );
    let before = w.frame("U1.1.tip").unwrap().p;
    run(&mut w, "stage to=90\nstage to=0");
    let after = w.frame("U1.1.tip").unwrap().p;
    assert!(xetal_ext_cell::kin::norm(xetal_ext_cell::kin::sub(before, after)) < 1e-6);
}

#[test]
fn a_trace_under_the_chip_is_lapped_at_both_ends() {
    // THR: pin 2 to pin 6, the rows' far sides, a Z under the chip's body
    // flat on the board (0.35 mm up: the wire's radius and a little)
    let mut w = World::default();
    let z = -22.85;
    let mut prog = format!(
        "{BOARD_AND_CHIP}\nwire S5 awg=22 span=U1.2.tip+U1.6.tip lap=3.2 path=0,-1.27,{z}/0,1.27,{z}\npick A W1 grasp=middle\ncut S5\nlift A mm=60\nlay A W1\nrelease A W1\nlift A mm=60\nmove A to=0,60,60\njoints A 0 0 0 0 90 0\n"
    );
    prog += &solder("U1.2+W1.1");
    prog += &solder("U1.6+W1.2");
    prog += "stage tilt=0 at=0,0,0\nstage to=0\ninspect shorts";
    let out = run(&mut w, &prog);
    for j in ["U1.2+W1.1", "U1.6+W1.2"] {
        let jj = w.joints.iter().find(|x| x.name == j).unwrap();
        assert!(
            jj.result.as_deref() == Some("good") && jj.lap >= 3.2,
            "{j}: {jj:?}"
        );
    }
    assert_eq!(out.last().unwrap().events, ["shorts: none"]);
    // let go, the trace rests on the board: the vise holds it
    assert_eq!(w.part("W1").unwrap().holder.as_deref(), Some("vise"));
}

#[test]
fn the_plane_checks_find_a_crossing_and_a_trace_off_the_plane() {
    use xetal_ext_cell::plane::{OVER, faults};
    let mut w = World::default();
    run(&mut w, BOARD_AND_CHIP);
    let z = -23.2 + OVER;
    // THR from pin 2 to 6 and VCC from 8 to 4: the chip's diagonals, both
    // through its middle; the second's corner 2 mm up
    let prog = format!(
        "wire S5 awg=22 span=U1.2.tip+U1.6.tip lap=3.2 path=0,0,{z}\nwire S5 awg=22 span=U1.8.tip+U1.4.tip lap=3.2 path=0.1,0,{}",
        z + 2.0
    );
    let f = faults(&w, &prog, "B1").unwrap();
    assert!(
        f.iter().any(|x| x.contains("W2 (VCC) is not flat")),
        "{f:?}"
    );
    assert!(
        f.iter()
            .any(|x| x.contains("W1 (THR) and W2 (VCC) come 0 mm apart")),
        "{f:?}"
    );
    // one alone is sound
    let one = format!("wire S5 awg=22 span=U1.2.tip+U1.6.tip lap=3.2 path=0,0,{z}");
    assert!(faults(&w, &one, "B1").unwrap().is_empty());
}

#[test]
fn the_blinker_built_in_2d_is_flat_and_flashes() {
    // programs/blinker-2d.cell, written by the plane builder
    let prog = include_str!("../../programs/blinker-2d.cell");
    let mut w = World::default();
    let out = run(&mut w, prog);
    assert_eq!(
        out.last().unwrap().events,
        ["check: 7 of 7 nets made, nothing damaged: the work matches its netlist"]
    );
    let f = xetal_ext_cell::plane::faults(&w, prog, "B1").unwrap();
    assert!(f.is_empty(), "{f:?}");
    // its traces on the plane (seven of its fifteen wires, on this placement)
    let traces = prog
        .lines()
        .filter(|l| l.starts_with("wire ") && l.contains("enamel=no"))
        .count();
    assert!(traces >= 7, "{traces} traces");
    let power = run(&mut w, "power on s=4");
    let said = power[0].events.join("; ");
    assert!(said.contains("D1 flashes at 1."), "{said}");
}
