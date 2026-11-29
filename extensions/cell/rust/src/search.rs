//! Trying commands on a copy of a cell, for a planner or an agent: one
//! block (`try_on`), or several side by side with the first in order
//! that is taken kept (`first_taken`). A block is taken when every
//! command is ok, every joint it makes or changes is good and it leaves
//! no leads touching that were not.

use crate::command::Command;
use crate::world::{Outcome, World};

/// The leads that touch and are not joined: shorts, each pair once.
#[must_use]
pub fn shorts(w: &World) -> Vec<(String, String)> {
    w.leads_near(0.0)
        .into_iter()
        .filter(|(a, b, _)| !w.same_node(a, b))
        .map(|(a, b, _)| (a, b))
        .collect()
}

/// A program tried on a copy of a cell: the copy and the outcomes if it
/// is taken.
///
/// # Errors
///
/// Why not: `no COMMAND: why`, `no joint: N mm3 of solder did not
/// melt...`, `no joint J: it came out weak`, `no short: A touches B`.
pub fn try_on(before: &World, program: &[Command]) -> Result<(World, Vec<Outcome>), String> {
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
    // solder fed that did not melt: the joint never formed (too little
    // heat: a pincer or clip near it draws it off)
    if let Some(w) = out
        .iter()
        .flat_map(|o| o.warnings.iter())
        .find(|w| w.contains("did not melt"))
    {
        return Err(format!(
            "no joint: {w} (more heat: a longer dwell, a hotter iron, or a pincer or clip farther from it)"
        ));
    }
    // a joint it made, or changed, that is not good: refused too, so a
    // search goes on to a candidate that makes it good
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

/// The first taken of the first one taken.
pub type Taken = (usize, World, Vec<Outcome>);

/// Candidate programs (a parse error stands for one that cannot be
/// tried) tried side by side, a batch the size of the machine's cores
/// at a time, each on its own copy of `base` (in a browser, wasm, one by
/// one): the first in order that is taken (its index, the cell after it,
/// its outcomes), and why each before it was not -- every one's, if
/// none is. What trying them one by one would give, sooner.
#[must_use]
pub fn first_taken(
    base: &World,
    programs: &[Result<Vec<Command>, String>],
) -> (Option<Taken>, Vec<String>) {
    let cores = if cfg!(target_arch = "wasm32") {
        1
    } else {
        std::thread::available_parallelism().map_or(4, std::num::NonZero::get)
    };
    let one = |p: &Result<Vec<Command>, String>| match p {
        Ok(p) => try_on(base, p),
        Err(why) => Err(why.clone()),
    };
    let mut why_not = Vec::new();
    for (batch, chunk) in programs.chunks(cores).enumerate() {
        let tried: Vec<Result<(World, Vec<Outcome>), String>> = if cores == 1 {
            chunk.iter().map(one).collect()
        } else {
            std::thread::scope(|scope| {
                let handles: Vec<_> = chunk
                    .iter()
                    .map(|p| {
                        let one = &one;
                        std::thread::Builder::new()
                            .stack_size(64 << 20)
                            .spawn_scoped(scope, move || one(p))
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
                Ok((w, out)) => return (Some((batch * cores + k, w, out)), why_not),
                Err(why) => why_not.push(why),
            }
        }
    }
    (None, why_not)
}
