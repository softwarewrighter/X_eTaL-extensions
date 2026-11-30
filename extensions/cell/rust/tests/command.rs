//! The command table: text and JSON parse to the same commands, the
//! canonical text round-trips, every limit is checked, and the docs and
//! schemas are made from the table.

use xetal_ext_cell::command::{
    self, COMMANDS, Command, Value, parse_json, parse_line, parse_program,
};

fn round_trip(line: &str) -> Command {
    let c = parse_line(line).unwrap();
    assert_eq!(parse_line(&c.to_text()).unwrap(), c, "text: {line}");
    assert_eq!(parse_json(&c.to_json()).unwrap(), c, "json: {line}");
    c
}

#[test]
fn the_design_examples_parse() {
    let program = "
reset circuit=blinker                      # trays filled, arms home
tool A tweezers
pick A U1 grasp=ends
place A U1 at=0,0,0 rpy=180,0,0
pick A R1 grasp=body
align A R1.1.tip to=U1.3.tip gap=0.1
tool A clip
clip A on=U1.3 at=2
tool A iron temp=350
touch S1 at=U1.3+R1.1 dwell=1.5
flux S1 at=U1.3+R1.1
desolder S1 at=U1.3+R1.1
feed S1 mm=1.2 rate=2
lift A
wait until=U1.3+R1.1 below=150
release A R1
scope zoom=40 aim=U1.3+R1.1 ; snap
inspect U1.3+R1.1
joints A 0 -90 90 0 45 0
move A to=10,20,30 rpy=0,90,0 speed=50
grip A close force=0.5
stage turn=90
vise close
weld S3 at=Q1.1+R2.2 energy=2 risky=allow
wire S5 awg=26 mm=40
cut S5
probe U1.3 R1.2
measure U1.3.tip R1.2.tip stereo=stereo mode=oracle
power on s=3
volts at=U1.3 ref=U1.1 t=1.5
osc ch=1 at=U1.3
gen at=U1.2 wave=sine freq=50 amp=2 offset=4.5
gen off
rewind t=12.5
back S1 mm=20
stage tilt=-30 at=0,10,40
present U1.3.tip at=S1 turn=45
touch S1 at=U1.3+R1.1 dwell=2
pinch P1 on=R1.1 at=6
unpinch P1
bend P2 on=R1.2 at=3 angle=90 toward=0,0,-1
trim S4 on=R1.2 at=8
insert A on=R1.2 at=3 roll=90
form angle=90 radius=1
shear A on=R1.2 at=8
identify R1 mode=sensed zoom=6
test R1
verify R1
sleeve S6 on=R1.1 from=15 to=27 size=1.0 color=red
shrink S6 on=R1.1 dwell=3
bring A R1.1 to=U1.3.tip along=1,0,0 gap=0.1
check
stage to=0 tilt=0
park P1
wire S5 awg=30 span=U1.4.tip+U1.8.tip enamel=yes
wire S5 awg=30 span=U1.1.tip+U1.8.tip via=6,-8,-19 via2=-6,-8,-19
lay A W1 from=0,0,1
wire S5 awg=30 span=U1.4.tip+U1.5.tip wrap=1.75
wrap A on=W1.1 around=U1.4 turns=1.75
snip A on=W1.1
";
    let p = parse_program(program).unwrap();
    assert_eq!(p.len(), 61);
    for c in &p {
        round_trip(&c.to_text());
    }
    assert_eq!(p[3].to_text(), "place A U1 at=0,0,0 rpy=180,0,0");
    assert_eq!(
        p[19].get("angles"),
        Some(&Value::Numbers(vec![0.0, -90.0, 90.0, 0.0, 45.0, 0.0]))
    );
    assert_eq!(p[19].to_text(), "joints A 0 -90 90 0 45 0");
}

#[test]
fn every_command_has_an_example() {
    // the examples above cover the whole table
    let covered = [
        "reset", "tool", "joints", "move", "lift", "back", "grip", "pick", "place", "align",
        "release", "clip", "touch", "flux", "desolder", "feed", "weld", "wire", "cut", "stage",
        "present", "pinch", "unpinch", "park", "bend", "sleeve", "shrink", "trim", "bring", "lay",
        "wrap", "snip", "insert", "form", "shear", "vise", "wait", "scope", "snap", "inspect",
        "test", "verify", "check", "identify", "probe", "measure", "power", "volts", "osc", "gen",
        "rewind",
    ];
    let ops: Vec<&str> = COMMANDS.iter().map(|s| s.op).collect();
    assert_eq!(ops, covered);
}

