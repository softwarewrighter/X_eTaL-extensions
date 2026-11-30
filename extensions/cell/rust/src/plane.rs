//! The 2D mode's builder (decision C27): a circuit built on a plane --
//! the board in the vise; each part formed (an axial's leads bent down; a
//! radial as it comes, its shorter lead lapped higher), carried over its
//! place and let go just over the board, landing on its legs; the nets
//! routed on the board's top from where the legs stand (route.rs); each
//! link a trace of rigid bus wire laid flat between its two legs and
//! lapped up each, soldered; a link the plane cannot carry a jumper of
//! enameled wire over it; a battery snap beside the vise, jumped in.
//! Each block is tried on the simulator (search.rs), the first of its
//! candidates taken kept: the program is the cell's own.

use crate::command::parse_program;
use crate::kin::{self, V3};
use crate::route::{self, Routed};
use crate::search;
use crate::world::World;

/// A part's place on the board: its id, where its body's middle stands
/// (x, y in the cell's frame) and its turn about the vertical.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    /// The part.
    pub id: String,
    /// Where, x and y.
    pub at: [f64; 2],
    /// Its turn, degrees.
    pub yaw: f64,
}

/// What the builder made: the program, its notes (each choice and
/// refusal), what the router did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Built {
    /// The program, a command a line.
    pub program: String,
    /// What was tried and why it was not taken.
    pub notes: Vec<String>,
    /// The routing.
    pub routed: Routed,
}

/// How high a trace lies over the board's top: the wire's radius and a
/// little, mm. A part let go drops onto its legs, their tips resting on
/// the board, so a trace's end meets its leg this high up it (`foot`), not
/// at its tip (a thin leg's tip is lower than a wire's middle).
pub const OVER: f64 = 0.65;

/// How high over the board a jumper crosses it: over every part standing
/// on it, mm.
pub const HIGH: f64 = 20.0;

struct Builder {
    w: World,
    out: Built,
    wires: usize,
    /// Where each trimmed part's leads were cut, mm along them.
    cut: std::collections::HashMap<String, f64>,
    /// The board's top, z, and half its width in y.
    top: f64,
    board_half_y: f64,
}

fn solder(j: &str) -> String {
    format!(
        "present {j} at=S1\ntouch S1 at={j} dwell=1.5 temp=400\nfeed S1 mm=2 rate=1\nback S1\nwait until={j} below=100\ninspect {j}\n"
    )
}

fn n3(v: V3) -> String {
    let r = |x: f64| crate::command::num((x * 1000.0).round() / 1000.0);
    format!("{},{},{}", r(v[0]), r(v[1]), r(v[2]))
}

/// Where a part's leads are cut for standing on the board (mm along the
/// lead), a leg of about 4 mm left: an axial's (formed: its bend 4 mm out)
/// at 10; a radial's 4 mm past its last bend; a chip's not at all.
fn trim_at(k: &crate::parts::PartKind) -> Option<f64> {
    match k.kind.as_str() {
        "axial-resistor" | "axial-diode" => Some(10.0),
        "radial-electrolytic" | "ceramic-disc" | "led-5mm" => {
            let lead = &k.pins.first()?.lead;
            let bends: f64 = lead
                .windows(2)
                .take(lead.len().saturating_sub(2))
                .map(|w| kin::norm(kin::sub(w[1], w[0])))
                .sum();
            Some(bends + 4.0)
        }
        _ => None,
    }
}

impl Builder {
    /// The first of the candidates the simulator takes, kept; or why none.
    fn take(&mut self, what: &str, candidates: &[String]) -> Result<usize, String> {
        let programs: Vec<Result<Vec<crate::command::Command>, String>> = candidates
            .iter()
            .map(|c| parse_program(c).map_err(|e| format!("no parse: {e}")))
            .collect();
        let (taken, why) = search::first_taken(&self.w, &programs);
        for y in &why {
            self.out.notes.push(format!("{what}: {y}"));
        }
        match taken {
            Some((k, w, _)) => {
                self.w = w;
                self.out.program.push_str(&candidates[k]);
                Ok(k)
            }
            None => Err(format!(
                "{what}: nothing taken ({})",
                why.last().cloned().unwrap_or_default()
            )),
        }
    }

