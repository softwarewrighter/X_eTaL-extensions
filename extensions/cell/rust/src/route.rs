//! A planar router for the 2D mode (decision C27): the board's top as a
//! grid; each net's pins joined by its shortest tree (Prim's, by the
//! Manhattan distance), each link a shortest path on the grid -- a turn
//! costing more than a step, so a trace runs straight and turns at right
//! angles, as a board's do -- through cells no other net has: a pin's
//! spot is its net's; a trace laid, with a margin about it, is closed to
//! the others (and to later links of its own net, but at their ends: two
//! wires on one spot would not lie in the plane). A net's tree is a chain
//! more than a star: a pin's links cost more the more it has. A link with no way
//! through is said, to be made otherwise (a jumper over the plane).

use std::collections::BinaryHeap;

/// A pin on the plane: its name and where its tip stands (x, y).
pub type PinAt = (String, [f64; 2]);

/// A routed link: from a pin to a pin, the corners between (x, y).
#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    /// Its net.
    pub net: String,
    /// One pin.
    pub from: String,
    /// The other.
    pub to: String,
    /// The corners between, in order.
    pub corners: Vec<[f64; 2]>,
}

/// What the router did: the links it routed, those it could not (net,
/// from, to).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Routed {
    /// Routed.
    pub links: Vec<Link>,
    /// Not routed: no way through.
    pub open: Vec<(String, String, String)>,
}

/// The router's settings: the grid's pitch, a pin's spot's radius and a
/// trace's margin (mm).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rules {
    /// Between grid points, mm.
    pub pitch: f64,
    /// About a pin, its net's, mm.
    pub pin: f64,
    /// About a trace, closed to others, mm.
    pub margin: f64,
}

/// An area no trace may cross (under a chip's body, where nothing could
/// lay one): a rectangle, its middle, the unit direction of its first
/// side, and half its sides along that and across.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Keepout {
    /// Its middle, x and y.
    pub c: [f64; 2],
    /// The unit direction of its first side.
    pub u: [f64; 2],
    /// Half its sides: along `u`, across.
    pub half: [f64; 2],
}

impl Keepout {
    /// Whether a point is inside.
    #[must_use]
    pub fn has(&self, p: [f64; 2]) -> bool {
        let d = [p[0] - self.c[0], p[1] - self.c[1]];
        let a = d[0] * self.u[0] + d[1] * self.u[1];
        let b = -d[0] * self.u[1] + d[1] * self.u[0];
        a.abs() <= self.half[0] && b.abs() <= self.half[1]
    }
}

/// For bus wire of about AWG 22 (0.64 mm) on a 0.025 inch grid.
pub const RULES: Rules = Rules {
    pitch: 0.635,
    pin: 1.0,
    margin: 1.0,
};

/// What a pin's link costs more for each link it has, mm.
pub const CROWD: f64 = 12.0;

/// How near a link's end a turn costs much more, mm.
pub const NEAR: f64 = 2.0;

const FREE: i32 = -1;
const CLOSED: i32 = -2;

struct Grid {
    x0: f64,
    y0: f64,
    pitch: f64,
    w: usize,
    h: usize,
    owner: Vec<i32>,
}

impl Grid {
    fn cell(&self, p: [f64; 2]) -> Option<(usize, usize)> {
        let i = ((p[0] - self.x0) / self.pitch).round();
        let j = ((p[1] - self.y0) / self.pitch).round();
        if i < 0.0 || j < 0.0 {
            return None;
        }
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let (i, j) = (i as usize, j as usize);
        (i < self.w && j < self.h).then_some((i, j))
    }
    fn at(&self, i: usize, j: usize) -> [f64; 2] {
        #[allow(clippy::cast_precision_loss)]
        let p = [
            self.x0 + i as f64 * self.pitch,
            self.y0 + j as f64 * self.pitch,
        ];
        p
    }
    /// The cells within `r` mm of a cell.
    fn about(&self, (i, j): (usize, usize), r: f64) -> Vec<(usize, usize)> {
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let k = (r / self.pitch).ceil() as usize;
        let mut out = Vec::new();
        for a in i.saturating_sub(k)..=(i + k).min(self.w - 1) {
            for b in j.saturating_sub(k)..=(j + k).min(self.h - 1) {
                #[allow(clippy::cast_precision_loss)]
                let d = ((a as f64 - i as f64).powi(2) + (b as f64 - j as f64).powi(2)).sqrt()
                    * self.pitch;
                if d <= r + 1e-9 {
                    out.push((a, b));
                }
            }
        }
        out
    }
}

