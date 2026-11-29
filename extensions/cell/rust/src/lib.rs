//! cell: a robot assembly cell, simulated -- arms, tools and parts that
//! build circuits in free air (docs/cell-design.md).
//!
//! The simulator (`world`, `command`, `parts`, `rig`, `kin`, `motion`)
//! has no threads, files or
//! clocks, so this crate is the extension, the MCP server's engine and,
//! compiled to WebAssembly, the live page's. The functions below are the
//! extension's: what the facade `lib/Cell.xtl` calls.

pub mod bender;
pub mod check;
pub mod collide;
pub mod command;
pub mod heat;
pub mod identify;
pub mod kin;
pub mod layout;
pub mod leads;
pub mod marks;
pub mod model;
pub mod motion;
pub mod parts;
pub mod pincers;
pub mod rig;
pub mod scene;
pub mod scope;
pub mod sleeve;
pub mod solder;
pub mod stations;
pub mod tester;
mod thermal;
pub mod weld;
pub mod wire;
pub mod world;
pub mod wrap;

use xetal_ext_sdk::{OwnedError, Value, text};

/// The extension's name and version, as text.
#[allow(clippy::unnecessary_wraps)] // every handler has the SDK's type
fn about(_: &[Value]) -> Result<Value, OwnedError> {
    Ok(Value::Text(format!("cell {}", env!("CARGO_PKG_VERSION"))))
}

/// The parts library, one line a kind.
fn parts(_: &[Value]) -> Result<Value, OwnedError> {
    let lib = parts::library().map_err(OwnedError::failure)?;
    Ok(Value::Text(lib.iter().map(|k| k.line() + "\n").collect()))
}

/// One part kind, pins worked out, as JSON.
fn part(args: &[Value]) -> Result<Value, OwnedError> {
    let kind = parts::kind(text(&args[0])?.trim()).map_err(OwnedError::invalid_argument)?;
    Ok(Value::Text(kind.to_json()))
}

/// A kind's pin tips in its own frame, mm: three numbers a pin, a line
/// each, in pin order -- for a planner written in X_eTaL (n_umbers).
fn tips(args: &[Value]) -> Result<Value, OwnedError> {
    let kind = parts::kind(text(&args[0])?.trim()).map_err(OwnedError::invalid_argument)?;
    let lines: Vec<String> = kind
        .pins
        .iter()
        .map(|p| {
            let t = p.lead.last().copied().unwrap_or([0.0; 3]);
            format!(
                "{} {} {}",
                command::num(t[0]),
                command::num(t[1]),
                command::num(t[2])
            )
        })
        .collect();
    Ok(Value::Text(lines.join("\n")))
}

/// The command list, one line a command.
#[allow(clippy::unnecessary_wraps)]
fn commands(_: &[Value]) -> Result<Value, OwnedError> {
    Ok(Value::Text(command::list()))
}

/// A program (text or JSON lines) checked against the command table:
/// each command as JSON, one a line.
fn parse(args: &[Value]) -> Result<Value, OwnedError> {
    let program = command::parse_program(&text(&args[0])?).map_err(OwnedError::invalid_argument)?;
    Ok(Value::Text(
        program
            .iter()
            .map(|c| c.to_json().to_string() + "\n")
            .collect(),
    ))
}

/// A program run on a new cell: each command's outcome as JSON, one a
/// line, stopping after the first that is not ok.
fn run(args: &[Value]) -> Result<Value, OwnedError> {
    let program = command::parse_program(&text(&args[0])?).map_err(OwnedError::invalid_argument)?;
    let mut w = world::World::default();
    let out = w.apply_all(&program);
    Ok(Value::Text(
        out.iter().map(|o| world::outcome_json(o) + "\n").collect(),
    ))
}

/// A program run on a new cell: the cell's state after it, as JSON. A
/// command not ok is an error.
fn state(args: &[Value]) -> Result<Value, OwnedError> {
    let program = command::parse_program(&text(&args[0])?).map_err(OwnedError::invalid_argument)?;
    let mut w = world::World::default();
    if let Some(o) = w.apply_all(&program).into_iter().find(|o| !o.ok) {
        let why = o.refused.or(o.stopped).unwrap_or_default();
        return Err(OwnedError::failure(format!("{}: {why}", o.command)));
    }
    Ok(Value::Text(w.to_json()))
}