    /// The board's top, z.
    fn top(&self, board: &str) -> Result<f64, String> {
        let p = self
            .w
            .part(board)
            .ok_or_else(|| format!("no part {board}"))?;
        let k = p.kind_of()?;
        Ok(self.w.frame(board)?.p[2] + k.body.size.map_or(1.6, |s| s[2]) / 2.0)
    }

    /// The point on a leg a trace's end meets: `OVER` up from the board
    /// (its tip rests on it), as a frame (`D1.1.3.6`, mm along the lead).
    fn foot(&self, pin: &str) -> Result<String, String> {
        let (id, pn) = pin
            .split_once('.')
            .ok_or_else(|| format!("{pin} is not a pin"))?;
        let k = self
            .w
            .part(id)
            .ok_or_else(|| format!("no part {id}"))?
            .kind_of()?;
        let p = k.pin(pn).ok_or_else(|| format!("{id} has no pin {pn}"))?;
        let len = self
            .cut
            .get(id)
            .copied()
            .unwrap_or_else(|| crate::leads::length(&p.lead));
        let along = len - (OVER - p.diameter / 2.0).max(0.1);
        Ok(format!(
            "{pin}.{}",
            crate::command::num((along * 100.0).round() / 100.0)
        ))
    }

    /// A part formed in the arm, its tips' depth under its body then.
    fn form(&self, id: &str) -> Result<String, String> {
        let p = self.w.part(id).ok_or_else(|| format!("no part {id}"))?;
        let k = p.kind_of()?;
        Ok(match k.kind.as_str() {
            "axial-resistor" | "axial-diode" => format!(
                "insert A on={id}.1 at=4\nform angle=90\nlift A mm=30\ninsert A on={id}.2 at=4\nform angle=90\nlift A mm=60\n"
            ),
            _ => String::new(),
        })
    }

    /// A part set on the board at its place: picked, formed, carried over
    /// it, let go with its tips at the traces' height (they rest there).
    fn place(&mut self, pl: &Place, top: f64) -> Result<(), String> {
        let id = &pl.id;
        let k = self
            .w
            .part(id)
            .ok_or_else(|| format!("no part {id}"))?
            .kind_of()?;
        let grasp = if k.kind.starts_with("dip") {
            "ends"
        } else {
            "body"
        };
        let mut head = format!(
            "pick A {id} grasp={grasp}\nlift A mm=60\n{}",
            self.form(id)?
        );
        // where the tips hang under the body, formed and trimmed: tried on
        // a copy
        let mut probe = self.w.clone();
        let _ = probe.apply_all(&parse_program(&head)?);
        if let Some(at) = trim_at(&k) {
            self.cut.insert(id.clone(), at);
            // each lead's cut brought to the cutter's point (the body goes
            // where the arm is sent), from above
            let s4 = crate::stations::data()?
                .into_iter()
                .find(|s| s.name == "S4")
                .ok_or("no cutter S4")?
                .point;
            // a lead cut in passes, each piece falling short of the board
            // under the cutter's point (at most 15 mm of it)
            for pin in &k.pins {
                let mut cuts = Vec::new();
                let mut end = crate::leads::length(&pin.lead);
                while end - at > 15.0 {
                    end -= 15.0;
                    cuts.push(end);
                }
                cuts.push(at);
                for c in cuts {
                    let body = probe.frame(id)?.p;
                    let c = (c * 10.0).round() / 10.0;
                    let cut = probe
                        .frame(&format!("{id}.{}.{}", pin.name, crate::command::num(c)))?
                        .p;
                    let t = kin::add(body, kin::sub(s4, cut));
                    let block = format!(
                        "move A to={}\nmove A to={}\ntrim S4 on={id}.{} at={}\nlift A mm=40\n",
                        n3(kin::add(t, [0.0, 0.0, 30.0])),
                        n3(t),
                        pin.name,
                        crate::command::num(c)
                    );
                    let _ = probe.apply_all(&parse_program(&block)?);
                    head.push_str(&block);
                }
            }
        }
        let _ = probe.apply_all(&parse_program(&format!(
            "move A to={},{},30\n",
            pl.at[0], pl.at[1]
        ))?);
        let body = probe.frame(id)?.p[2];
        let low = k
            .pins
            .iter()
            .filter_map(|p| probe.frame(&format!("{id}.{}.tip", p.name)).ok())
            .map(|f| f.p[2])
            .fold(f64::INFINITY, f64::min);
        let yaw = crate::command::num(pl.yaw);
        let (x, y) = (pl.at[0], pl.at[1]);
        // let go, it drops onto its legs: their tips rest on the board
        let z = top + OVER + (body - low);
        let body_of = |rpy: &str| {
            format!(
                "{head}move A to={x},{y},40\nmove A to={x},{y},{zz}\nplace A {id} at={x},{y},{z} rpy={rpy}\nrelease A {id}\nlift A mm=60\n",
                zz = crate::command::num(((z + 25.0) * 100.0).round() / 100.0),
                z = crate::command::num((z * 100.0).round() / 100.0)
            )
        };
        let cands = vec![
            body_of(&format!("0,0,{yaw}")),
            body_of(&format!("180,0,{yaw}")),
        ];
        self.take(&format!("place {id}"), &cands).map(|_| ())
    }

