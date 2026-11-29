//! The bench's instruments on the circuit as built (decision C26, step
//! 37): `power on` runs it from its battery for a time; `volts` reads a
//! voltmeter off that run, `osc` a scope's channel; `gen` sets a signal
//! generator on a pin for the next run; `probe` is an ohmmeter on the
//! unpowered work. What conducts is what the cell made -- its joints,
//! wires, a ground plane's posts and any short, as `check` judges them --
//! and each part is its electrical model (the tester's, a 555 behavioral,
//! the battery 9 V behind an ohm).

use crate::electric::{self, Circuit, Elem, Run, VT, Wave};
use crate::tester::{self, Model};
use crate::world::{Halt, World, num1};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The battery's voltage, V (illustrative: a fresh 9 V cell).
pub const BATTERY_V: f64 = 9.0;
/// Its internal resistance, ohms (illustrative).
pub const BATTERY_R: f64 = 1.0;
/// The solver's step, s, and how many make a sample.
pub const STEP: f64 = 1e-4;
/// See `STEP`.
pub const EVERY: usize = 10;
/// An LED fully bright at this current, A (for players).
pub const LED_FULL: f64 = 0.02;
/// A signal generator's output resistance, ohms.
pub const GEN_R: f64 = 50.0;

/// A signal generator on a pin.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Gen {
    /// The pin its output is on (its common on the battery's -).
    pub at: String,
    /// square or sine.
    pub wave: String,
    /// Hz.
    pub freq: f64,
    /// Peak, V.
    pub amp: f64,
    /// Its middle, V.
    pub offset: f64,
}

/// A run of the circuit as built (saved with the cell: a page's worker
/// hands the cell back as JSON).
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct Powered {
    /// When it was powered, the cell's clock, s.
    pub t0: f64,
    /// The run.
    pub run: Run,
    /// Each pin's node in it.
    pub nodes: BTreeMap<String, usize>,
    /// Each LED: its part and its diode's index among the elements.
    pub leds: Vec<(String, usize)>,
}

/// The circuit as built, and each pin's node and each LED's element.
pub struct Built {
    /// The circuit.
    pub circuit: Circuit,
    /// Each pin's node.
    pub nodes: BTreeMap<String, usize>,
    /// Each LED: its part, its diode's element index.
    pub leds: Vec<(String, usize)>,
    /// The battery's + and - nodes, if a battery snap is there.
    pub battery: Option<(usize, usize)>,
}

/// A diode's saturation current from its drop at 10 mA (emission
/// coefficient 2, as `electric::led_is`).
fn diode_is(vf: f64) -> f64 {
    electric::led_is(vf)
}