/// What a model of the arm must be, as JSON: its nodes (one a joint's
/// pivot), links and check poses, with the rig.
fn arm_model(_: &[Value]) -> Result<Value, OwnedError> {
    let rig = rig::Rig::arm().map_err(OwnedError::failure)?;
    Ok(Value::Text(model::arm(&rig).to_string()))
}

/// A program run on a new cell, written as a scene for the players
/// (the three extension's cell player): name, then the program.
fn scene(args: &[Value]) -> Result<Value, OwnedError> {
    let name = text(&args[0])?;
    let program = command::parse_program(&text(&args[1])?).map_err(OwnedError::invalid_argument)?;
    let mut w = world::World::default();
    if let Some(o) = w.apply_all(&program).into_iter().find(|o| !o.ok) {
        let why = o.refused.or(o.stopped).unwrap_or_default();
        return Err(OwnedError::failure(format!("{}: {why}", o.command)));
    }
    Ok(Value::Text(
        scene::calls(&name, &w).map_err(OwnedError::failure)?,
    ))
}

thread_local! {
    /// The planner's session: one cell kept between calls (`begin`,
    /// `attempt`, `frame`), so a planner can try a step and keep it only
    /// if the simulator takes it.
    static SESSION: std::cell::RefCell<world::World> = std::cell::RefCell::new(world::World::default());
}

/// A new session cell for a circuit: the reset's outcome as JSON.
fn begin(args: &[Value]) -> Result<Value, OwnedError> {
    let circuit = text(&args[0])?;
    let program = command::parse_program(&format!("reset circuit={circuit}"))
        .map_err(OwnedError::invalid_argument)?;
    SESSION.with(|s| {
        let mut w = world::World::default();
        let out = w.apply_all(&program);
        let ok = out.iter().all(|o| o.ok);
        *s.borrow_mut() = w;
        if ok {
            Ok(Value::Text(
                out.iter().map(|o| world::outcome_json(o) + "\n").collect(),
            ))
        } else {
            Err(OwnedError::failure(format!("no circuit {circuit}")))
        }
    })
}

/// The leads that touch and are not joined: shorts, each pair once.
fn shorts(w: &world::World) -> Vec<(String, String)> {
    w.leads_near(0.0)
        .into_iter()
        .filter(|(a, b, _)| !w.same_node(a, b))
        .map(|(a, b, _)| (a, b))
        .collect()
}

/// A program tried on a copy of a cell: the copy and the outcomes if
/// every command is ok, every joint it makes or changes is good and it
/// makes no short, else why not (`no COMMAND: why`, `no joint J: it came
/// out weak`, `no short: A touches B`).
fn try_on(
    before: &world::World,
    program: &[command::Command],
) -> Result<(world::World, Vec<world::Outcome>), String> {
    let mut w = before.clone();
    let out = w.apply_all(program);
    if let Some(o) = out.iter().find(|o| !o.ok) {
        let why = o
            .refused
            .clone()
            .or_else(|| o.stopped.clone())
            .unwrap_or_default();
        return Err(format!("no {}: {why}", o.command));
    }
    // a joint it made, or changed, that is not good: refused too, so a
    // planner's search goes on to a candidate that makes it good
    let bad = w.joints.iter().find(|j| {
        j.result.as_deref().is_some_and(|r| r != "good")
            && !before
                .joints
                .iter()
                .any(|b| b.name == j.name && b.result == j.result)
    });
    if let Some(j) = bad {
        return Err(format!(
            "no joint {}: it came out {}",
            j.name,
            j.result.as_deref().unwrap_or_default()
        ));
    }
    // leads it left touching that were not before
    let was = shorts(before);
    if let Some((a, b)) = shorts(&w).into_iter().find(|x| !was.contains(x)) {
        return Err(format!("no short: {a} touches {b}"));
    }
    Ok((w, out))
}