/// The cheapest way from `a` to `b` through cells `net` may use (free,
/// or its own pin spots): a step costs 2, a turn 3 more -- 60 more within
/// `NEAR` mm of either end (a wire's end rises along its leg there and
/// needs a straight run to bend from). The cells in order, or none.
fn shortest(
    g: &Grid,
    net: i32,
    a: (usize, usize),
    b: (usize, usize),
) -> Option<Vec<(usize, usize)>> {
    // states: a cell and the way it was entered (0 to 3; 4 at the start)
    let idx = |(i, j): (usize, usize), d: usize| (j * g.w + i) * 5 + d;
    let mut best = vec![u32::MAX; g.w * g.h * 5];
    let mut from: Vec<usize> = vec![usize::MAX; g.w * g.h * 5];
    let mut heap = BinaryHeap::new();
    best[idx(a, 4)] = 0;
    heap.push(std::cmp::Reverse((0u32, a.0, a.1, 4usize)));
    let steps: [(i64, i64); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    while let Some(std::cmp::Reverse((cost, i, j, d))) = heap.pop() {
        if cost > best[idx((i, j), d)] {
            continue;
        }
        if (i, j) == b {
            // the way back
            let mut out = vec![(i, j)];
            let mut s = idx((i, j), d);
            while from[s] != usize::MAX {
                s = from[s];
                let cell = s / 5;
                out.push((cell % g.w, cell / g.w));
            }
            out.reverse();
            return Some(out);
        }
        for (k, (di, dj)) in steps.iter().enumerate() {
            #[allow(clippy::cast_possible_wrap)]
            let (ni, nj) = (i as i64 + di, j as i64 + dj);
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                clippy::cast_possible_wrap
            )]
            if ni < 0 || nj < 0 || ni >= g.w as i64 || nj >= g.h as i64 {
                continue;
            }
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let n = (ni as usize, nj as usize);
            let o = g.owner[n.1 * g.w + n.0];
            if !(o == FREE || o == net) {
                continue;
            }
            let turn = if d != 4 && d != k {
                #[allow(clippy::cast_precision_loss)]
                let off = |e: (usize, usize)| {
                    (e.0 as f64 - i as f64).hypot(e.1 as f64 - j as f64) * g.pitch
                };
                if off(a) < NEAR || off(b) < NEAR {
                    63
                } else {
                    3
                }
            } else {
                0
            };
            let c = cost + 2 + turn;
            if c < best[idx(n, k)] {
                best[idx(n, k)] = c;
                from[idx(n, k)] = idx((i, j), d);
                heap.push(std::cmp::Reverse((c, n.0, n.1, k)));
            }
        }
    }
    None
}

/// The corners of a path of cells: where it turns (its ends left out).
fn corners(g: &Grid, cells: &[(usize, usize)]) -> Vec<[f64; 2]> {
    let mut out = Vec::new();
    for w in cells.windows(3) {
        #[allow(clippy::cast_possible_wrap)]
        let d1 = (w[1].0 as i64 - w[0].0 as i64, w[1].1 as i64 - w[0].1 as i64);
        #[allow(clippy::cast_possible_wrap)]
        let d2 = (w[2].0 as i64 - w[1].0 as i64, w[2].1 as i64 - w[1].1 as i64);
        if d1 != d2 {
            out.push(g.at(w[1].0, w[1].1));
        }
    }
    out
}

/// Each net's pins (name, and its pins on the plane) routed on the board's
/// top, `bounds` (x0, y0, x1, y1).
#[must_use]
pub fn route(bounds: [f64; 4], nets: &[(String, Vec<PinAt>)], rules: Rules) -> Routed {
    route_around(bounds, nets, &[], rules)
}