impl World {
    /// The circuit as built: a node per conductor (named for the net it
    /// carries, else a pin), the reference the battery's - (or the
    /// reference `ground` names), each part its model (an IC only while
    /// `powered`: unpowered, a meter sees nothing through it).
    ///
    /// # Errors
    ///
    /// A part's model cannot be made (a marking that says no value).
    pub fn circuit_as_built(&self, ground: Option<&str>, powered: bool) -> Result<Built, String> {
        let mut sets = self.conductors();
        let parts: Vec<&crate::world::Part> = self
            .parts
            .iter()
            .filter(|p| !p.lost && p.wire.is_none() && !p.is_tool())
            .collect();
        // every pin of every part, and its conductor
        let mut pins: Vec<String> = Vec::new();
        for p in &parts {
            if let Ok(k) = p.kind_of() {
                for pin in &k.pins {
                    pins.push(format!("{}.{}", p.id, pin.name));
                }
            }
        }
        // the conductors' names: the nets they carry, else their first pin
        let mut names: BTreeMap<String, String> = BTreeMap::new();
        for n in crate::layout::nets(&self.circuit).unwrap_or_default() {
            if let Some(first) = n.pins.first() {
                let root = sets.find(first);
                names
                    .entry(root)
                    .and_modify(|x| {
                        if !x.split('+').any(|y| y == n.name) {
                            *x = format!("{x}+{}", n.name);
                        }
                    })
                    .or_insert_with(|| n.name.clone());
            }
        }
        let battery = parts.iter().find(|p| p.kind == "battery-snap");
        let reference = ground
            .map(str::to_string)
            .or_else(|| battery.map(|b| format!("{}.2", b.id)))
            .or_else(|| pins.first().cloned())
            .unwrap_or_default();
        let ref_root = sets.find(&reference);
        let mut circuit = Circuit::default();
        circuit.names.push(
            names
                .get(&ref_root)
                .cloned()
                .unwrap_or_else(|| reference.clone()),
        );
        let mut nodes = BTreeMap::new();
        let mut root_node: BTreeMap<String, usize> = BTreeMap::new();
        root_node.insert(ref_root, 0);
        for pin in &pins {
            let root = sets.find(pin);
            let k = match root_node.get(&root) {
                Some(k) => *k,
                None => {
                    let name = names.get(&root).cloned().unwrap_or_else(|| pin.clone());
                    let k = circuit.node(&name);
                    root_node.insert(root, k);
                    k
                }
            };
            nodes.insert(pin.clone(), k);
        }
        let at = |p: &crate::world::Part, pin: &str| -> usize {
            nodes.get(&format!("{}.{pin}", p.id)).copied().unwrap_or(0)
        };
        let mut leds = Vec::new();
        for p in &parts {
            if p.kind == "battery-snap" {
                continue;
            }
            let model = tester::model(p)?;
            match model {
                Model::Resistor(ohms) => {
                    circuit
                        .elems
                        .push(Elem::R(at(p, "1"), at(p, "2"), 1.0 / ohms.max(1e-3)));
                }
                Model::Capacitor(f, _, plus) => {
                    let (a, b) = match plus.as_deref() {
                        Some("2") => ("2", "1"),
                        _ => ("1", "2"),
                    };
                    circuit.elems.push(Elem::C(at(p, a), at(p, b), f));
                }
                Model::Diode(vf, anode, cathode, color) => {
                    if color.is_some() {
                        leds.push((p.id.clone(), circuit.elems.len()));
                    }
                    circuit.elems.push(Elem::D(
                        at(p, &anode),
                        at(p, &cathode),
                        diode_is(vf),
                        2.0 * VT,
                    ));
                }
                Model::Bjt(npn, hfe, [e, b, c]) => {
                    circuit.elems.push(Elem::Q(
                        npn,
                        [at(p, &e), at(p, &b), at(p, &c)],
                        1e-14,
                        hfe,
                        4.0,
                    ));
                }
                Model::Short => {
                    if let Ok(k) = p.kind_of() {
                        for w in k.pins.windows(2) {
                            circuit
                                .elems
                                .push(Elem::R(at(p, &w[0].name), at(p, &w[1].name), 1e3));
                        }
                    }
                }
                Model::Open => {}
                Model::Other(_) => {
                    let mark = p
                        .value
                        .clone()
                        .or_else(|| p.mark.clone())
                        .unwrap_or_default();
                    if powered && p.kind == "dip8" && mark.contains("555") {
                        let pin = |k: usize| at(p, &k.to_string());
                        circuit.elems.push(Elem::Timer([
                            pin(1),
                            pin(2),
                            pin(3),
                            pin(4),
                            pin(5),
                            pin(6),
                            pin(7),
                            pin(8),
                        ]));
                    }
                }
            }
        }
        let battery = battery.map(|b| (at(b, "1"), at(b, "2")));
        Ok(Built {
            circuit,
            nodes,
            leds,
            battery,
        })
    }