    /// A trace from pin `a` to pin `b` through `corners`, lapped up both
    /// legs and soldered; a few ways of laying it tried.
    fn trace(&mut self, a: &str, b: &str, corners: &[[f64; 2]], z: f64) -> Result<(), String> {
        let (fa, fb) = (self.foot(a)?, self.foot(b)?);
        self.wires += 1;
        let wid = format!("W{}", self.wires);
        let path = if corners.is_empty() {
            String::new()
        } else {
            let pts: Vec<String> = corners.iter().map(|c| n3([c[0], c[1], z])).collect();
            format!(" path={}", pts.join("/"))
        };
        let block = |lay: &str| {
            format!(
                "wire S5 awg=22 span={fa}+{fb} lap=3.2{path} enamel=no\npick A {wid} grasp=middle\ncut S5\nlift A mm=60\nlay A {wid}{lay}\nrelease A {wid}\nlift A mm=60\nmove A to=0,60,60\njoints A 0 0 0 0 90 0\n{}{}stage tilt=0 at=0,0,0\nstage to=0\n",
                solder(&format!("{a}+{wid}.1")),
                solder(&format!("{b}+{wid}.2"))
            )
        };
        let cands: Vec<String> = [
            "",
            " mm=40",
            " mm=60",
            " from=0,-1,1",
            " from=0,1,1",
            " from=1,0,1",
            " from=-1,0,1",
        ]
        .iter()
        .map(|l| block(l))
        .collect();
        match self.take(&format!("trace {a} to {b}"), &cands) {
            Ok(_) => Ok(()),
            Err(e) => {
                self.wires -= 1;
                Err(e)
            }
        }
    }

    /// A jumper of enameled wire over the plane from `a` to `b` (a link the
    /// plane could not carry): over its middle, a few heights.
    fn jumper(&mut self, a: &str, b: &str, top: f64) -> Result<(), String> {
        let (fa, fb) = (self.foot(a)?, self.foot(b)?);
        self.wires += 1;
        let wid = format!("W{}", self.wires);
        let pa = self.w.frame(&format!("{a}.tip"))?.p;
        let pb = self.w.frame(&format!("{b}.tip"))?.p;
        let mid = kin::scale(kin::add(pa, pb), 0.5);
        let block = |h: f64, lay: &str| {
            format!(
                "wire S5 awg=30 span={fa}+{fb} lap=3.2 via={} enamel=yes\npick A {wid} grasp=middle\ncut S5\nlift A mm=60\nlay A {wid}{lay}\nrelease A {wid}\nlift A mm=60\nmove A to=0,60,60\njoints A 0 0 0 0 90 0\n{}{}stage tilt=0 at=0,0,0\nstage to=0\n",
                n3([mid[0], mid[1], top + h]),
                solder(&format!("{a}+{wid}.1")),
                solder(&format!("{b}+{wid}.2"))
            )
        };
        let mut cands = Vec::new();
        for h in [12.0, 18.0, 25.0] {
            for lay in ["", " mm=40", " from=0,-1,1"] {
                cands.push(block(h, lay));
            }
        }
        match self.take(&format!("jumper {a} to {b}"), &cands) {
            Ok(_) => Ok(()),
            Err(e) => {
                self.wires -= 1;
                Err(e)
            }
        }
    }
}