/// `route`, no trace crossing the keepouts (a pin's spot inside one is
/// still its net's).
#[must_use]
pub fn route_around(
    bounds: [f64; 4],
    nets: &[(String, Vec<PinAt>)],
    keepouts: &[Keepout],
    rules: Rules,
) -> Routed {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let w = ((bounds[2] - bounds[0]) / rules.pitch).floor() as usize + 1;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let h = ((bounds[3] - bounds[1]) / rules.pitch).floor() as usize + 1;
    let mut g = Grid {
        x0: bounds[0],
        y0: bounds[1],
        pitch: rules.pitch,
        w,
        h,
        owner: vec![FREE; w * h],
    };
    for j in 0..h {
        for i in 0..w {
            let p = g.at(i, j);
            if keepouts.iter().any(|k| k.has(p)) {
                g.owner[j * w + i] = CLOSED;
            }
        }
    }
    // every pin's spot, its net's (where two nets' spots meet, closed)
    for (n, (_, pins)) in nets.iter().enumerate() {
        for (_, p) in pins {
            if let Some(c) = g.cell(*p) {
                for (a, b) in g.about(c, rules.pin) {
                    #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
                    let me = n as i32;
                    // a keepout yields to a pin's spot; two nets' spots
                    // meeting close it
                    let at = g.at(a, b);
                    let theirs = nets.iter().enumerate().any(|(m, (_, ps))| {
                        m != n
                            && ps
                                .iter()
                                .any(|(_, q)| (q[0] - at[0]).hypot(q[1] - at[1]) <= rules.pin)
                    });
                    g.owner[b * w + a] = if theirs { CLOSED } else { me };
                }
            }
        }
    }
    let mut out = Routed::default();
    // each net's links, its shortest tree's; every net's links shortest first
    let mut links: Vec<(f64, usize, usize, usize)> = Vec::new();
    for (n, (_, pins)) in nets.iter().enumerate() {
        let d = |a: usize, b: usize| {
            (pins[a].1[0] - pins[b].1[0]).abs() + (pins[a].1[1] - pins[b].1[1]).abs()
        };
        let mut inside = vec![false; pins.len()];
        if pins.is_empty() {
            continue;
        }
        inside[0] = true;
        // a pin that has a link already costs more (`CROWD` mm a link):
        // its leg has room for a lap or two, not a star of them -- a chain
        let mut degree = vec![0u8; pins.len()];
        for _ in 1..pins.len() {
            let mut pick = None;
            for a in (0..pins.len()).filter(|a| inside[*a]) {
                for b in (0..pins.len()).filter(|b| !inside[*b]) {
                    let x = d(a, b) + CROWD * f64::from(degree[a]);
                    if pick.is_none_or(|(y, _, _)| x < y) {
                        pick = Some((x, a, b));
                    }
                }
            }
            if let Some((_, a, b)) = pick {
                inside[b] = true;
                degree[a] += 1;
                degree[b] += 1;
                links.push((d(a, b), n, a, b));
            }
        }
    }
    links.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap_or(std::cmp::Ordering::Equal));
    for (_, n, a, b) in links {
        let (name, pins) = &nets[n];
        #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
        let me = n as i32;
        let ends = (g.cell(pins[a].1), g.cell(pins[b].1));
        let path = match ends {
            (Some(ca), Some(cb)) => shortest(&g, me, ca, cb),
            _ => None,
        };
        let Some(path) = path else {
            out.open
                .push((name.clone(), pins[a].0.clone(), pins[b].0.clone()));
            continue;
        };
        // the trace and its margin closed to the others; its own cells
        // (but its ends' spots) closed to its own net's later links too
        for &(i, j) in &path {
            for (x, y) in g.about((i, j), rules.margin) {
                let o = &mut g.owner[y * w + x];
                if *o != me {
                    *o = CLOSED;
                }
            }
        }
        for &(i, j) in &path[1..path.len().saturating_sub(1)] {
            let inside_a = g.cell(pins[a].1).is_some_and(|c| {
                (c.0 as f64 - i as f64).hypot(c.1 as f64 - j as f64) * rules.pitch <= rules.pin
            });
            let inside_b = g.cell(pins[b].1).is_some_and(|c| {
                (c.0 as f64 - i as f64).hypot(c.1 as f64 - j as f64) * rules.pitch <= rules.pin
            });
            if !inside_a && !inside_b {
                g.owner[j * w + i] = CLOSED;
            }
        }
        // the first and last runs true to their pins (the grid is a
        // little off them): the corner next to each end on its line
        let mut cs = corners(&g, &path);
        if let (Some(first), Some(last)) = (path.get(1), path.get(path.len().wrapping_sub(2))) {
            let along_x = |p: (usize, usize), q: (usize, usize)| p.1 == q.1;
            if !cs.is_empty() {
                let n = cs.len();
                if along_x(path[0], *first) {
                    cs[0][1] = pins[a].1[1];
                } else {
                    cs[0][0] = pins[a].1[0];
                }
                if along_x(*last, path[path.len() - 1]) {
                    cs[n - 1][1] = pins[b].1[1];
                } else {
                    cs[n - 1][0] = pins[b].1[0];
                }
            }
        }
        out.links.push(Link {
            net: name.clone(),
            from: pins[a].0.clone(),
            to: pins[b].0.clone(),
            corners: cs,
        });
    }
    out
}
