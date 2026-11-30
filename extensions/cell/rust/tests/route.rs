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