/// A circuit built on its plane board: `board` the board's id, the other
/// parts at their places (in order), a battery snap (if the circuit has
/// one, and it is not placed) beside the vise. Each block tried on the
/// simulator; what could not be done said in the notes.
///
/// # Errors
///
/// The circuit or a part is unknown, or a step nothing could do.
pub fn build(circuit: &str, board: &str, places: &[Place]) -> Result<Built, String> {
    let mut b = Builder {
        w: World::default(),
        out: Built::default(),
        wires: 0,
        cut: std::collections::HashMap::new(),
        top: 0.0,
        board_half_y: 20.0,
    };
    b.take(
        "the board",
        &[format!("reset circuit={circuit}\ntool A tweezers\npick A {board} grasp=body\nplace A {board} at=0,0,-24 rpy=0,0,0\nvise close\nrelease A {board}\nlift A mm=60\n")],
    )?;
    let top = b.top(board)?;
    b.top = top;
    // the trimmed parts first, the chip after: nothing near the cutter's
    // point (over the board's middle) while it cuts
    let mut order: Vec<&Place> = places.iter().collect();
    order.sort_by_key(|pl| {
        b.w.part(&pl.id)
            .and_then(|p| p.kind_of().ok())
            .is_none_or(|k| trim_at(&k).is_none())
    });
    for pl in order {
        b.place(pl, top)?;
    }
    // the nets' pins on the board, where their tips stand
    let placed: Vec<&str> = places.iter().map(|p| p.id.as_str()).collect();
    let nets = crate::layout::nets(circuit)?;
    let mut on_board = Vec::new();
    for n in &nets {
        let pins: Vec<(String, [f64; 2])> = n
            .pins
            .iter()
            .filter(|p| placed.iter().any(|id| p.split('.').next() == Some(*id)))
            .filter_map(|p| {
                b.w.frame(&format!("{p}.tip"))
                    .ok()
                    .map(|f| (p.clone(), [f.p[0], f.p[1]]))
            })
            .collect();
        on_board.push((n.name.clone(), pins));
    }
    let size =
        b.w.part(board)
            .and_then(|p| p.kind_of().ok())
            .and_then(|k| k.body.size)
            .unwrap_or([60.0, 40.0, 1.6]);
    b.board_half_y = size[1] / 2.0;
    let bounds = [
        -size[0] / 2.0 + 1.0,
        -size[1] / 2.0 + 1.0,
        size[0] / 2.0 - 1.0,
        size[1] / 2.0 - 1.0,
    ];
    // under each chip, between its rows and on past its end pins: no trace
    // (nothing could lay one there); its traces go outward
    let mut keepouts = Vec::new();
    for id in &placed {
        let Some(k) = b.w.part(id).and_then(|p| p.kind_of().ok()) else {
            continue;
        };
        if !k.kind.starts_with("dip") {
            continue;
        }
        let n = k.pins.len();
        let tip = |i: usize| {
            b.w.frame(&format!("{id}.{i}.tip"))
                .map(|f| [f.p[0], f.p[1]])
        };
        let (p1, pr, pn) = (tip(1)?, tip(n / 2)?, tip(n)?);
        let along = [pr[0] - p1[0], pr[1] - p1[1]];
        let across = [pn[0] - p1[0], pn[1] - p1[1]];
        let (la, lc) = (along[0].hypot(along[1]), across[0].hypot(across[1]));
        keepouts.push(route::Keepout {
            // halfway from pin 1 to the far corner (pin 1 on along and across)
            c: [
                p1[0] + (along[0] + across[0]) / 2.0,
                p1[1] + (along[1] + across[1]) / 2.0,
            ],
            u: [along[0] / la, along[1] / la],
            half: [
                la / 2.0 + 2.5,
                lc / 2.0 - route::RULES.pin - route::RULES.margin / 2.0,
            ],
        });
    }
    let routed = route::route_around(bounds, &on_board, &keepouts, route::RULES);
    let z = top + OVER;
    for l in &routed.links {
        if let Err(e) = b.trace(&l.from, &l.to, &l.corners, z) {
            b.out.notes.push(e);
            b.jumper(&l.from, &l.to, top).or_else(|e| {
                b.out.notes.push(e);
                Ok::<(), String>(())
            })?;
        }
    }
    for (net, from, to) in &routed.open {
        b.out.notes.push(format!(
            "{net}: {from} to {to} not routed on the plane: a jumper"
        ));
        if let Err(e) = b.jumper(from, to, top) {
            b.out.notes.push(e);
        }
    }
    b.out.routed = routed;
    // a battery snap off the board: beside the vise, its leads jumped in
    battery(&mut b, &nets, &placed)?;
    b.take("the end", &["inspect shorts\ncheck\n".to_string()])?;
    Ok(b.out)
}

