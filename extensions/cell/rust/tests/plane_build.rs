//! The 2D blinker built by the plane builder (src/plane.rs) and written to
//! programs/blinker-2d.cell: `just ext cell plane` (a few minutes, in
//! release). Ignored in the ordinary run; tests/plane.rs replays what it
//! wrote.

use xetal_ext_cell::plane::{Place, build};

fn at(id: &str, x: f64, y: f64, yaw: f64) -> Place {
    Place {
        id: id.to_string(),
        at: [x, y],
        yaw,
    }
}

/// Where the blinker's parts stand on the board: the chip in the middle,
/// the timing resistors to its left, R3 and the LED to its right, the
/// capacitors beside.
pub fn places() -> Vec<Place> {
    vec![
        at("U1", 0.0, 0.0, 90.0),
        at("R1", -16.0, -11.0, 0.0),
        at("R2", -16.0, 11.0, 0.0),
        at("R3", 16.0, -11.0, 0.0),
        at("C1", -22.0, 0.0, 0.0),
        at("C2", 12.0, 11.0, 0.0),
        at("D1", 23.0, 2.0, 90.0),
    ]
}

#[test]
#[ignore = "a few minutes: just ext cell plane"]
fn write_the_blinker_in_2d() {
    let b = build("blinker-2d", "B1", &places()).unwrap();
    let traces = b
        .program
        .lines()
        .filter(|l| l.starts_with("wire ") && l.contains("enamel=no"))
        .count();
    let jumpers = b
        .program
        .lines()
        .filter(|l| l.starts_with("wire ") && l.contains("enamel=yes"))
        .count();
    let mut head = String::from(
        "# blinker-2d: the 555 LED blinker built in the 2D mode (decision C27),\n\
         # written by the plane builder (src/plane.rs; just ext cell plane):\n\
         # the bare board in the vise; each part's leads formed and trimmed at\n\
         # the cutter to legs of about 4 mm, the part let go onto the board\n\
         # (the chip last); the nets routed on the board's top (src/route.rs:\n\
         # right-angle traces, none under the chip, none within a millimeter\n\
         # of another net's); each trace bare AWG 22 laid flat between two\n\
         # legs, its ends lapped up them and soldered; a link the plane cannot\n\
         # carry, an enameled jumper over it; the battery snap beside the vise,\n\
         # its leads jumped in over the board's edge.\n",
    );
    head += &format!("# {traces} traces on the plane, {jumpers} jumpers over it.\n");
    let open: Vec<String> = b
        .routed
        .open
        .iter()
        .map(|(n, a, z)| format!("{n} {a}-{z}"))
        .collect();
    if !open.is_empty() {
        head += &format!(
            "# Not routable on this placement (jumpers): {}.\n",
            open.join(", ")
        );
    }
    let dir = env!("CARGO_MANIFEST_DIR");
    std::fs::write(
        format!("{dir}/../programs/blinker-2d.cell"),
        head + &b.program,
    )
    .unwrap();
}
