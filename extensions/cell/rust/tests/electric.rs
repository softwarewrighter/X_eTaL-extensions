//! The electrical solver (decision C26) against what a bench and the
//! hand formulas say: a divider (Ohm's law), an RC charging (63% at one
//! time constant), an LED with its resistor, a 555 astable (1.44 over
//! (R1 + 2 R2) C) and a two-transistor multivibrator (each half 0.69 R C,
//! its LEDs alternating).

use xetal_ext_cell::electric::{Circuit, Elem, VT, Wave, led_is, measures};

/// A 9 V battery behind an ohm, its - at the reference.
fn battery(c: &mut Circuit, plus: &str) -> usize {
    let p = c.node(plus);
    c.elems.push(Elem::Src(p, 0, 1.0, Wave::Dc(9.0)));
    p
}

fn last(c: &Circuit, seconds: f64, node: usize) -> f64 {
    let r = c.run(seconds, 1e-4, 10);
    f64::from(r.v.last().unwrap()[node])
}

#[test]
fn a_divider_is_ohms_law() {
    let mut c = Circuit::default();
    let p = battery(&mut c, "VCC");
    let m = c.node("MID");
    c.elems.push(Elem::R(p, m, 1.0 / 1000.0));
    c.elems.push(Elem::R(m, 0, 1.0 / 2000.0));
    // 9 V over 1 ohm, 1k and 2k
    let want = 9.0 * 2000.0 / 3001.0;
    let got = last(&c, 0.001, m);
    assert!((got - want).abs() < 1e-3, "{got} {want}");
}

#[test]
fn an_rc_charges_to_63_percent_in_one_time_constant() {
    let mut c = Circuit::default();
    let p = c.node("IN");
    c.elems.push(Elem::Src(p, 0, 1e3, Wave::Dc(5.0)));
    let m = c.node("CAP");
    c.elems.push(Elem::R(p, m, 1.0 / 10_000.0));
    c.elems.push(Elem::C(m, 0, 10e-6));
    // tau = 10k x 10 uF = 0.1 s
    let r = c.run(0.1, 1e-5, 100);
    let got = f64::from(r.v.last().unwrap()[m]);
    let want = 5.0 * (1.0 - (-1.0f64).exp());
    assert!((got - want).abs() < 0.02, "{got} {want}");
}

#[test]
fn an_led_with_its_resistor() {
    let mut c = Circuit::default();
    let p = battery(&mut c, "VCC");
    let a = c.node("A");
    c.elems.push(Elem::R(p, a, 1.0 / 470.0));
    c.elems.push(Elem::D(a, 0, led_is(1.9), 2.0 * VT));
    let r = c.run(0.001, 1e-4, 1);
    let i = f64::from(*r.diodes[0].1.last().unwrap());
    // about (9 - 1.9) / 471: its drop a little above 1.9 V at 15 mA
    assert!((i - 0.0150).abs() < 0.0006, "{i}");
    let va = f64::from(r.v.last().unwrap()[a]);
    assert!((va - 1.92).abs() < 0.03, "{va}");
}

/// The blinker's 555 as an astable: R1 1k, R2 47k, C 10 uF.
fn astable() -> (Circuit, usize) {
    let mut c = Circuit::default();
    let vcc = battery(&mut c, "VCC");
    let dis = c.node("DIS");
    let thr = c.node("THR");
    let ctrl = c.node("CTRL");
    let out = c.node("OUT");
    c.elems.push(Elem::R(vcc, dis, 1.0 / 1000.0));
    c.elems.push(Elem::R(dis, thr, 1.0 / 47_000.0));
    c.elems.push(Elem::C(thr, 0, 10e-6));
    c.elems.push(Elem::C(ctrl, 0, 10e-9));
    c.elems
        .push(Elem::Timer([0, thr, out, vcc, ctrl, thr, dis, vcc]));
    (c, out)
}

#[test]
fn a_555_astable_runs_at_its_formula() {
    let (c, out) = astable();
    let r = c.run(5.0, 1e-4, 5);
    let (lo, hi, _, f, duty) = measures(&r.trace(out), r.dt);
    let want = 1.44 / ((1000.0 + 2.0 * 47_000.0) * 10e-6);
    assert!(hi > 6.5 && lo < 0.5, "{lo} {hi}");
    assert!((f - want).abs() / want < 0.08, "{f} Hz, want {want}");
    // high a little longer than low: (R1 + R2) / (R1 + 2 R2)
    assert!((duty - 48.0 / 95.0).abs() < 0.05, "{duty}");
    assert!(r.notes.is_empty(), "{:?}", r.notes);
}

#[test]
fn a_multivibrator_alternates_its_leds() {
    // as circuits/multivibrator.toml: R1 and R4 470 to the LEDs, R2 and R3
    // 47k to the bases, C1 and C2 10 uF, two 2N3904s
    let mut c = Circuit::default();
    let vcc = battery(&mut c, "VCC");
    let [l1, c1n, b2, l2, c2n, b1] = ["LED1", "C1N", "B2", "LED2", "C2N", "B1"].map(|n| c.node(n));
    let q = |e, b, k| Elem::Q(true, [e, b, k], 1e-14, 200.0, 4.0);
    c.elems.push(Elem::R(vcc, l1, 1.0 / 470.0));
    c.elems.push(Elem::D(l1, c1n, led_is(1.9), 2.0 * VT));
    c.elems.push(Elem::R(vcc, l2, 1.0 / 470.0));
    c.elems.push(Elem::D(l2, c2n, led_is(2.15), 2.0 * VT));
    c.elems.push(Elem::R(vcc, b2, 1.0 / 47_000.0));
    c.elems.push(Elem::R(vcc, b1, 1.0 / 47_000.0));
    c.elems.push(Elem::C(c1n, b2, 10e-6));
    c.elems.push(Elem::C(c2n, b1, 10e-6));
    c.elems.push(q(0, b1, c1n));
    c.elems.push(q(0, b2, c2n));
    let r = c.run(5.0, 1e-4, 5);
    assert!(r.notes.is_empty(), "{:?}", r.notes);
    // the LEDs' currents, from a second in (past the start)
    let skip = (1.0 / r.dt) as usize;
    let i1: Vec<f64> = r.diodes[0].1[skip..]
        .iter()
        .map(|x| f64::from(*x))
        .collect();
    let i2: Vec<f64> = r.diodes[1].1[skip..]
        .iter()
        .map(|x| f64::from(*x))
        .collect();
    let (_, hi1, _, f1, d1) = measures(&i1, r.dt);
    let (_, _, _, f2, d2) = measures(&i2, r.dt);
    let want = 1.0 / (2.0 * 0.693 * 47_000.0 * 10e-6);
    assert!(hi1 > 0.01, "lit at {hi1} A");
    assert!((f1 - want).abs() / want < 0.15, "{f1} Hz, want {want}");
    assert!((f2 - want).abs() / want < 0.15, "{f2} Hz, want {want}");
    assert!(
        (d1 - 0.5).abs() < 0.12 && (d2 - 0.5).abs() < 0.12,
        "{d1} {d2}"
    );
    // one lit while the other is dark: rarely both
    let both = i1
        .iter()
        .zip(&i2)
        .filter(|(a, b)| **a > 0.003 && **b > 0.003)
        .count();
    assert!(
        (both as f64) < 0.1 * i1.len() as f64,
        "both lit {both} of {}",
        i1.len()
    );
}
