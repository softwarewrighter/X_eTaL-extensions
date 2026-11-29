//! The circuit as built, simulated electrically (decision C26, step 37;
//! the user: "the ability to test the circuit in progress and at
//! completion ... simulating powering the circuit, seeing LEDs flash or
//! alternate ... a scope of an output or probed wave-form").
//!
//! A small transient solver: modified nodal analysis with node 0 the
//! reference, backward Euler for the capacitors, Newton's method for the
//! diodes and transistors (their exponentials continued in a straight line
//! past an amp, so an iteration cannot overflow), a behavioral 555 (its
//! comparators at the control voltage and half of it, a flip-flop, the
//! discharge transistor), sources as Norton equivalents. No threads, files
//! or clocks: it runs in a browser too.

use std::sync::Arc;

/// The thermal voltage at room temperature, V.
pub const VT: f64 = 0.025_85;
/// A conductance from every node to the reference, so a node nothing
/// joins is not left floating, S.
pub const GMIN: f64 = 1e-9;
/// A transistor's junction capacitances, base-emitter and base-collector,
/// F (a 2N3904's datasheet: Cibo 8 pF, Cobo 4 pF). Without them a
/// regenerative loop (the multivibrator's) switches in no time, and no
/// step of time can follow it.
pub const C_BE: f64 = 8e-12;
/// See `C_BE`.
pub const C_BC: f64 = 4e-12;

/// A source's voltage over time.
#[derive(Clone, Debug, PartialEq)]
pub enum Wave {
    /// A steady voltage.
    Dc(f64),
    /// A square wave between `low` and `high`, `freq` Hz, high first.
    Square {
        /// Its low level, V.
        low: f64,
        /// Its high level, V.
        high: f64,
        /// Hz.
        freq: f64,
    },
    /// A sine about `offset`, `amp` volts peak, `freq` Hz.
    Sine {
        /// Its middle, V.
        offset: f64,
        /// Its peak, V.
        amp: f64,
        /// Hz.
        freq: f64,
    },
}

impl Wave {
    /// Its voltage at time `t`, s.
    #[must_use]
    pub fn at(&self, t: f64) -> f64 {
        match *self {
            Wave::Dc(v) => v,
            Wave::Square { low, high, freq } => {
                if (t * freq).fract() < 0.5 {
                    high
                } else {
                    low
                }
            }
            Wave::Sine { offset, amp, freq } => {
                offset + amp * (std::f64::consts::TAU * freq * t).sin()
            }
        }
    }
}

/// An element between nodes (0 is the reference).
#[derive(Clone, Debug, PartialEq)]
pub enum Elem {
    /// A resistor: its conductance, S.
    R(usize, usize, f64),
    /// A capacitor: farads.
    C(usize, usize, f64),
    /// A diode or LED, anode then cathode: saturation current (A) and
    /// emission coefficient times the thermal voltage (V).
    D(usize, usize, f64, f64),
    /// A bipolar transistor (Ebers-Moll): NPN or not, its emitter, base and
    /// collector, saturation current (A), forward and reverse gain.
    Q(bool, [usize; 3], f64, f64, f64),
    /// A voltage source behind a conductance (S), + node then - node.
    Src(usize, usize, f64, Wave),
    /// A 555 timer: its pins 1 to 8 (GND, TRIG, OUT, RESET, CTRL, THR,
    /// DIS, VCC) as nodes.
    Timer([usize; 8]),
}

/// A circuit: how many nodes (the reference counted), its elements, and
/// a name for each node.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Circuit {
    /// Node names, the reference first.
    pub names: Vec<String>,
    /// The elements.
    pub elems: Vec<Elem>,
}

/// A run: the node voltages and each diode's current over time.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Run {
    /// The node names, as the circuit's.
    pub names: Vec<String>,
    /// The time between samples, s.
    pub dt: f64,
    /// A row a sample: each node's voltage, V.
    pub v: Vec<Vec<f32>>,
    /// Each diode's current (its index among the elements), a value a
    /// sample, A.
    pub diodes: Vec<(usize, Vec<f32>)>,
    /// What the solver had to say (a step that did not settle).
    pub notes: Vec<String>,
}

