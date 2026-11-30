//! The planar router (decision C27): shortest trees on a grid, traces at
//! right angles, no net through another's spot or trace.

use xetal_ext_cell::route::{RULES, route};

fn net(name: &str, pins: &[(&str, [f64; 2])]) -> (String, Vec<(String, [f64; 2])>) {
    (
        name.to_string(),
        pins.iter().map(|(p, at)| ((*p).to_string(), *at)).collect(),
    )
}

const BOARD: [f64; 4] = [-20.0, -10.0, 20.0, 10.0];

#[test]
fn a_straight_link_has_no_corners() {
    let r = route(
        BOARD,
        &[net("A", &[("P.1", [-10.16, 0.0]), ("P.2", [10.16, 0.0])])],
        RULES,
    );
    assert!(r.open.is_empty(), "{r:?}");
    assert_eq!(r.links.len(), 1);
    assert!(r.links[0].corners.is_empty(), "{:?}", r.links[0].corners);
}

#[test]
fn a_link_goes_round_another_nets_pin() {
    // B's pin stands on the straight line between A's: A turns round it
    let r = route(
        BOARD,
        &[
            net("A", &[("P.1", [-10.16, 0.0]), ("P.2", [10.16, 0.0])]),
            net("B", &[("Q.1", [0.0, 0.0]), ("Q.2", [0.0, 7.62])]),
        ],
        RULES,
    );
    assert!(r.open.is_empty(), "{r:?}");
    let a = r.links.iter().find(|l| l.net == "A").unwrap();
    assert!(a.corners.len() >= 2, "{a:?}");
    // its corners all clear of Q.1 by its spot and the margin
    for c in &a.corners {
        assert!(c[0].abs() > 1.0 || c[1].abs() > 1.0, "{c:?}");
    }
}

#[test]
fn two_nets_that_must_cross_leave_one_open() {
    // A from the board's left edge to its right, B from its bottom to its
    // top: on one layer the second cannot get through
    let r = route(
        [-10.0, -10.0, 10.0, 10.0],
        &[
            net("A", &[("P.1", [-10.0, 0.0]), ("P.2", [10.0, 0.0])]),
            net("B", &[("Q.1", [0.0, -10.0]), ("Q.2", [0.0, 10.0])]),
        ],
        RULES,
    );
    assert_eq!(r.links.len(), 1, "{r:?}");
    assert_eq!(r.open.len(), 1, "{r:?}");
}

#[test]
fn a_net_of_three_pins_is_two_links() {
    let r = route(
        BOARD,
        &[net(
            "A",
            &[
                ("P.1", [-10.16, -5.08]),
                ("P.2", [0.0, -5.08]),
                ("P.3", [0.0, 5.08]),
            ],
        )],
        RULES,
    );
    assert!(r.open.is_empty(), "{r:?}");
    assert_eq!(r.links.len(), 2);
}

#[test]
fn an_ell_turns_away_from_its_ends_and_runs_true() {
    // one corner, exactly at (x of one pin, y of the other), off the grid
    let a = [10.3, -8.0];
    let b = [-9.1, 6.73];
    let r = route(BOARD, &[net("A", &[("P.1", a), ("P.2", b)])], RULES);
    assert!(r.open.is_empty(), "{r:?}");
    let c = &r.links[0].corners;
    assert_eq!(c.len(), 1, "{c:?}");
    assert!((c[0] == [a[0], b[1]]) || (c[0] == [b[0], a[1]]), "{c:?}");
}

#[test]
fn no_turn_hugs_a_pin_when_there_is_room() {
    // the pins 1 mm apart in x: a turn would come within NEAR of one; the
    // router goes straight or turns well away
    let r = route(
        BOARD,
        &[net("A", &[("P.1", [3.0, -8.0]), ("P.2", [2.0, 4.0])])],
        RULES,
    );
    for c in &r.links[0].corners {
        for p in [[3.0, -8.0], [2.0, 4.0]] {
            let d = (c[0] - p[0]).hypot(c[1] - p[1]);
            assert!(d >= xetal_ext_cell::route::NEAR - 0.7, "{c:?} {d}");
        }
    }
}

#[test]
fn a_net_is_a_chain_more_than_a_star() {
    // four pins round a middle one: no pin gets more than two links
    let r = route(
        BOARD,
        &[net(
            "A",
            &[
                ("M.1", [0.0, 0.0]),
                ("P.1", [-8.0, 0.0]),
                ("P.2", [8.0, 0.0]),
                ("P.3", [0.0, 7.0]),
            ],
        )],
        RULES,
    );
    assert!(r.open.is_empty(), "{r:?}");
    for pin in ["M.1", "P.1", "P.2", "P.3"] {
        let n = r
            .links
            .iter()
            .filter(|l| l.from == pin || l.to == pin)
            .count();
        assert!(n <= 2, "{pin}: {n} links: {r:?}");
    }
}

#[test]
fn no_trace_crosses_a_keepout() {
    use xetal_ext_cell::route::{Keepout, route_around};
    // a wall across the board's middle but a gap at the top: the link goes
    // round through the gap
    let k = Keepout {
        c: [0.0, -2.0],
        u: [1.0, 0.0],
        half: [1.0, 8.5],
    };
    let r = route_around(
        BOARD,
        &[net("A", &[("P.1", [-8.0, 0.0]), ("P.2", [8.0, 0.0])])],
        &[k],
        RULES,
    );
    assert!(r.open.is_empty(), "{r:?}");
    let c = &r.links[0].corners;
    assert!(c.iter().any(|p| p[1] > 6.5), "{c:?}");
}