/// Commands tried on the session's cell: kept if every one is ok and
/// every joint they make is good (`ok`, then each outcome as JSON, a line
/// each), else the cell as it was and why not.
fn attempt(args: &[Value]) -> Result<Value, OwnedError> {
    let program = command::parse_program(&text(&args[0])?).map_err(OwnedError::invalid_argument)?;
    SESSION.with(|s| {
        let tried = try_on(&s.borrow(), &program);
        match tried {
            Err(why) => Ok(Value::Text(why)),
            Ok((w, out)) => {
                *s.borrow_mut() = w;
                Ok(Value::Text(
                    std::iter::once("ok\n".to_string())
                        .chain(out.iter().map(|o| world::outcome_json(o) + "\n"))
                        .collect(),
                ))
            }
        }
    })
}

/// The line between candidate blocks given to `try_first`.
pub const NEXT: &str = "#!next\n";

/// A refusal as a planner's comment: its first line, padded or cut to
/// 100 characters (as X_eTaL's `100 t_ake` gives it).
fn refused_line(why: &str) -> String {
    let first: String = why.lines().next().unwrap_or("").chars().take(100).collect();
    format!("# refused: {first:<100}\n")
}

/// Candidate blocks (each ending with a newline, `#!next` lines between)
/// tried side by side, a batch the size of the machine's cores at a time,
/// each on its own copy of the session's cell: the first in order that
/// `attempt` would keep is kept, and the text is a comment for each
/// refused before it, then that block; `#!none` after them all if none
/// is. What a search that tried them one by one would write, sooner.
fn try_first(args: &[Value]) -> Result<Value, OwnedError> {
    let all = text(&args[0])?;
    let blocks: Vec<&str> = all.split(NEXT).filter(|b| !b.is_empty()).collect();
    // a block that does not parse is refused, said why, as the simulator
    // refuses one that does not run
    let programs: Vec<Result<Vec<command::Command>, String>> = blocks
        .iter()
        .map(|b| command::parse_program(b).map_err(|e| format!("no parse: {e}")))
        .collect();
    // in a browser (wasm) there are no threads: one by one
    let cores = if cfg!(target_arch = "wasm32") {
        1
    } else {
        std::thread::available_parallelism().map_or(4, std::num::NonZero::get)
    };
    let one = |base: &world::World, p: &Result<Vec<command::Command>, String>| match p {
        Ok(p) => try_on(base, p),
        Err(why) => Err(why.clone()),
    };
    SESSION.with(|s| {
        let base = s.borrow().clone();
        let mut said = String::new();
        for (batch, chunk) in programs.chunks(cores).enumerate() {
            let tried: Vec<Result<(world::World, Vec<world::Outcome>), String>> = if cores == 1 {
                chunk.iter().map(|p| one(&base, p)).collect()
            } else {
                std::thread::scope(|scope| {
                    let handles: Vec<_> = chunk
                        .iter()
                        .map(|p| {
                            let base = &base;
                            std::thread::Builder::new()
                                .stack_size(64 << 20)
                                .spawn_scoped(scope, move || one(base, p))
                        })
                        .collect();
                    handles
                        .into_iter()
                        .map(|h| match h {
                            Ok(h) => h
                                .join()
                                .unwrap_or_else(|_| Err("no: the trial panicked".into())),
                            Err(e) => Err(format!("no: no thread ({e})")),
                        })
                        .collect()
                })
            };
            for (k, t) in tried.into_iter().enumerate() {
                match t {
                    Ok((w, _)) => {
                        *s.borrow_mut() = w;
                        said.push_str(blocks[batch * cores + k]);
                        return Ok(Value::Text(said));
                    }
                    Err(why) => said.push_str(&refused_line(&why)),
                }
            }
        }
        said.push_str("#!none\n");
        Ok(Value::Text(said))
    })
}

/// Where a frame of the session's cell is now (`U1.3.tip`, `R1.2.tip`,
/// `C1`): x y z in the cell's frame, mm.
fn frame(args: &[Value]) -> Result<Value, OwnedError> {
    let name = text(&args[0])?;
    SESSION.with(|s| {
        let p = s.borrow().frame(&name).map_err(OwnedError::failure)?.p;
        Ok(Value::Text(format!(
            "{} {} {}",
            kin::clean((p[0] * 1000.0).round() / 1000.0),
            kin::clean((p[1] * 1000.0).round() / 1000.0),
            kin::clean((p[2] * 1000.0).round() / 1000.0)
        )))
    })
}

