//! The bench's instruments on the circuit as built (decision C26): the
//! 555 blinker and the multivibrator, built by the cell, powered; their
//! LEDs flash at the frequencies their parts' values give (the parts'
//! own values, each within its tolerance, in each circuit's formula); a
//! meter's readings; a part gone open, behaving so.

use xetal_ext_cell::command::{parse_line, parse_program};
use xetal_ext_cell::tester::{self, Model};
use xetal_ext_cell::world::{Outcome, World};

fn run(w: &mut World, program: &str) -> Vec<Outcome> {
    let out = w.apply_all(&parse_program(program).unwrap());
    for o in &out {
        assert!(o.ok, "{o:?}");
    }
    out
}

fn said(o: &Outcome) -> String {
    o.events.join(" | ")
}

/// A part's value as its model has it (ohms, farads).
fn value(w: &World, id: &str) -> f64 {
    match tester::model(w.part(id).unwrap()).unwrap() {
        Model::Resistor(r) => r,
        Model::Capacitor(c, _, _) => c,
        m => panic!("{id}: {m:?}"),
    }
}

/// The number before " Hz" in what was said about a part.
fn hz(text: &str, who: &str) -> f64 {
    let at = text.find(who).unwrap_or_else(|| panic!("{who} in {text}"));
    let rest = &text[at..];
    let k = rest.find(" Hz").unwrap();
    rest[..k].rsplit(' ').next().unwrap().parse().unwrap()
}

#[test]
fn a_meter_reads_a_part_in_the_tray() {
    // unpowered, nothing joined: an ohmmeter across R2 reads its value;
    // nothing to read with a voltmeter or a scope before power
    let mut w = World::default();
    run(&mut w, "reset circuit=blinker");
    let out = run(&mut w, "probe R2.1 R2.2");
    let r2 = value(&w, "R2");
    let read: f64 = said(&out[0])
        .split(": ")
        .nth(1)
        .and_then(|x| x.split('k').next())
        .and_then(|x| x.parse().ok())
        .unwrap();
    assert!(
        (read * 1000.0 - r2).abs() / r2 < 0.01,
        "{} vs {r2}",
        said(&out[0])
    );
    let o = w.apply(&parse_line("volts at=R2.1").unwrap());
    assert!(!o.ok && o.refused.unwrap().contains("power on first"));
    let o = w.apply(&parse_line("power on").unwrap());
    assert!(o.ok, "{o:?}");
}

#[test]
fn the_blinker_powered_flashes_its_led() {
    let mut w = World::default();
    run(&mut w, include_str!("../../programs/blinker.cell"));
    let out = run(&mut w, "power on s=4\nosc ch=1 at=U1.3\nvolts at=U1.8");
    let power = said(&out[0]);
    // the 555 astable: 1.44 / ((R1 + 2 R2) C1), its parts' own values
    let want = 1.44 / ((value(&w, "R1") + 2.0 * value(&w, "R2")) * value(&w, "C1"));
    let got = hz(&power, "D1 flashes at");
    assert!(
        (got - want).abs() / want < 0.1,
        "{got} Hz, want {want}: {power}"
    );
    // its output swings from near 0 to near the supply less 1.7 V
    assert!(
        said(&out[1]).starts_with("channel 1 on U1.3: 0.1"),
        "{}",
        said(&out[1])
    );
    assert!(said(&out[2]).starts_with("U1.8: 8.9"), "{}", said(&out[2]));
    // the run is kept for the players: the LED and the channel
    let p = w.powered.as_ref().unwrap();
    assert_eq!(p.leds.len(), 1);
    assert_eq!(w.osc, [(1, "U1.3".to_string())]);
}

#[test]
fn the_multivibrator_powered_alternates_and_a_part_open_stops_it() {
    let mut w = World::default();
    run(&mut w, include_str!("../../programs/multivibrator.cell"));
    let broken_before = w.clone();
    let out = run(&mut w, "power on s=4");
    let power = said(&out[0]);
    // each half: a base kicked down by the other collector's swing, then
    // charging through its resistor toward the supply until it conducts,
    // R C ln((VCC - Vbe + swing) / (VCC - Vbe)). The swing is not the
    // textbook's whole supply (its 0.69 R C): an LED in the collector's
    // path, the collector rises only to the supply less the LED's drop.
    let vf = |id: &str| match tester::model(w.part(id).unwrap()).unwrap() {
        Model::Diode(vf, ..) => vf,
        m => panic!("{id}: {m:?}"),
    };
    let half = |r: &str, c: &str, led: &str| {
        let swing = 9.0 - vf(led) - 0.05;
        value(&w, r) * value(&w, c) * ((9.0 - 0.65 + swing) / (9.0 - 0.65)).ln()
    };
    let want = 1.0 / (half("R2", "C1", "D1") + half("R3", "C2", "D2"));
    for led in ["D1", "D2"] {
        let got = hz(&power, &format!("{led} flashes at"));
        assert!(
            (got - want).abs() / want < 0.1,
            "{led}: {got} Hz, want {want}: {power}"
        );
    }
    // one transistor gone open: its LED dark, the other lit steadily
    let mut w = broken_before;
    let q1 = w.parts.iter().position(|p| p.id == "Q1").unwrap();
    w.parts[q1].fault = Some("open".into());
    let out = run(&mut w, "power on s=2");
    let power = said(&out[0]);
    assert!(
        power.contains("D1 stays dark") && power.contains("D2 lit steadily"),
        "{power}"
    );
}

#[test]
fn a_signal_generator_drives_a_pin() {
    // in the tray, R2 joined to nothing: a 10 Hz sine of 2 V on one lead
    // reaches the other (through R2, nothing loading it), as the scope says
    let mut w = World::default();
    run(&mut w, "reset circuit=blinker");
    let out = run(
        &mut w,
        "gen at=R2.1 wave=sine freq=10 amp=2\npower on s=1\nosc ch=1 at=R2.2",
    );
    assert!(
        said(&out[0]).contains("a sine wave, 10 Hz, 2 V peak"),
        "{}",
        said(&out[0])
    );
    let scope = said(&out[2]);
    assert!(
        scope.starts_with("channel 1 on R2.2: -2.00 to 2.00 V"),
        "{scope}"
    );
    assert!(scope.contains(", 10 Hz,"), "{scope}");
    // off: the next run without it
    let out = run(&mut w, "gen off\npower on s=0.2\nosc ch=1 at=R2.2");
    assert!(said(&out[2]).contains("steady"), "{}", said(&out[2]));
}
