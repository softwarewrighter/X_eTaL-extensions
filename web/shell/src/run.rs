//! Installing extensions and running programs against them.

use std::sync::Arc;

use xetal_ext_bridge::ExtStore;
use xetal_ext_loader::abi::ExtensionDescriptorV1;
use xetal_ext_loader::{FunctionInfo, Registry};
use xetal_store::{Memory, Store};

/// One statically linked extension: its descriptor function and its
/// facade (file name and source).
pub struct Linked {
    pub descriptor: fn() -> *const ExtensionDescriptorV1,
    pub facade: (&'static str, &'static str),
}

/// Registers the extensions, installs the store that serves their
/// facades and `ext:` calls (files in memory otherwise), and returns
/// every function, for the page to list.
///
/// # Panics
///
/// When a linked descriptor is invalid: a build error, not a user's.
pub fn install(linked: &[Linked]) -> Vec<FunctionInfo> {
    install_with(linked, &[])
}

/// As [`install`], with libraries a page's program imports besides the
/// facades (file name and source): a shared demo library, another
/// extension's X_eTaL library.
///
/// # Panics
///
/// When a linked descriptor is invalid: a build error, not a user's.
pub fn install_with(
    linked: &[Linked],
    libraries: &[(&'static str, &'static str)],
) -> Vec<FunctionInfo> {
    let (store, functions) = store_over(Memory::default(), linked, libraries);
    xetal_store::install(Arc::new(store));
    functions
}

/// The store [`install_with`] installs, over a host's own store
/// (`inner`: its files, where its pictures go), not yet installed, and
/// every function: for a host that keeps its store (`play`).
///
/// # Panics
///
/// When a linked descriptor is invalid: a build error, not a user's.
pub fn store_over<S: Store>(
    inner: S,
    linked: &[Linked],
    libraries: &[(&str, &str)],
) -> (ExtStore<S>, Vec<FunctionInfo>) {
    let mut registry = Registry::new();
    let mut facades = Vec::new();
    for l in linked {
        registry
            .load_static(l.descriptor)
            .expect("a linked extension's descriptor is valid");
        facades.push(l.facade);
    }
    let functions = registry
        .extensions()
        .iter()
        .flat_map(|e| registry.functions(e))
        .collect();
    // the binding macro every facade is written with (lib/Ffi.xtlm)
    let mut store = ExtStore::new(inner, registry)
        .with_facade("Ffi.xtlm", include_str!("../../../lib/Ffi.xtlm"));
    for (name, source) in facades.into_iter().chain(libraries.iter().copied()) {
        store = store.with_facade(name, source);
    }
    (store, functions)
}

/// What a run printed, its error, and how long it took.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outcome {
    pub out: String,
    pub err: String,
    pub millis: f64,
}

/// Runs `src` (seed 1) with the installed extensions.
pub fn run(src: &str) -> Outcome {
    let start = now();
    let run = xetal_play::run(src, 1);
    Outcome {
        out: run.out,
        err: run.err,
        millis: now() - start,
    }
}

/// Runs `src` (seed 1) as [`run`] does, but gives each top-level value
/// to `keep` instead of printing it: the evaluator's own values, typed,
/// for a page that takes them without text (`xetal-ext-values` turns
/// them into ABI values). Warnings and the error are as `run` gives
/// them; `out` holds only what the program printed itself.
///
/// This repeats `xetal-play`'s run (its `ready` and `finish` are its
/// own) with the machine's output hook, which `xetal-play` does not
/// offer: a workaround for the native hook, ask E1.
pub fn run_keeping(src: &str, keep: &mut (dyn FnMut(&xetal_value::Value<'_>) + Send)) -> Outcome {
    let start = now();
    let mut out: Vec<u8> = Vec::new();
    let err = match keeping(src, &mut out, keep) {
        Ok(lines) | Err(lines) => lines,
    };
    Outcome {
        out: String::from_utf8_lossy(&out).into_owned(),
        err,
        millis: now() - start,
    }
}

/// The program loaded, type-checked and run with the hook: its
/// warnings and error as text (empty when there are none).
fn keeping(
    src: &str,
    out: &mut (dyn std::io::Write + Send),
    keep: &mut (dyn FnMut(&xetal_value::Value<'_>) + Send),
) -> Result<String, String> {
    let name = xetal_program::name_for(src);
    let mut loaded = xetal_program::load_with(name, src, &xetal_macro::StoreLibraries)
        .map_err(|d| format!("{d}\n"))?;
    xetal_types::check_program(&mut loaded.program)
        .map_err(|d| format!("{}\n", xetal_program::in_program(&loaded.sources, d)))?;
    let program = &loaded.program;
    let warnings = xetal_lint::warnings(program);
    xetal_store::take_shown();
    let result = big_stack(move || {
        let mut machine = xetal_step::Machine::new(program, out, xetal_arith::Rng::seeded(1))
            .hooks(Some(keep), None, None);
        machine.finish().map_err(|d| program.annotate(d))
    });
    // those a `# lint:` comment allows are not shown, as in xetal-play
    let warnings = xetal_linter::honored(&loaded.sources, program, warnings);
    let mut lines: String = warnings.into_iter().map(|w| format!("{w}\n")).collect();
    if let Err(e) = result {
        lines.push_str(&format!("{}\n", xetal_program::in_program(&loaded.sources, e)));
    }
    Ok(lines)
}

/// The evaluator's work on a large stack: natively a thread of its own,
/// as `xetal-eval` runs it; in a browser here, on the stack the page
/// links with.
fn big_stack<T: Send>(work: impl FnOnce() -> T + Send) -> T {
    #[cfg(target_arch = "wasm32")]
    {
        work()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::thread::scope(|scope| {
            std::thread::Builder::new()
                .stack_size(1 << 30)
                .spawn_scoped(scope, work)
                .expect("a thread for the evaluator")
                .join()
                .expect("the evaluator does not panic")
        })
    }
}

/// Milliseconds from the browser's clock (0 when not in a browser).
pub fn now() -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .and_then(|w| w.performance())
            .map_or(0.0, |p| p.now())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        0.0
    }
}