/// A part of the session's cell: its kind, and whether it came kitted
/// with its leads cut (`R1` -> `axial-resistor`, `BT1` ->
/// `battery-snap kitted`).
fn kind(args: &[Value]) -> Result<Value, OwnedError> {
    let id = text(&args[0])?;
    SESSION.with(|s| {
        let w = s.borrow();
        let p = w
            .part(&id)
            .ok_or_else(|| OwnedError::failure(format!("no part {id}")))?;
        let kitted = !p.leads.is_empty() && p.reformed.is_empty() && p.wire.is_none();
        Ok(Value::Text(format!(
            "{}{}",
            p.kind,
            if kitted { " kitted" } else { "" }
        )))
    })
}

/// A part's pins that are one conductor (a ground plane's posts), space
/// between (empty: none).
fn common(args: &[Value]) -> Result<Value, OwnedError> {
    let id = text(&args[0])?;
    SESSION.with(|s| {
        let w = s.borrow();
        let p = w
            .part(&id)
            .ok_or_else(|| OwnedError::failure(format!("no part {id}")))?;
        let k = p.kind_of().map_err(OwnedError::failure)?;
        Ok(Value::Text(k.common.join(" ")))
    })
}

/// The id the session's next wire will have (`W3`).
fn next_wire(_: &[Value]) -> Result<Value, OwnedError> {
    SESSION.with(|s| {
        let w = s.borrow();
        let n = (1..)
            .find(|n| w.part(&format!("W{n}")).is_none())
            .unwrap_or(1);
        Ok(Value::Text(format!("W{n}")))
    })
}

/// The pins a pin of the session's cell is soldered to, space between
/// (empty: none yet).
fn joined(args: &[Value]) -> Result<Value, OwnedError> {
    let pin = text(&args[0])?;
    SESSION.with(|s| {
        let w = s.borrow();
        let others: Vec<String> = w
            .joints
            .iter()
            .filter(|j| j.result.is_some())
            .filter_map(|j| {
                if j.a == pin {
                    Some(j.b.clone())
                } else if j.b == pin {
                    Some(j.a.clone())
                } else {
                    None
                }
            })
            .collect();
        Ok(Value::Text(others.join(" ")))
    })
}

/// The session's stage turned, degrees, -180 to 180 (where a block
/// returns it to; the stage's own angle may have wound past a turn).
fn stage(_: &[Value]) -> Result<Value, OwnedError> {
    SESSION.with(|s| {
        let a = (s.borrow().stage + 180.0).rem_euclid(360.0) - 180.0;
        Ok(Value::Text(command::num(if a == -180.0 {
            180.0
        } else {
            a
        })))
    })
}

/// The arm's rig as JSON.
fn rig(_: &[Value]) -> Result<Value, OwnedError> {
    Ok(Value::Text(
        rig::Rig::arm().map_err(OwnedError::failure)?.to_json(),
    ))
}

xetal_ext_sdk::xetal_extension! {
    name: "cell",
    version: env!("CARGO_PKG_VERSION"),
    functions: {
        about: 0, "Unit -> Char", "The extension's name and version.";
        parts: 0, "Unit -> Char", "The parts library, one line a kind: kind, pins, title, example.";
        part: 1, "Char -> Char", "One part kind, its pins worked out, as JSON.";
        tips: 1, "Char -> Char", "A kind's pin tips in its own frame: x y z a line, in pin order.";
        commands: 0, "Unit -> Char", "The command list, one line a command: its synopsis and what it does.";
        parse: 1, "Char -> Char", "A program (text, or JSON lines) checked against the command table: each command as JSON, one a line.";
        run: 1, "Char -> Char", "A program run on a new cell: each command's outcome as JSON, one a line, stopping after the first not ok.";
        state: 1, "Char -> Char", "A program run on a new cell: its state after, as JSON; a command not ok is an error.";
        arm_model: 0, "Unit -> Char", "What a model of the arm must be, as JSON: nodes (one a joint's pivot, local z its axis), links, check poses, the rig.";
        scene: 2, "Char -> Char -> Char", "name program: the program run on a new cell, written as a scene for the players (cell(...), rig, track, step, ...).";
        rig: 0, "Unit -> Char", "The arm's rig as JSON: its joints' DH parameters, limits, speeds and home.";
        begin: 1, "Char -> Char", "A new session cell for a circuit (the planner's): the reset's outcome.";
        attempt: 1, "Char -> Char", "Commands tried on the session's cell: kept if all are ok, every joint they make is good and they make no short (ok, then the outcomes), else the cell as it was and: no COMMAND: why.";
        frame: 1, "Char -> Char", "Where a frame of the session's cell is now: x y z, mm.";
        kind: 1, "Char -> Char", "A part of the session's cell: its kind, then kitted if its leads came cut.";
        next_wire: 0, "Unit -> Char", "The id the session's next wire will have.";
        common: 1, "Char -> Char", "A part's pins that are one conductor (a ground plane's posts), space between.";
        joined: 1, "Char -> Char", "The pins a pin of the session's cell is soldered to, space between.";
        stage: 0, "Unit -> Char", "The session's stage turned, degrees.";
        try_first: 1, "Char -> Char", "Candidate blocks (#!next lines between) tried side by side on copies of the session's cell: a comment for each refused before the first kept, then it; #!none if none is.";
    }
}