/// A battery snap not on the board: set on the turntable beside the vise
/// (the far side from the arm, as the blinker's), each lead jumped to the
/// nearest pin of its net on the board.
fn battery(b: &mut Builder, nets: &[crate::layout::Net], placed: &[&str]) -> Result<(), String> {
    let Some(bt) =
        b.w.parts
            .iter()
            .find(|p| p.kind == "battery-snap" && !placed.contains(&p.id.as_str()))
            .map(|p| p.id.clone())
    else {
        return Ok(());
    };
    let spots = [
        "0,-50,-56.4",
        "0,-46,-56.4",
        "-12,-50,-56.4",
        "12,-50,-56.4",
    ];
    let cands: Vec<String> = spots
        .iter()
        .map(|s| {
            let (x, y) = {
                let v: Vec<&str> = s.split(',').collect();
                (v[0].to_string(), v[1].to_string())
            };
            format!("pick A {bt} grasp=body\nlift A mm=60\nmove A to={x},{y},20\nplace A {bt} at={s} rpy=0,0,180\nrelease A {bt}\nlift A mm=60\nmove A to=0,60,60\njoints A 0 0 0 0 90 0\n")
        })
        .collect();
    b.take(&format!("place {bt}"), &cands)?;
    for lead in ["1", "2"] {
        let pin = format!("{bt}.{lead}");
        let Some(net) = nets.iter().find(|n| n.pins.contains(&pin)) else {
            continue;
        };
        let tip = b.w.frame(&format!("{pin}.tip"))?.p;
        // its partners on the board, the nearest first
        let mut partners: Vec<(f64, String)> = net
            .pins
            .iter()
            .filter(|p| placed.iter().any(|id| p.split('.').next() == Some(*id)))
            .filter_map(|p| {
                b.w.frame(&format!("{p}.tip"))
                    .ok()
                    .map(|f| (kin::norm(kin::sub(f.p, tip)), p.clone()))
            })
            .collect();
        partners.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap_or(std::cmp::Ordering::Equal));
        let mut done = false;
        for (_, to) in partners.iter().take(3) {
            let ft = b.foot(to)?;
            b.wires += 1;
            let wid = format!("W{}", b.wires);
            let s = tip[1].signum();
            // up past the board's edge, across high over everything
            // (enameled: it may cross the traces), down beside its pin from
            // a free side, and lapped on
            let edge = s * (b.board_half_y + 1.5);
            let to_p = b.w.frame(&format!("{to}.tip"))?.p;
            let high = b.top + HIGH;
            let mut cands = Vec::new();
            for d in [[0.0, s], [1.0, 0.0], [-1.0, 0.0], [0.0, -s]] {
                let beside = [to_p[0] + 3.0 * d[0], to_p[1] + 3.0 * d[1]];
                let pts = [
                    [tip[0], edge, high],
                    [beside[0], beside[1], high],
                    [beside[0], beside[1], b.top + OVER + 1.0],
                ];
                let path: Vec<String> = pts.iter().map(|q| n3(*q)).collect();
                for lay in [
                    String::new(),
                    format!(" from=0,{},1", crate::command::num(s)),
                ] {
                    cands.push(format!(
                        "wire S5 awg=30 span={pin}.tip+{ft} lap=3.2 path={} enamel=yes\npick A {wid} grasp=middle\ncut S5\nlift A mm=60\nlay A {wid}{lay}\nrelease A {wid}\nlift A mm=60\nmove A to=0,60,60\njoints A 0 0 0 0 90 0\n{}{}stage tilt=0 at=0,0,0\nstage to=0\n",
                        path.join("/"),
                        solder(&format!("{pin}+{wid}.1")),
                        solder(&format!("{to}+{wid}.2"))
                    ));
                }
            }
            if b.take(&format!("battery {pin} to {to}"), &cands).is_ok() {
                done = true;
                break;
            }
            b.wires -= 1;
        }
        if !done {
            b.out
                .notes
                .push(format!("{pin}: no jumper to its net on the board"));
        }
    }
    Ok(())
}

