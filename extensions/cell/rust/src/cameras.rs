//! The cell's cameras (decision C25, step 38; the user: "more than one
//! camera at different angles that the MCP can switch to ... processing
//! of stereo cameras to judge distance and ensure two leads are near each
//! other in each dimension"). Each a pinhole (cameras.toml): where a point
//! falls in its picture, and whether something in the cell hides it.
//! `measure A B stereo=NAME` finds two points in both lenses of a stereo
//! pair, the pixels rounded and a little noise added as a sensor's,
//! triangulates each back into the cell, and gives the gap between them
//! along x, y and z with what the geometry allows it to be wrong by: a
//! longer baseline and a nearer point measure depth better.

use crate::kin::{self, V3};
use crate::world::{Halt, World};
use serde::Deserialize;

const DATA: &str = include_str!("../../cameras.toml");

/// A camera as the data gives it.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Spec {
    /// Its name.
    pub name: String,
    /// Its lens, mm.
    pub eye: V3,
    /// What it looks at, mm.
    pub at: V3,
    /// Its field across, degrees.
    pub fov: f64,
    /// Its picture, pixels.
    pub width: u32,
    /// See `width`.
    pub height: u32,
    /// Its sensor's noise, pixels (one standard deviation).
    pub noise: f64,
}

/// A stereo pair as the data gives it.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Pair {
    /// Its name.
    pub name: String,
    /// Between its lenses, mm.
    pub center: V3,
    /// What it looks at, mm.
    pub at: V3,
    /// Between its lenses, mm.
    pub baseline: f64,
    /// Each lens's field across, degrees.
    pub fov: f64,
    /// Each lens's picture, pixels.
    pub width: u32,
    /// See `width`.
    pub height: u32,
    /// Each lens's sensor noise, pixels.
    pub noise: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    camera: Vec<Spec>,
    stereo: Vec<Pair>,
}

/// The cameras and stereo pairs.
///
/// # Errors
///
/// The data is wrong (a test reads it).
pub fn data() -> Result<(Vec<Spec>, Vec<Pair>), String> {
    let f: File = toml::from_str(DATA).map_err(|e| format!("cameras.toml: {e}"))?;
    Ok((f.camera, f.stereo))
}

/// A pinhole camera where it stands: its lens, its axes (right, up,
/// forward, the cell's frame) and its focal length in pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct Cam {
    /// Its name.
    pub name: String,
    /// Its lens.
    pub eye: V3,
    /// To the picture's right.
    pub right: V3,
    /// To the picture's top.
    pub up: V3,
    /// The way it looks.
    pub forward: V3,
    /// Its focal length, pixels.
    pub f: f64,
    /// Its picture, pixels.
    pub size: (f64, f64),
    /// Its sensor's noise, pixels.
    pub noise: f64,
}

fn unit(v: V3) -> V3 {
    kin::scale(v, 1.0 / kin::norm(v).max(1e-12))
}

fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

impl Cam {
    /// A camera at `eye` looking at `at`, the picture's top toward +z
    /// (toward +y when it looks straight down or up).
    #[must_use]
    pub fn new(name: &str, eye: V3, at: V3, fov: f64, size: (f64, f64), noise: f64) -> Self {
        let forward = unit(kin::sub(at, eye));
        let mut right = cross(forward, [0.0, 0.0, 1.0]);
        if kin::norm(right) < 1e-6 {
            right = cross(forward, [0.0, 1.0, 0.0]);
        }
        let right = unit(right);
        let up = cross(right, forward);
        let f = size.0 / 2.0 / (fov.to_radians() / 2.0).tan();
        Self {
            name: name.to_string(),
            eye,
            right,
            up,
            forward,
            f,
            size,
            noise,
        }
    }

    /// Where a point falls in the picture (pixels from its top left), if
    /// in front of the lens.
    #[must_use]
    pub fn project(&self, p: V3) -> Option<(f64, f64)> {
        let d = kin::sub(p, self.eye);
        let z = kin::dot(d, self.forward);
        if z <= 1e-6 {
            return None;
        }
        let u = self.size.0 / 2.0 + self.f * kin::dot(d, self.right) / z;
        let v = self.size.1 / 2.0 - self.f * kin::dot(d, self.up) / z;
        Some((u, v))
    }

    /// In the picture.
    #[must_use]
    pub fn sees(&self, px: (f64, f64)) -> bool {
        px.0 >= 0.0 && px.0 < self.size.0 && px.1 >= 0.0 && px.1 < self.size.1
    }