#[test]
fn canonical_text_orders_and_shortens() {
    let c = round_trip("move  A speed=50.0 to=10,0.50,-0 dry=1");
    assert_eq!(c.to_text(), "move A to=10,0.5,0 speed=50 dry=1");
    assert!(c.dry);
    assert_eq!(
        c.to_json(),
        serde_json::json!({"op": "move", "arm": "A", "to": [10.0, 0.5, -0.0], "speed": 50.0, "dry": true})
    );
    let w = round_trip("wire S5 mm=40 awg=26");
    assert_eq!(w.to_json()["awg"], serde_json::json!(26));
}

#[test]
fn json_is_the_same_command() {
    let j = serde_json::json!({"op": "align", "arm": "A", "frame": "R1.1.tip", "to": "U1.3.tip", "gap": 0.1});
    assert_eq!(
        parse_json(&j).unwrap(),
        parse_line("align A R1.1.tip to=U1.3.tip gap=0.1").unwrap()
    );
    let p = parse_program("{\"op\": \"vise\", \"action\": \"close\"}\nvise close").unwrap();
    assert_eq!(p[0], p[1]);
}

#[test]
fn wrong_commands_say_what_is_wrong() {
    let says = |line: &str, msg: &str| {
        let e = parse_line(line).unwrap_err();
        assert!(e.contains(msg), "{line}: {e}");
    };
    says("fly A", "no command fly");
    says("tool E iron", "no arm E (arms: A)");
    says("tool A hammer", "no tool hammer");
    says("tool A iron temp=900", "temp: 900 is outside 150 to 450 C");
    says("tool A", "tool: tool is required");
    says("move A", "move: to is required");
    says("move A to=1,2", "is not three numbers");
    says(
        "move A to=1,2,3 color=red",
        "no argument color= (to= rpy= speed=)",
    );
    says("move A to=1,2,3 to=1,2,3", "to= given twice");
    says("joints A 1 2 3", "six angles needed, 3 given");
    says("lift A B", "too many words: B");
    says("pick A u1 grasp=ends", "u1 is not a part id");
    says("clip A on=U1 at=2", "U1 is not a pin");
    says("touch S1 at=U1.3", "is not a joint");
    says("touch S1 at=U1.3+U1.3", "is not a joint");
    says("wire S5 awg=27.5 mm=3", "not a whole number from 22 to 40");
    says("vise close dry=yes", "dry: yes is not 0 or 1");
    says("stage turn=nan", "not a finite number");
    let j = parse_json(&serde_json::json!({"op": "lift", "arm": "A", "height": 3})).unwrap_err();
    assert!(j.contains("no argument height"), "{j}");
    let e = parse_program("vise close\n\nlift Z").unwrap_err();
    assert!(e.starts_with("line 3: lift: arm: no arm Z"), "{e}");
}

#[test]
fn docs_and_schemas_come_from_the_table() {
    let md = command::markdown();
    assert_eq!(md.lines().count(), COMMANDS.len() + 2);
    assert!(md.contains("| `move ARM to=X,Y,Z [rpy=R,P,Y] [speed=MM/S]` | arm |"));
    assert!(md.contains("| `grip ARM open\\|close [force=N]` | tweezers |"));
    let page = include_str!("../../docs/README.md");
    assert!(
        page.contains(&md),
        "docs/README.md's command table is not the table's: paste command::markdown()"
    );
    let list = command::list();
    assert_eq!(list.lines().count(), COMMANDS.len());
    let schemas = command::schemas();
    let move_ = &schemas[3];
    assert_eq!(move_["properties"]["op"]["const"], "move");
    assert_eq!(move_["required"], serde_json::json!(["op", "arm", "to"]));
    assert_eq!(move_["properties"]["speed"]["maximum"], 500.0);
    assert_eq!(
        move_["properties"]["to"]["description"],
        "the tool point, in the cell's frame (mm)"
    );
    assert_eq!(move_["additionalProperties"], false);
}

/// Prints the command table, for docs/README.md:
/// `cargo test -p xetal-ext-cell --test command print_markdown -- --ignored --nocapture`.
#[test]
#[ignore]
fn print_markdown() {
    print!("{}", command::markdown());
}