/// A run, shared: copying the cell copies a pointer.
pub type Shared = Arc<Run>;

/// e^(v/nvt) continued in a straight line past `vm`, and its slope.
fn exp_lim(v: f64, nvt: f64, vm: f64) -> (f64, f64) {
    if v <= vm {
        let e = (v / nvt).exp();
        (e, e / nvt)
    } else {
        let e = (vm / nvt).exp();
        (e * (1.0 + (v - vm) / nvt), e / nvt)
    }
}

/// Where a junction of saturation current `is` passes an amp: past it,
/// its exponential runs straight.
fn v_max(is: f64, nvt: f64) -> f64 {
    nvt * (1.0 / is + 1.0).ln()
}

/// A diode's current and conductance at `v`.
#[must_use]
pub fn diode(v: f64, is: f64, nvt: f64) -> (f64, f64) {
    let (e, de) = exp_lim(v, nvt, v_max(is, nvt));
    (is * (e - 1.0), is * de)
}

/// The system being assembled: G v = I over the nodes but the reference.
struct System {
    n: usize,
    g: Vec<f64>,
    i: Vec<f64>,
}

impl System {
    fn new(n: usize) -> Self {
        Self {
            n,
            g: vec![0.0; n * n],
            i: vec![0.0; n],
        }
    }
    fn add(&mut self, r: usize, c: usize, x: f64) {
        if r > 0 && c > 0 {
            self.g[(r - 1) * self.n + (c - 1)] += x;
        }
    }
    /// A conductance between two nodes.
    fn cond(&mut self, a: usize, b: usize, g: f64) {
        self.add(a, a, g);
        self.add(b, b, g);
        self.add(a, b, -g);
        self.add(b, a, -g);
    }
    /// A current `x` into the node from outside.
    fn inject(&mut self, a: usize, x: f64) {
        if a > 0 {
            self.i[a - 1] += x;
        }
    }
    /// Solved by Gaussian elimination with partial pivoting.
    fn solve(mut self) -> Option<Vec<f64>> {
        let n = self.n;
        for k in 0..n {
            let p = (k..n).max_by(|&a, &b| {
                self.g[a * n + k]
                    .abs()
                    .partial_cmp(&self.g[b * n + k].abs())
                    .unwrap_or(std::cmp::Ordering::Equal)
            })?;
            if self.g[p * n + k].abs() < 1e-300 {
                return None;
            }
            if p != k {
                for c in 0..n {
                    self.g.swap(k * n + c, p * n + c);
                }
                self.i.swap(k, p);
            }
            let d = self.g[k * n + k];
            for r in k + 1..n {
                let f = self.g[r * n + k] / d;
                if f == 0.0 {
                    continue;
                }
                for c in k..n {
                    self.g[r * n + c] -= f * self.g[k * n + c];
                }
                self.i[r] -= f * self.i[k];
            }
        }
        let mut x = vec![0.0; n];
        for r in (0..n).rev() {
            let mut s = self.i[r];
            for c in r + 1..n {
                s -= self.g[r * n + c] * x[c];
            }
            x[r] = s / self.g[r * n + r];
        }
        Some(x)
    }
}

/// A 555's state: its flip-flop set (the output high, discharge off).
fn timer_state(v: &[f64], p: &[usize; 8], q: bool) -> bool {
    let at = |k: usize| v[p[k]] - v[p[0]];
    let ctrl = at(4);
    if at(3) < 0.7 {
        return false;
    }
    if at(1) < ctrl / 2.0 {
        return true;
    }
    if at(5) > ctrl {
        return false;
    }
    q
}

