//! The cell's cameras (decision C25): pinholes that say where a point
//! falls in their picture and what hides it; a stereo pair that finds a
//! point in both lenses and triangulates it, with an error bound the
//! geometry gives -- worse with distance, better with a longer baseline.

use xetal_ext_cell::cameras::{self, Cam, lenses, nearest, sensed, triangulate};
use xetal_ext_cell::command::{parse_line, parse_program};
use xetal_ext_cell::kin;
use xetal_ext_cell::world::World;

#[test]
fn the_data_reads_and_a_camera_projects() {
    let (cams, pairs) = cameras::data().unwrap();
    let names: Vec<&str> = cams.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, ["front", "side", "top", "vise"]);
    assert_eq!(pairs[0].name, "stereo");
    // what it looks at falls in the middle of its picture
    let c = Cam::new(
        "c",
        [0.0, -400.0, 0.0],
        [0.0, 0.0, 0.0],
        40.0,
        (1280.0, 720.0),
        0.0,
    );
    let (u, v) = c.project([0.0, 0.0, 0.0]).unwrap();
    assert!((u - 640.0).abs() < 1e-9 && (v - 360.0).abs() < 1e-9);
    // up is up, right is right; behind the lens, nothing
    let (_, v) = c.project([0.0, 0.0, 10.0]).unwrap();
    assert!(v < 360.0);
    let (u, _) = c.project([10.0, 0.0, 0.0]).unwrap();
    assert!(u > 640.0);
    assert!(c.project([0.0, -500.0, 0.0]).is_none());
    // a ray through a pixel goes back through the point
    let p = [12.0, 30.0, -7.0];
    let d = c.ray(c.project(p).unwrap());
    let back = nearest(c.eye, d, p, [0.0, 0.0, 1.0]);
    assert!(kin::norm(kin::sub(back, p)) < 1e-6, "{back:?}");
}

#[test]
fn a_stereo_pair_triangulates_within_its_bound() {
    let (_, pairs) = cameras::data().unwrap();
    let (l, r) = lenses(&pairs[0]);
    for p in [[0.0, 0.0, -20.0], [8.0, -5.0, -15.0], [-12.0, 10.0, -25.0]] {
        // exact pixels: the point itself
        let s = triangulate(
            &l,
            &r,
            l.project(p).unwrap(),
            r.project(p).unwrap(),
            pairs[0].baseline,
        );
        assert!(kin::norm(kin::sub(s.at, p)) < 1e-6, "{s:?}");
        // as a sensor gives them (rounded, noise): within the bound
        let s = triangulate(
            &l,
            &r,
            sensed(&l, p, "t").unwrap(),
            sensed(&r, p, "t").unwrap(),
            pairs[0].baseline,
        );
        for k in 0..3 {
            assert!(
                (s.at[k] - p[k]).abs() <= s.err[k],
                "axis {k}: {:?} vs {p:?}, bound {:?}",
                s.at,
                s.err
            );
        }
    }
}

#[test]
fn depth_is_worse_far_away_and_better_with_a_longer_baseline() {
    let pair = |center: [f64; 3], baseline: f64| cameras::Pair {
        name: "p".into(),
        center,
        at: [0.0, 0.0, 0.0],
        baseline,
        fov: 30.0,
        width: 1280,
        height: 960,
        noise: 0.3,
    };
    let err = |p: &cameras::Pair| {
        let (l, r) = lenses(p);
        let at = [0.0, 0.0, 0.0];
        triangulate(
            &l,
            &r,
            l.project(at).unwrap(),
            r.project(at).unwrap(),
            p.baseline,
        )
        .err[1]
    };
    // looking along y: depth is y; twice as far, four times the error
    let near = err(&pair([0.0, -100.0, 0.0], 40.0));
    let far = err(&pair([0.0, -200.0, 0.0], 40.0));
    assert!((far / near - 4.0).abs() < 0.05, "{near} {far}");
    // twice the baseline, half the error
    let wide = err(&pair([0.0, -100.0, 0.0], 80.0));
    assert!((near / wide - 2.0).abs() < 0.05, "{near} {wide}");
}

#[test]
fn measure_gives_a_gap_along_each_axis_and_refuses_what_it_cannot_see() {
    let mut w = World::default();
    for o in w.apply_all(&parse_program(include_str!("../../programs/lap.cell")).unwrap()) {
        assert!(o.ok, "{o:?}");
    }
    // the chip's legs, two apart: each axis within its bound of the truth
    let o = w.apply(&parse_line("measure U1.3.tip U1.5.tip mode=oracle").unwrap());
    assert!(o.ok, "{o:?}");
    let said = &o.events[0];
    // "... by stereo: x G +- E, y G +- E, z G +- E mm (true: x T, y T, z T)"
    let (got, truth) = said.split_once(" mm (true: ").unwrap();
    let got = got.split_once("stereo: ").unwrap().1;
    let nums = |t: &str| -> Vec<f64> {
        t.split([' ', ',', ')'])
            .filter_map(|x| x.parse::<f64>().ok())
            .collect()
    };
    let g = nums(got);
    let t = nums(truth);
    assert_eq!((g.len(), t.len()), (6, 3), "{said}");
    for k in 0..3 {
        let (gap, bound) = (g[2 * k], g[2 * k + 1]);
        assert!((gap - t[k]).abs() <= bound, "axis {k}: {said}");
    }
    // seen from under the turntable, the stage hides the chip's legs
    let below = Cam::new(
        "below",
        [0.0, 0.0, -300.0],
        [0.0, 0.0, 0.0],
        40.0,
        (1280.0, 720.0),
        0.0,
    );
    let leg = w.frame("U1.3.tip").unwrap().p;
    let what = w.hides(&below, leg, "U1.3");
    assert!(what.is_some(), "{what:?}");
    assert!(
        w.hides(&lenses(&cameras::data().unwrap().1[0]).0, leg, "U1.3")
            .is_none()
    );
    // a pin out of the pair's picture (in the tray): refused, said so
    let (_, pairs) = cameras::data().unwrap();
    let (l, _) = lenses(&pairs[0]);
    let far = w
        .parts
        .iter()
        .filter(|p| !p.is_tool() && !p.lost)
        .flat_map(|p| {
            p.kind_of()
                .map(|k| {
                    k.pins
                        .iter()
                        .map(|x| format!("{}.{}", p.id, x.name))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        })
        .find(|id| {
            w.frame(&format!("{id}.tip"))
                .is_ok_and(|f| !l.project(f.p).is_some_and(|px| l.sees(px)))
        })
        .expect("a pin out of the stereo pair's picture");
    let o = w.apply(&parse_line(&format!("measure {far}.tip U1.5.tip")).unwrap());
    assert!(
        !o.ok
            && o.refused
                .as_deref()
                .unwrap_or("")
                .contains("is out of stereo"),
        "{o:?}"
    );
    // the front camera's view: the chip's pins in its picture
    let seen = w.view_of("front").unwrap();
    assert!(
        seen.iter().any(|v| v.pin == "U1.3"),
        "{:?}",
        seen.iter().map(|v| &v.pin).collect::<Vec<_>>()
    );
    assert!(
        w.view_of("nowhere")
            .unwrap_err()
            .starts_with("no camera nowhere")
    );
}
