//! The three page: what it links, the libraries its program imports,
//! and the program that builds the city of a seed. The city's large
//! tables reach the player typed: the program gives them as one value
//! (nc:t_ables), which the page reads from the evaluator through
//! xetal-ext-values, and its calls refer to them by number.

use xetal_ext_abi::{ArrayData, Value as Abi};
use xetal_ext_shell::chrome::footer_markup;
use xetal_ext_shell::run::{Linked, install_with, run_keeping};
use xetal_ext_shell::source::markup;
use xetal_value::Value;

/// The same thing on the command line (the film's seed).
pub const COMMAND: &str = "just ext three city";

/// The X_eTaL libraries the program imports besides the facade: the
/// calls' vocabulary (blender's Cycles.xtl) and the city (NeonCity.xtl).
pub const LIBRARIES: &[(&str, &str)] = &[
    (
        "Cycles.xtl",
        include_str!("../../../blender/lib/Cycles.xtl"),
    ),
    (
        "NeonCity.xtl",
        include_str!("../../../blender/demos/NeonCity.xtl"),
    ),
];

/// three, linked statically, and its facade.
pub fn linked() -> Vec<Linked> {
    vec![Linked {
        descriptor: xetal_ext_three::__xetal_extension::descriptor,
        facade: ("Three.xtl", include_str!("../../lib/Three.xtl")),
    }]
}

/// Registers three and the libraries; once, before any [`build`].
pub fn install() -> usize {
    install_with(&linked(), LIBRARIES).len()
}

/// The program that works out the city of a seed and shows it: its
/// large tables first, as one value the page takes typed, then the
/// calls, which refer to them by number.
pub fn program(seed: u32) -> String {
    format!(
        "\"th:\" u_se< \"Three\"\n\"nc:\" u_se< \"NeonCity\"\n\n# the large tables, to the page as arrays\nnc:t_ables {seed}\n# the calls, which read them by number\nth:s_how! (\"media\", 1280, 720, 30, 24, \"GPU\") nc:c_ityTables 0\n"
    )
}

/// One of the city's tables as the player reads it: `cols` numbers to
/// a row, row after row.
#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    pub cols: usize,
    pub data: Vec<f64>,
}

/// The tables in a value a program gave (a vector of boxes, each a
/// table of numbers).
///
/// # Errors
///
/// When the value is not such a vector, or a box is not a table of
/// numbers: which, as text.
pub fn tables(value: &Value<'_>) -> Result<Vec<Table>, String> {
    let caller = "nc:t_ables";
    let boxes = xetal_ext_values::boxed(caller, value).map_err(|e| e.to_string())?;
    boxes
        .iter()
        .enumerate()
        .map(|(i, b)| match b {
            Abi::Array(a) if a.rank() == 2 => {
                let data = match a.data() {
                    ArrayData::Float(v) => v.clone(),
                    // whole numbers as the player reads them (as text gives them)
                    ArrayData::Int(v) => v.iter().map(|n| *n as f64).collect(),
                    _ => return Err(format!("{caller}: table {} is not numbers", i + 1)),
                };
                Ok(Table {
                    cols: a.shape()[1],
                    data,
                })
            }
            _ => Err(format!("{caller}: table {} is not a table (rank 2)", i + 1)),
        })
        .collect()
}

/// Runs the program of a seed, handing its tables to `give` (the page:
/// the player, before the calls that read them): what to say of it (how
/// many calls and tables, how long X_eTaL took), or the error.
///
/// # Errors
///
/// The program's error, or the tables' or `give`'s, as text.
pub fn build(seed: u32, give: fn(&[Table]) -> Result<(), String>) -> Result<String, String> {
    let mut calls = None;
    let mut given = 0;
    let mut numbers = 0;
    let mut failed = None;
    let o = run_keeping(&program(seed), &mut |v: &Value<'_>| match v {
        Value::Int(n) => calls = Some(*n),
        other if given == 0 => match tables(other).and_then(|t| {
            give(&t)?;
            Ok(t)
        }) {
            Ok(t) => {
                given = t.len();
                numbers = t.iter().map(|t| t.data.len()).sum();
            }
            Err(e) => failed = failed.take().or(Some(e)),
        },
        _ => {}
    });
    if let Some(e) = failed {
        return Err(e);
    }
    if !o.err.is_empty() {
        return Err(o.err);
    }
    let calls = calls.ok_or("the program showed no city")?;
    Ok(format!(
        "seed {seed}: {calls} calls from X_eTaL in {:.0} ms ({given} tables, {numbers} numbers, typed)",
        o.millis
    ))
}

/// The program of a seed drawn decorated, as X_eTaL renders it: HTML
/// spans classed by the kind of token.
pub fn rendered(seed: u32) -> String {
    markup(&program(seed))
}

/// What a footer says, as HTML spans: copyright, license, repository,
/// the catalog, the X_eTaL commit and the build (host, commit, time).
pub fn about() -> String {
    footer_markup("../../")
}

/// A library the program imports, drawn decorated (HTML): "NeonCity"
/// is the city, "Three" the facade; nothing for another name.
pub fn library(name: &str) -> String {
    match name {
        "NeonCity" => markup(LIBRARIES[1].1),
        "Three" => markup(include_str!("../../lib/Three.xtl")),
        _ => String::new(),
    }
}