impl Circuit {
    /// A node by name, made if new.
    pub fn node(&mut self, name: &str) -> usize {
        if self.names.is_empty() {
            self.names.push("0".into());
        }
        if let Some(k) = self.names.iter().position(|n| n == name) {
            return k;
        }
        self.names.push(name.to_string());
        self.names.len() - 1
    }

    /// The elements stamped at the guess `x` (the previous step's `prev`,
    /// time `t`, step `dt`, the timers' states `q`).
    fn stamp(&self, x: &[f64], prev: &[f64], (t, dt): (f64, f64), q: &[bool]) -> System {
        let n = self.names.len().max(1) - 1;
        let mut s = System::new(n);
        for k in 1..=n {
            s.add(k, k, GMIN);
        }
        let mut ti = 0;
        for e in &self.elems {
            match e {
                Elem::R(a, b, g) => s.cond(*a, *b, *g),
                Elem::C(a, b, c) => {
                    let g = c / dt;
                    let was = prev[*a] - prev[*b];
                    s.cond(*a, *b, g);
                    s.inject(*a, g * was);
                    s.inject(*b, -g * was);
                }
                Elem::D(a, k, is, nvt) => {
                    let v = x[*a] - x[*k];
                    let (id, gd) = diode(v, *is, *nvt);
                    let ieq = id - gd * v;
                    s.cond(*a, *k, gd);
                    s.inject(*a, -ieq);
                    s.inject(*k, ieq);
                }
                Elem::Q(npn, [e, b, c], is, bf, br) => {
                    // its junctions' capacitances, as capacitors
                    for (x1, x2, cj) in [(*b, *e, C_BE), (*b, *c, C_BC)] {
                        let g = cj / dt;
                        let was = prev[x1] - prev[x2];
                        s.cond(x1, x2, g);
                        s.inject(x1, g * was);
                        s.inject(x2, -g * was);
                    }
                    let sign = if *npn { 1.0 } else { -1.0 };
                    let vbe = x[*b] - x[*e];
                    let vbc = x[*b] - x[*c];
                    let vm = v_max(*is, VT);
                    let (ef, gf) = exp_lim(sign * vbe, VT, vm);
                    let (er, gr) = exp_lim(sign * vbc, VT, vm);
                    // into the device at the collector and the base
                    let ic = sign * (is * (ef - er) - is / br * (er - 1.0));
                    let ib = sign * (is / bf * (ef - 1.0) + is / br * (er - 1.0));
                    let (a1, a2) = (is * gf, -is * gr - is / br * gr);
                    let (b1, b2) = (is / bf * gf, is / br * gr);
                    let ic_eq = ic - a1 * vbe - a2 * vbc;
                    let ib_eq = ib - b1 * vbe - b2 * vbc;
                    // collector: ic = ic_eq + a1 (vb - ve) + a2 (vb - vc)
                    s.add(*c, *b, a1 + a2);
                    s.add(*c, *e, -a1);
                    s.add(*c, *c, -a2);
                    s.inject(*c, -ic_eq);
                    s.add(*b, *b, b1 + b2);
                    s.add(*b, *e, -b1);
                    s.add(*b, *c, -b2);
                    s.inject(*b, -ib_eq);
                    // the emitter carries both back out
                    s.add(*e, *b, -(a1 + a2 + b1 + b2));
                    s.add(*e, *e, a1 + b1);
                    s.add(*e, *c, a2 + b2);
                    s.inject(*e, ic_eq + ib_eq);
                }
                Elem::Src(p, m, g, w) => {
                    let v = w.at(t);
                    s.cond(*p, *m, *g);
                    s.inject(*p, g * v);
                    s.inject(*m, -g * v);
                }
                Elem::Timer(p) => {
                    let on = q.get(ti).copied().unwrap_or(false);
                    ti += 1;
                    let gnd = p[0];
                    // its supply draw and the control pin's divider
                    s.cond(p[7], gnd, 1.0 / 3000.0);
                    s.cond(p[7], p[4], 1.0 / 5000.0);
                    s.cond(p[4], gnd, 1.0 / 10_000.0);
                    // the output, 1.7 V under the supply when set, 10 ohms
                    let vcc = prev[p[7]] - prev[gnd];
                    let out = if on { (vcc - 1.7).max(0.0) } else { 0.1 };
                    let g = 0.1;
                    s.cond(p[2], gnd, g);
                    s.inject(p[2], g * out);
                    s.inject(gnd, -g * out);
                    // the discharge transistor, on while reset
                    if !on {
                        s.cond(p[6], gnd, 0.1);
                    }
                }
            }
        }
        s
    }