    /// `power on s=S`: the battery connected and the circuit run for `s`
    /// seconds (the cell's clock with it), the signal generators on; what
    /// each LED did, said.
    pub(crate) fn power_on(&mut self, seconds: f64, events: &mut Vec<String>) -> Result<(), Halt> {
        let mut built = self.circuit_as_built(None, true).map_err(Halt::Refused)?;
        let (plus, minus) = built.battery.ok_or_else(|| {
            Halt::Refused("no battery snap in the work: nothing to power it from".into())
        })?;
        if plus == minus {
            return Err(Halt::Refused(
                "the battery's + and - are joined: a short across it".into(),
            ));
        }
        built
            .circuit
            .elems
            .push(Elem::Src(plus, minus, 1.0 / BATTERY_R, Wave::Dc(BATTERY_V)));
        for g in &self.gens {
            let node = *built.nodes.get(&g.at).ok_or_else(|| {
                Halt::Refused(format!("the generator's pin {} is not in the work", g.at))
            })?;
            let wave = if g.wave == "sine" {
                Wave::Sine {
                    offset: g.offset,
                    amp: g.amp,
                    freq: g.freq,
                }
            } else {
                Wave::Square {
                    low: g.offset - g.amp,
                    high: g.offset + g.amp,
                    freq: g.freq,
                }
            };
            built
                .circuit
                .elems
                .push(Elem::Src(node, minus, 1.0 / GEN_R, wave));
        }
        let run = built.circuit.run(seconds, STEP, EVERY);
        let t0 = self.t;
        let vcc = run
            .v
            .last()
            .map_or(0.0, |r| f64::from(r[plus]) - f64::from(r[minus]));
        events.push(format!(
            "powered {} s from {} V: {} V across the battery at the end",
            num1(seconds),
            num1(BATTERY_V),
            num1(vcc)
        ));
        for (id, k) in &built.leds {
            if let Some((_, i)) = run.diodes.iter().find(|(e, _)| e == k) {
                let trace: Vec<f64> = i.iter().map(|x| f64::from(*x)).collect();
                let (_, hi, _, f, _) = electric::measures(&trace, run.dt);
                let lit =
                    trace.iter().filter(|x| **x > 0.002).count() as f64 / trace.len().max(1) as f64;
                // by how much of the run it is lit (over 2 mA)
                events.push(if lit < 0.05 {
                    if hi > 0.002 {
                        format!(
                            "{id} stays dark (a flash at power-up, {} mA)",
                            num1(hi * 1000.0)
                        )
                    } else {
                        format!("{id} stays dark")
                    }
                } else if lit > 0.95 {
                    format!("{id} lit steadily, {} mA", num1(hi * 1000.0))
                } else if f > 0.0 {
                    format!(
                        "{id} flashes at {} Hz, lit {}% of the time, {} mA at its brightest",
                        num1(f),
                        (lit * 100.0).round(),
                        num1(hi * 1000.0)
                    )
                } else {
                    format!(
                        "{id} lit {}% of the time, {} mA at its brightest",
                        (lit * 100.0).round(),
                        num1(hi * 1000.0)
                    )
                });
            }
        }
        for n in run.notes.iter().take(2) {
            events.push(format!("the solver: {n}"));
        }
        self.advance(seconds, None);
        self.powered = Some(Powered {
            t0,
            run,
            nodes: built.nodes,
            leds: built.leds,
        });
        Ok(())
    }

    /// The last run, or why there is none.
    fn last_run(&self) -> Result<&Powered, Halt> {
        self.powered
            .as_ref()
            .ok_or_else(|| Halt::Refused("nothing has been powered: power on first".into()))
    }

    /// `volts at=PIN [ref=PIN] [t=S]`: a voltmeter's reading off the last
    /// run, at `t` seconds into it (its end if not given).
    pub(crate) fn volts(
        &mut self,
        at: &str,
        reference: Option<&str>,
        t: Option<f64>,
        events: &mut Vec<String>,
    ) -> Result<(), Halt> {
        let p = self.last_run()?;
        let node = |pin: &str| -> Result<usize, Halt> {
            p.nodes
                .get(pin)
                .copied()
                .ok_or_else(|| Halt::Refused(format!("{pin} is not in the work")))
        };
        let a = node(at)?;
        let b = reference.map(node).transpose()?.unwrap_or(0);
        let n = p.run.v.len();
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let k = t.map_or(n - 1, |t| ((t / p.run.dt).round() as usize).min(n - 1));
        let v = f64::from(p.run.v[k][a]) - f64::from(p.run.v[k][b]);
        #[allow(clippy::cast_precision_loss)]
        let when = k as f64 * p.run.dt;
        events.push(format!(
            "{at}: {:.3} V from {} at {} s",
            v,
            reference.unwrap_or(&p.run.names[0]),
            num1(when)
        ));
        Ok(())
    }