#[cfg(test)]
mod tests {
    use super::{NEXT, attempt, begin, try_first};
    use xetal_ext_sdk::Value;

    fn said(v: Value) -> String {
        match v {
            Value::Text(t) => t,
            other => panic!("{other:?}"),
        }
    }

    /// Candidates tried side by side say and keep what trying them one
    /// by one would: the refusals before the first kept, then it.
    #[test]
    fn try_first_is_trying_one_by_one() {
        let start = "tool A tweezers\npick A U1 grasp=ends\nplace A U1 at=0,0,-24 rpy=180,0,90\nvise close\nrelease A U1\nlift A mm=60\n";
        // refused (no such part), a jumper lapped 1.5 mm (weak: refused
        // too), then
        // two that are taken: the first of them is kept
        let blocks = [
            "pick A R9 grasp=body\n",
            "wire S5 awg=30 lap=1.5 span=U1.4.tip+U1.8.tip enamel=yes\npick A W1 grasp=middle\ncut S5\nlift A mm=60\nlay A W1\npinch P1 on=W1.1 at=1.5\nrelease A W1\nlift A mm=60\nmove A to=0,60,60\njoints A 0 0 0 0 90 0\npresent U1.4+W1.1 at=S1\ntouch S1 at=U1.4+W1.1 dwell=1.5 temp=400\nfeed S1 mm=2 rate=1\nback S1\nwait until=U1.4+W1.1 below=100\n",
            "lift A mm=10\n",
            "lift A mm=20\n",
        ];
        let joined: String = blocks.iter().map(|b| format!("{b}{NEXT}")).collect();
        // one by one
        said(begin(&[Value::Text("blinker".into())]).unwrap());
        let r = said(attempt(&[Value::Text(start.into())]).unwrap());
        assert!(r.starts_with("ok"), "{r}");
        let mut one = String::new();
        for b in blocks {
            let r = said(attempt(&[Value::Text(b.into())]).unwrap());
            if r.starts_with("ok") {
                one.push_str(b);
                break;
            }
            one.push_str(&super::refused_line(&r));
        }
        let after_one = super::SESSION.with(|s| s.borrow().to_json());
        // side by side
        said(begin(&[Value::Text("blinker".into())]).unwrap());
        said(attempt(&[Value::Text(start.into())]).unwrap());
        let two = said(try_first(&[Value::Text(joined)]).unwrap());
        let after_two = super::SESSION.with(|s| s.borrow().to_json());
        assert_eq!(one, two);
        assert!(two.ends_with("lift A mm=10\n"), "{two}");
        assert_eq!(two.matches("# refused: ").count(), 2, "{two}");
        assert!(two.contains("# refused: no joint U1.4+W1.1"), "{two}");
        assert_eq!(after_one, after_two);
        // none taken: every refusal, then the marker
        let none =
            said(try_first(&[Value::Text(format!("pick A R9 grasp=body\n{NEXT}"))]).unwrap());
        assert!(
            none.ends_with("#!none\n") && none.starts_with("# refused: no pick A R9"),
            "{none}"
        );
    }
}