    /// How far the node currents are from balancing at `x` (the sum of
    /// the squares of each node's net current, A^2, which every Newton step
    /// can lessen): the elements linearized at `x` carry their true
    /// currents there, so G(x) x - I(x) is the residual.
    fn residual(&self, x: &[f64], prev: &[f64], at: (f64, f64), q: &[bool]) -> f64 {
        let s = self.stamp(x, prev, at, q);
        let n = s.n;
        (0..n)
            .map(|r| {
                let gx: f64 = (0..n).map(|c| s.g[r * n + c] * x[c + 1]).sum();
                (gx - s.i[r]).powi(2)
            })
            .sum()
    }

    /// Newton's method from `x0`, damped: each step (a volt at most a node)
    /// halved until the node currents balance better than before; the
    /// voltages reached, if they settle.
    fn newton(&self, x0: &[f64], prev: &[f64], at: (f64, f64), q: &[bool]) -> Option<Vec<f64>> {
        let nodes = prev.len();
        let mut x = x0.to_vec();
        let mut r = self.residual(&x, prev, at, q);
        for _ in 0..100 {
            let sol = self.stamp(&x, prev, at, q).solve()?;
            let dx: Vec<f64> = (0..nodes)
                .map(|k| {
                    if k == 0 {
                        0.0
                    } else {
                        (sol[k - 1] - x[k]).clamp(-1.0, 1.0)
                    }
                })
                .collect();
            let mut alpha = 1.0;
            let mut next = x.clone();
            let mut rn = f64::INFINITY;
            for _ in 0..16 {
                for k in 1..nodes {
                    next[k] = x[k] + alpha * dx[k];
                }
                rn = self.residual(&next, prev, at, q);
                if rn < r || rn < 1e-24 {
                    break;
                }
                alpha /= 2.0;
            }
            let moved = dx.iter().map(|d| (alpha * d).abs()).fold(0.0, f64::max);
            x = next;
            r = rn;
            if moved < 1e-7 || r < 1e-24 {
                return Some(x);
            }
        }
        None
    }

    /// One step from `prev` to time `t` by Newton's method: the voltages
    /// reached, if they settle.
    fn settle(&self, prev: &[f64], t: f64, dt: f64, q: &[bool]) -> Option<Vec<f64>> {
        self.newton(prev, prev, (t, dt), q)
    }

    /// A step of `dt` to time `t`; where it does not settle (a switching
    /// edge: a regenerative loop flips in tens of picoseconds, its junction
    /// capacitances charging), two of half the length, down `depth`
    /// halvings: the voltages reached and whether every part settled.
    fn advance(&self, prev: &[f64], t: f64, dt: f64, q: &[bool], depth: u32) -> (Vec<f64>, bool) {
        if let Some(x) = self.settle(prev, t, dt, q) {
            return (x, true);
        }
        if depth == 0 {
            return (prev.to_vec(), false);
        }
        let (mid, a) = self.advance(prev, t - dt / 2.0, dt / 2.0, q, depth - 1);
        let (x, b) = self.advance(&mid, t, dt / 2.0, q, depth - 1);
        (x, a && b)
    }