    /// `osc ch=N at=PIN`: a scope's channel on a pin over the last run (a
    /// player draws it); its measures, said.
    pub(crate) fn osc(&mut self, ch: u8, at: &str, events: &mut Vec<String>) -> Result<(), Halt> {
        let p = self.last_run()?;
        let node = *p
            .nodes
            .get(at)
            .ok_or_else(|| Halt::Refused(format!("{at} is not in the work")))?;
        let (lo, hi, mean, f, duty) = electric::measures(&p.run.trace(node), p.run.dt);
        events.push(format!(
            "channel {ch} on {at}: {:.2} to {:.2} V, mean {:.2} V{}",
            lo,
            hi,
            mean,
            if f > 0.0 {
                format!(
                    ", {} Hz, high {}% of the time",
                    num1(f),
                    (duty * 100.0).round()
                )
            } else {
                ", steady".to_string()
            }
        ));
        self.osc.retain(|(c, _)| *c != ch);
        self.osc.push((ch, at.to_string()));
        Ok(())
    }

    /// `gen at=PIN wave= freq= amp= [offset=]`, or `gen off`: a signal
    /// generator for the next run.
    pub(crate) fn set_gen(&mut self, g: Option<Gen>, events: &mut Vec<String>) {
        match g {
            None => {
                self.gens.clear();
                events.push("the signal generator off".into());
            }
            Some(g) => {
                events.push(format!(
                    "the signal generator on {}: a {} wave, {} Hz, {} V peak about {} V",
                    g.at,
                    g.wave,
                    num1(g.freq),
                    num1(g.amp),
                    num1(g.offset)
                ));
                self.gens.retain(|x| x.at != g.at);
                self.gens.push(g);
            }
        }
    }

    /// `probe A B`: an ohmmeter between two pins of the unpowered work (0.5
    /// V behind 10 kilohms, as a meter's test voltage; a capacitor reads
    /// as it charges, a diode one way and not the other).
    pub(crate) fn probe_ohms(
        &mut self,
        from: &str,
        to: &str,
        events: &mut Vec<String>,
    ) -> Result<(), Halt> {
        let mut built = self
            .circuit_as_built(Some(to), false)
            .map_err(Halt::Refused)?;
        let a = *built
            .nodes
            .get(from)
            .ok_or_else(|| Halt::Refused(format!("{from} is not in the work")))?;
        if !built.nodes.contains_key(to) {
            return Err(Halt::Refused(format!("{to} is not in the work")));
        }
        if a == 0 {
            events.push(format!("{from} to {to}: 0 ohms (one conductor)"));
            return Ok(());
        }
        let rm = 10_000.0;
        let vt = 0.5;
        built
            .circuit
            .elems
            .push(Elem::Src(a, 0, 1.0 / rm, Wave::Dc(vt)));
        let run = built.circuit.run(0.05, 1e-4, 10);
        let v = run.v.last().map_or(0.0, |r| f64::from(r[a]));
        let i = (vt - v) / rm;
        events.push(if i <= 1e-12 || v > vt * 0.999 {
            format!("{from} to {to}: open (over 50 megohms)")
        } else {
            let ohms = v / i;
            format!("{from} to {to}: {} ohms", format_ohms(ohms))
        });
        self.advance(1.0, None);
        Ok(())
    }
}

/// Ohms as a meter shows them (3 figures, k and M).
fn format_ohms(r: f64) -> String {
    if r >= 1e6 {
        format!("{:.3}M", r / 1e6)
    } else if r >= 1e3 {
        format!("{:.3}k", r / 1e3)
    } else {
        format!("{r:.2}")
    }
}