/// The 2D checks of a program built on a plane board (`board` its id, `w`
/// the world it built): each trace -- a bare wire laid with `path=` -- flat
/// at its height over the board, and no two nets' traces closer on the
/// board than a wire's width (crossing, or touching). What is wrong, one a
/// line; nothing when the plane is sound.
///
/// # Errors
///
/// The board or a trace's frame is unknown.
pub fn faults(w: &World, program: &str, board: &str) -> Result<Vec<String>, String> {
    let p = w.part(board).ok_or_else(|| format!("no part {board}"))?;
    let k = p.kind_of()?;
    let top = w.frame(board)?.p[2] + k.body.size.map_or(1.6, |s| s[2]) / 2.0;
    let nets = crate::layout::nets(&w.circuit)?;
    let net_of = |pin: &str| {
        let pin: String = pin.split('.').take(2).collect::<Vec<_>>().join(".");
        nets.iter()
            .find(|n| n.pins.contains(&pin))
            .map(|n| n.name.clone())
    };
    let word = |line: &str, key: &str| {
        line.split_whitespace()
            .find_map(|t| t.strip_prefix(key))
            .map(str::to_string)
    };
    let mut out = Vec::new();
    // each trace: its net and its run on the board, (x, y) a corner
    let mut runs: Vec<(String, String, Vec<[f64; 2]>)> = Vec::new();
    let mut wires = 0;
    for line in program.lines().map(str::trim) {
        if !line.starts_with("wire ") {
            continue;
        }
        wires += 1;
        let (Some(span), Some(path)) = (word(line, "span="), word(line, "path=")) else {
            continue;
        };
        if word(line, "enamel=").as_deref() == Some("yes") {
            continue;
        }
        let name = format!("W{wires}");
        let (fa, fb) = span
            .split_once('+')
            .ok_or_else(|| format!("{name}: span {span}"))?;
        let net = net_of(fa).unwrap_or_default();
        if net_of(fb).unwrap_or_default() != net {
            out.push(format!("{name} joins two nets: {fa} and {fb}"));
        }
        let mut pts = vec![{
            let f = w.frame(fa)?.p;
            [f[0], f[1]]
        }];
        for q in path.split('/') {
            let v: Vec<f64> = q.split(',').filter_map(|x| x.parse().ok()).collect();
            if v.len() != 3 {
                return Err(format!("{name}: a point {q}"));
            }
            if (v[2] - (top + OVER)).abs() > 0.05 {
                out.push(format!(
                    "{name} ({net}) is not flat: a corner {} mm over the board, not {}",
                    crate::command::num(((v[2] - top) * 100.0).round() / 100.0),
                    crate::command::num(OVER)
                ));
            }
            pts.push([v[0], v[1]]);
        }
        let f = w.frame(fb)?.p;
        pts.push([f[0], f[1]]);
        runs.push((name, net, pts));
    }
    // no two nets' runs within a wire's width (AWG 22: 0.64 mm)
    for (i, (na, neta, a)) in runs.iter().enumerate() {
        for (nb, netb, b) in &runs[i + 1..] {
            if neta == netb {
                continue;
            }
            let near = a
                .windows(2)
                .flat_map(|s| b.windows(2).map(move |t| seg_gap(s[0], s[1], t[0], t[1])))
                .fold(f64::INFINITY, f64::min);
            if near < 0.64 {
                out.push(format!(
                    "{na} ({neta}) and {nb} ({netb}) come {} mm apart on the board",
                    crate::command::num((near * 100.0).round() / 100.0)
                ));
            }
        }
    }
    Ok(out)
}

/// The least distance between two segments in the plane (0 when they cross).
fn seg_gap(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> f64 {
    let cross = |o: [f64; 2], p: [f64; 2], q: [f64; 2]| {
        (p[0] - o[0]) * (q[1] - o[1]) - (p[1] - o[1]) * (q[0] - o[0])
    };
    let (d1, d2) = (cross(a, b, c), cross(a, b, d));
    let (d3, d4) = (cross(c, d, a), cross(c, d, b));
    if d1 * d2 < 0.0 && d3 * d4 < 0.0 {
        return 0.0;
    }
    let to = |p: [f64; 2], s: [f64; 2], e: [f64; 2]| {
        let v = [e[0] - s[0], e[1] - s[1]];
        let l = v[0] * v[0] + v[1] * v[1];
        let u = if l < 1e-12 {
            0.0
        } else {
            (((p[0] - s[0]) * v[0] + (p[1] - s[1]) * v[1]) / l).clamp(0.0, 1.0)
        };
        (p[0] - s[0] - u * v[0]).hypot(p[1] - s[1] - u * v[1])
    };
    to(a, c, d)
        .min(to(b, c, d))
        .min(to(c, a, b))
        .min(to(d, a, b))
}