    /// The ray from the lens through a pixel: its direction, unit.
    #[must_use]
    pub fn ray(&self, px: (f64, f64)) -> V3 {
        let x = (px.0 - self.size.0 / 2.0) / self.f;
        let y = (self.size.1 / 2.0 - px.1) / self.f;
        unit(kin::add(
            self.forward,
            kin::add(kin::scale(self.right, x), kin::scale(self.up, y)),
        ))
    }
}

/// A stereo pair's two lenses, left then right: side by side `baseline`
/// apart, both looking the way the pair does.
#[must_use]
pub fn lenses(p: &Pair) -> (Cam, Cam) {
    let mid = Cam::new(
        &p.name,
        p.center,
        p.at,
        p.fov,
        (f64::from(p.width), f64::from(p.height)),
        p.noise,
    );
    let half = kin::scale(mid.right, p.baseline / 2.0);
    let mut l = mid.clone();
    l.name = format!("{} left", p.name);
    l.eye = kin::sub(p.center, half);
    let mut r = mid;
    r.name = format!("{} right", p.name);
    r.eye = kin::add(p.center, half);
    (l, r)
}

/// The point nearest two rays (a lens, a direction): halfway between
/// where they pass closest.
#[must_use]
pub fn nearest(a: V3, da: V3, b: V3, db: V3) -> V3 {
    let w = kin::sub(a, b);
    let (aa, ab, bb) = (kin::dot(da, da), kin::dot(da, db), kin::dot(db, db));
    let (aw, bw) = (kin::dot(da, w), kin::dot(db, w));
    let den = (aa * bb - ab * ab).max(1e-12);
    let s = (ab * bw - bb * aw) / den;
    let t = (aa * bw - ab * aw) / den;
    let pa = kin::add(a, kin::scale(da, s));
    let pb = kin::add(b, kin::scale(db, t));
    kin::scale(kin::add(pa, pb), 0.5)
}

/// A deterministic number in -1..1 from a text (a sensor's noise, the
/// same every run).
fn jitter(key: &str) -> f64 {
    let mut h: u64 = 1_469_598_103_934_665_603;
    for b in key.bytes() {
        h = (h ^ u64::from(b)).wrapping_mul(1_099_511_628_211);
    }
    #[allow(clippy::cast_precision_loss)]
    let x = (h % 20_001) as f64 / 10_000.0 - 1.0;
    x
}

/// A point as a lens's sensor gives it: its pixel, noise added (a
/// standard deviation of `noise`), rounded to a whole pixel.
#[must_use]
pub fn sensed(cam: &Cam, p: V3, key: &str) -> Option<(f64, f64)> {
    let (u, v) = cam.project(p)?;
    let n = cam.noise * 1.7;
    let u = (u + n * jitter(&format!("{key} u {}", cam.name))).round();
    let v = (v + n * jitter(&format!("{key} v {}", cam.name))).round();
    Some((u, v))
}

/// A pin in a camera's picture.
#[derive(Clone, Debug, PartialEq)]
pub struct InView {
    /// The pin (R1.2).
    pub pin: String,
    /// Its tip's pixel, from the picture's top left.
    pub px: (f64, f64),
    /// What hides it from the lens, if something does.
    pub hidden: Option<String>,
}

/// A stereo measurement of a point: where it is, and how far each axis
/// (x, y, z of the cell) may be wrong.
#[derive(Clone, Debug, PartialEq)]
pub struct Seen {
    /// Where, mm.
    pub at: V3,
    /// Each axis's error bound, mm.
    pub err: V3,
}

/// A point through a stereo pair: both pixels, triangulated, with the
/// error the pair's geometry allows (half a pixel of rounding and two
/// standard deviations of noise: laterally z/f of it, in depth z^2/(f B)
/// of it twice over).
#[must_use]
pub fn triangulate(l: &Cam, r: &Cam, pl: (f64, f64), pr: (f64, f64), baseline: f64) -> Seen {
    let at = nearest(l.eye, l.ray(pl), r.eye, r.ray(pr));
    let z = kin::dot(kin::sub(at, l.eye), l.forward).max(1.0);
    let du = 0.5 + 2.0 * l.noise;
    let lateral = z / l.f * du;
    let depth = z * z / (l.f * baseline) * du * std::f64::consts::SQRT_2;
    // the camera's axes' errors along the cell's
    let err = std::array::from_fn(|k| {
        (lateral * l.right[k]).abs() + (lateral * l.up[k]).abs() + (depth * l.forward[k]).abs()
    });
    Seen { at, err }
}