    /// The circuit run for `seconds` in steps of `dt`, a sample kept every
    /// `every` steps, from every capacitor discharged and every node at 0.
    #[must_use]
    pub fn run(&self, seconds: f64, dt: f64, every: usize) -> Run {
        let nodes = self.names.len().max(1);
        let timers = self
            .elems
            .iter()
            .filter(|e| matches!(e, Elem::Timer(_)))
            .count();
        let mut q = vec![false; timers];
        let mut prev = vec![0.0; nodes];
        let mut out = Run {
            names: self.names.clone(),
            dt: dt * every as f64,
            ..Run::default()
        };
        let diodes: Vec<usize> = self
            .elems
            .iter()
            .enumerate()
            .filter(|(_, e)| matches!(e, Elem::D(..)))
            .map(|(k, _)| k)
            .collect();
        out.diodes = diodes.iter().map(|k| (*k, Vec::new())).collect();
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let steps = (seconds / dt).round() as usize;
        for step in 0..=steps {
            #[allow(clippy::cast_precision_loss)]
            let t = step as f64 * dt;
            let (x, settled) = self.advance(&prev, t, dt, &q, 26);
            if !settled && out.notes.len() < 5 {
                out.notes
                    .push(format!("the step at {t:.4} s did not settle"));
            }
            // the timers' flip-flops from the voltages reached
            let mut ti = 0;
            for e in &self.elems {
                if let Elem::Timer(p) = e {
                    q[ti] = timer_state(&x, p, q[ti]);
                    ti += 1;
                }
            }
            if step % every == 0 {
                #[allow(clippy::cast_possible_truncation)]
                out.v.push(x.iter().map(|v| *v as f32).collect());
                for (slot, k) in out.diodes.iter_mut().zip(&diodes) {
                    if let Elem::D(a, c, is, nvt) = &self.elems[*k] {
                        #[allow(clippy::cast_possible_truncation)]
                        slot.1.push(diode(x[*a] - x[*c], *is, *nvt).0 as f32);
                    }
                }
            }
            prev = x;
        }
        out
    }
}

/// An LED's saturation current from its forward drop (V) at 10 mA, with
/// an emission coefficient of 2.
#[must_use]
pub fn led_is(vf: f64) -> f64 {
    0.01 / ((vf / (2.0 * VT)).exp() - 1.0)
}

impl Run {
    /// A node's voltage, sample by sample.
    #[must_use]
    pub fn trace(&self, node: usize) -> Vec<f64> {
        self.v.iter().map(|r| f64::from(r[node])).collect()
    }
}

/// A trace's measures: its least and greatest, its mean, how often it
/// crosses its middle going up (Hz, over the trace), and the fraction of
/// the time it is above the middle.
#[must_use]
pub fn measures(trace: &[f64], dt: f64) -> (f64, f64, f64, f64, f64) {
    if trace.is_empty() {
        return (0.0, 0.0, 0.0, 0.0, 0.0);
    }
    let lo = trace.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = trace.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    #[allow(clippy::cast_precision_loss)]
    let n = trace.len() as f64;
    let mean = trace.iter().sum::<f64>() / n;
    let mid = (lo + hi) / 2.0;
    // rising crossings, with a little hysteresis against noise
    let band = (hi - lo) * 0.05;
    let mut ups = Vec::new();
    let mut low = trace[0] < mid;
    for (k, v) in trace.iter().enumerate() {
        if low && *v > mid + band {
            ups.push(k);
            low = false;
        } else if !low && *v < mid - band {
            low = true;
        }
    }
    #[allow(clippy::cast_precision_loss)]
    let freq = if ups.len() >= 2 {
        (ups.len() - 1) as f64 / ((ups[ups.len() - 1] - ups[0]) as f64 * dt)
    } else {
        0.0
    };
    #[allow(clippy::cast_precision_loss)]
    let duty = trace.iter().filter(|v| **v > mid).count() as f64 / n;
    if hi - lo < 1e-3 {
        return (lo, hi, mean, 0.0, duty);
    }
    (lo, hi, mean, freq, duty)
}