impl World {
    /// Every camera now: the data's, and the microscope where it points.
    ///
    /// # Errors
    ///
    /// The data is wrong.
    pub fn cameras(&self) -> Result<Vec<Cam>, String> {
        let (specs, _) = data()?;
        let mut out: Vec<Cam> = specs
            .iter()
            .map(|c| {
                Cam::new(
                    &c.name,
                    c.eye,
                    c.at,
                    c.fov,
                    (f64::from(c.width), f64::from(c.height)),
                    c.noise,
                )
            })
            .collect();
        let e = crate::scope::eye(self.scope.pan, self.scope.tilt);
        let target = self.scope_target();
        let dist = kin::norm(kin::sub(target, e.p));
        let fov = crate::scope::view_angle(self.scope.zoom, dist);
        let look = kin::add(e.p, kin::mv(&e.r, [0.0, 0.0, dist.max(1.0)]));
        out.push(Cam::new("scope", e.p, look, fov, (1280.0, 960.0), 0.3));
        Ok(out)
    }

    /// What hides a point from a lens: the first solid on the line between
    /// them (its own part's lead at the end left out), or nothing.
    #[must_use]
    pub fn hides(&self, cam: &Cam, p: V3, own: &str) -> Option<String> {
        let rig = crate::rig::Rig::arm().ok()?;
        let groups = self.others(usize::MAX, &rig);
        let own = format!("{own} ");
        crate::collide::sight(&groups, cam.eye, p, 0.4, &|label: &str| {
            label.starts_with(&own)
        })
    }

    /// Each pin a camera can see: its pixel, and what hides it if
    /// something does (a pin out of the picture is left out).
    ///
    /// # Errors
    ///
    /// No such camera.
    pub fn view_of(&self, name: &str) -> Result<Vec<InView>, String> {
        let cams = self.cameras()?;
        let cam = cams.iter().find(|c| c.name == name).ok_or_else(|| {
            format!(
                "no camera {name}: {}",
                cams.iter()
                    .map(|c| c.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;
        let mut out = Vec::new();
        for p in self.parts.iter().filter(|p| !p.lost && !p.is_tool()) {
            let Ok(k) = p.kind_of() else { continue };
            for pin in &k.pins {
                let id = format!("{}.{}", p.id, pin.name);
                let Ok(f) = self.frame(&format!("{id}.tip")) else {
                    continue;
                };
                if let Some(px) = cam.project(f.p) {
                    if cam.sees(px) {
                        let hidden = self.hides(cam, f.p, &id);
                        out.push(InView {
                            pin: id,
                            px,
                            hidden,
                        });
                    }
                }
            }
        }
        Ok(out)
    }

    /// `measure A B stereo=NAME [mode=oracle]`: two points through a stereo
    /// pair, triangulated, the gap between them along each axis with its
    /// error bound (the true gap beside it in oracle mode).
    pub(crate) fn measure(
        &mut self,
        a: &str,
        b: &str,
        pair: &str,
        oracle: bool,
        events: &mut Vec<String>,
    ) -> Result<(), Halt> {
        let (_, pairs) = data().map_err(Halt::Refused)?;
        let p = pairs
            .iter()
            .find(|x| x.name == pair)
            .ok_or_else(|| Halt::Refused(format!("no stereo pair {pair}")))?;
        let (l, r) = lenses(p);
        let mut seen = Vec::new();
        for name in [a, b] {
            let at = self.frame(name).map_err(Halt::Refused)?.p;
            let own = name.splitn(3, '.').take(2).collect::<Vec<_>>().join(".");
            let mut px = Vec::new();
            for cam in [&l, &r] {
                let s = sensed(cam, at, name)
                    .filter(|s| cam.sees(*s))
                    .ok_or_else(|| {
                        Halt::Refused(format!("{name} is out of {}'s picture", cam.name))
                    })?;
                if let Some(what) = self.hides(cam, at, &own) {
                    return Err(Halt::Refused(format!(
                        "{name} is hidden from {} by {what}",
                        cam.name
                    )));
                }
                px.push(s);
            }
            seen.push((triangulate(&l, &r, px[0], px[1], p.baseline), at));
        }
        let gap: V3 = std::array::from_fn(|k| seen[1].0.at[k] - seen[0].0.at[k]);
        let err: V3 = std::array::from_fn(|k| seen[0].0.err[k] + seen[1].0.err[k]);
        let axes = ["x", "y", "z"];
        let parts: Vec<String> = (0..3)
            .map(|k| format!("{} {:.2} +- {:.2}", axes[k], gap[k], err[k]))
            .collect();
        let mut said = format!("{a} to {b} by {pair}: {} mm", parts.join(", "));
        if oracle {
            let truth: V3 = std::array::from_fn(|k| seen[1].1[k] - seen[0].1[k]);
            said += &format!(
                " (true: x {:.2}, y {:.2}, z {:.2})",
                truth[0], truth[1], truth[2]
            );
        }
        events.push(said);
        self.advance(0.2, None);
        Ok(())
    }
}
